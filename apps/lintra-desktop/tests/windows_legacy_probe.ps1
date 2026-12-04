# T-MIG-P9-02, Windows 11: rollback to the qualified Slint release while the
# Tauri app is installed (coexistence). Runs in a standard account's real
# console desktop, as windows_installer_probe.ps1 (scheduled task, Interactive
# and Limited); SSH session 0 is refused. Synthetic data only; it never
# installs or uninstalls anything. Requires the install stage of
# windows_installer_probe.ps1 to have written the account's synthetic data.
#
# Steps, recorded in legacy-result.json:
# 1. the archive digest equals the qualified one (T-P16-08), otherwise nothing
#    is extracted;
# 2. it is extracted into a new folder: exactly the five qualified names,
#    SHA256SUMS matching every other file;
# 3. --version reports BUILD.json's version and source commit;
# 4. the Tauri app is opened normally and stays open; the legacy app passes
#    --packaging-check and --packaging-startup-check, then is opened normally,
#    shows its own visible window in this session (desktop captured with both
#    apps) and closes normally with exit 0; the Tauri app is still running and
#    then closes normally with exit 0;
# 5. the Tauri data (budget, sentinel) and the installed executable keep their
#    hashes, and nothing new appears in %LOCALAPPDATA%\Lintra outside the
#    WebView2 profile, nor any Lintra folder in %APPDATA%.
param(
    [Parameter(Mandatory = $true)][string]$Archive,
    [Parameter(Mandatory = $true)][string]$ArchiveSha256
)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$resultRoot = Join-Path $env:LOCALAPPDATA 'LintraQualification\P9-02'
New-Item -ItemType Directory -Path $resultRoot -Force | Out-Null
$result = [ordered]@{ passed = $false; account = [Security.Principal.WindowsIdentity]::GetCurrent().Name }
$tauri = $null; $legacyApp = $null
function Get-Sha256([string]$path) { (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash.ToLowerInvariant() }
function Wait-Window($process, [string]$what) {
    $deadline = [DateTime]::UtcNow.AddSeconds(90)
    do {
        Start-Sleep -Seconds 1
        if ($process.HasExited) { throw "$what exited before its window appeared: $($process.ExitCode)" }
        $window = [LintraLegacyProbe]::FindVisible([uint32]$process.Id, 'Lintra')
    } until ($window -ne [IntPtr]::Zero -or [DateTime]::UtcNow -ge $deadline)
    if ($window -eq [IntPtr]::Zero) { throw "No visible $what window in 90 s" }
    if ($process.SessionId -ne $result.session) { throw "$what window outside this console session" }
    $window
}
function Close-Normally($process, $window, [string]$what) {
    # WM_CLOSE, as a click on the close button.
    if (-not [LintraLegacyProbe]::PostMessage($window, 0x0010, [IntPtr]::Zero, [IntPtr]::Zero)) { throw "$what close request failed" }
    if (-not $process.WaitForExit(30000)) { throw "$what did not close normally" }
    if ($process.ExitCode -ne 0) { throw "$what closed with exit $($process.ExitCode)" }
    $process.ExitCode
}
function Get-DataFiles([string]$data) {
    @(Get-ChildItem -LiteralPath $data -File -Recurse -Force | Where-Object { -not $_.FullName.StartsWith((Join-Path $data 'webview') + '\') } |
        Sort-Object FullName | ForEach-Object { $_.FullName.Substring($data.Length) + ':' + (Get-Sha256 $_.FullName) })
}
try {
    Add-Type -AssemblyName System.Windows.Forms
    Add-Type -AssemblyName System.Drawing
    Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class LintraLegacyProbe {
    [DllImport("kernel32.dll")] public static extern uint WTSGetActiveConsoleSessionId();
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr hWnd, uint msg, IntPtr w, IntPtr l);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint pid);
    delegate bool EnumProc(IntPtr hWnd, IntPtr l);
    [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc f, IntPtr l);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetWindowText(IntPtr hWnd, System.Text.StringBuilder s, int n);
    // Both apps title their window "Lintra": match the process too.
    public static IntPtr FindVisible(uint pid, string title) {
        IntPtr found = IntPtr.Zero;
        EnumWindows((w, l) => { uint p; GetWindowThreadProcessId(w, out p);
            var b = new System.Text.StringBuilder(256); GetWindowText(w, b, 256);
            if (p == pid && IsWindowVisible(w) && b.ToString() == title) { found = w; return false; } return true; }, IntPtr.Zero);
        return found;
    }
}
'@
    $principal = [Security.Principal.WindowsPrincipal]::new([Security.Principal.WindowsIdentity]::GetCurrent())
    $result.elevated = $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
    $result.session = [Diagnostics.Process]::GetCurrentProcess().SessionId
    $result.console_session = [LintraLegacyProbe]::WTSGetActiveConsoleSessionId()
    if ($result.elevated -or $result.session -eq 0 -or $result.session -ne $result.console_session) {
        throw 'A non-elevated active console desktop is required; SSH session 0 is insufficient'
    }

    # 1-3: the versioned legacy release, verified before and after extraction.
    $result.archive = [ordered]@{ path = $Archive; sha256 = Get-Sha256 $Archive }
    if ($result.archive.sha256 -ne $ArchiveSha256.ToLowerInvariant()) { throw 'Archive digest differs from the qualified one: not extracted' }
    $legacy = Join-Path $env:LOCALAPPDATA 'LintraLegacy\lintra-ui-0.1.1-rc.1'
    if (Test-Path -LiteralPath $legacy) { throw "Extraction folder already exists: $legacy" }
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $zip = [IO.Compression.ZipFile]::OpenRead($Archive)
    try { $names = @($zip.Entries | ForEach-Object { $_.FullName } | Sort-Object) } finally { $zip.Dispose() }
    # Same Sort-Object on both sides (it ignores case); -cne still compares the names exactly.
    $expected = @('BUILD.json', 'LICENSE-IBM-PLEX-OFL.txt', 'LICENSE-SLINT-ROYALTY-FREE-2.0.md', 'SHA256SUMS', 'lintra-ui.exe') | Sort-Object
    if (($names -join '|') -cne ($expected -join '|')) { throw "Unexpected archive entries: $($names -join ', ')" }
    New-Item -ItemType Directory -Path $legacy | Out-Null
    [IO.Compression.ZipFile]::ExtractToDirectory($Archive, $legacy)
    $sums = @{}
    foreach ($line in Get-Content -LiteralPath (Join-Path $legacy 'SHA256SUMS')) { $parts = $line -split '\s+', 2; $sums[$parts[1].Trim()] = $parts[0] }
    foreach ($name in $expected | Where-Object { $_ -ne 'SHA256SUMS' }) {
        if ($sums[$name] -ne (Get-Sha256 (Join-Path $legacy $name))) { throw "SHA256SUMS mismatch for $name" }
    }
    if ($sums.Count -ne 4) { throw 'SHA256SUMS does not list exactly the other four files' }
    $build = Get-Content -LiteralPath (Join-Path $legacy 'BUILD.json') -Raw | ConvertFrom-Json
    $exe = Join-Path $legacy 'lintra-ui.exe'
    $result.legacy = [ordered]@{ folder = $legacy; exe_sha256 = Get-Sha256 $exe; version = $build.version; source_sha = $build.source_sha }
    function Invoke-Legacy([string]$flag) {
        $out = Join-Path $resultRoot ("legacy$flag-stdout.txt")
        $p = Start-Process -FilePath $exe -ArgumentList $flag -PassThru -RedirectStandardOutput $out -RedirectStandardError (Join-Path $resultRoot ("legacy$flag-stderr.txt"))
        $null = $p.Handle
        if (-not $p.WaitForExit(60000)) { Stop-Process -Id $p.Id -Force; throw "legacy $flag timed out" }
        [ordered]@{ exit_code = $p.ExitCode; stdout = (Get-Content -LiteralPath $out -Raw).Trim() }
    }
    $result.legacy.version_output = (Invoke-Legacy '--version').stdout
    if ($result.legacy.version_output -cne "lintra-ui $($build.version) (commit $($build.source_sha))") { throw "--version does not match BUILD.json: $($result.legacy.version_output)" }

    # 4: both apps on the same desktop.
    $data = Join-Path $env:LOCALAPPDATA 'Lintra'
    $budget = Join-Path $data 'config\resource-budget.json'
    $sentinel = Join-Path $data 'qualification-sentinel.txt'
    if (-not (Test-Path -LiteralPath $budget) -or -not (Test-Path -LiteralPath $sentinel)) { throw 'Synthetic data of the install stage missing' }
    $tauriExe = Join-Path $env:ProgramFiles 'Lintra\lintra-desktop.exe'
    $before = [ordered]@{ budget = Get-Sha256 $budget; sentinel = Get-Sha256 $sentinel; tauri_exe = Get-Sha256 $tauriExe }
    $result.before = $before
    $roaming = @(Get-ChildItem -LiteralPath $env:APPDATA -Directory -Force | Where-Object { $_.Name -match 'lintra' } | ForEach-Object { $_.Name })

    $tauri = Start-Process -FilePath $tauriExe -PassThru
    $null = $tauri.Handle
    $tauriWindow = Wait-Window $tauri 'Tauri app'
    Start-Sleep -Seconds 8
    $dataBefore = Get-DataFiles $data
    $result.legacy.checks = [ordered]@{}
    foreach ($check in @(@('--packaging-check', 'ui_self_check=ok'), @('--packaging-startup-check', 'ui_native_startup=ok'))) {
        $run = Invoke-Legacy $check[0]
        $result.legacy.checks[$check[0]] = $run
        if ($run.exit_code -ne 0 -or -not $run.stdout.Contains($check[1])) { throw "legacy $($check[0]) failed" }
    }
    $legacyApp = Start-Process -FilePath $exe -PassThru
    $null = $legacyApp.Handle
    $legacyWindow = Wait-Window $legacyApp 'Legacy app'
    Start-Sleep -Seconds 5
    $bounds = [Windows.Forms.Screen]::PrimaryScreen.Bounds
    $bitmap = [Drawing.Bitmap]::new($bounds.Width, $bounds.Height)
    $graphics = [Drawing.Graphics]::FromImage($bitmap)
    try {
        $graphics.CopyFromScreen($bounds.Location, [Drawing.Point]::Empty, $bounds.Size)
        $bitmap.Save((Join-Path $resultRoot 'legacy-and-tauri-desktop.png'), [Drawing.Imaging.ImageFormat]::Png)
    } finally { $graphics.Dispose(); $bitmap.Dispose() }
    $result.legacy.interactive_exit = Close-Normally $legacyApp $legacyWindow 'Legacy app'
    $result.tauri_alive_during_legacy = -not $tauri.HasExited
    if (-not $result.tauri_alive_during_legacy) { throw 'Tauri app ended while the legacy app ran' }
    $result.tauri_interactive_exit = Close-Normally $tauri $tauriWindow 'Tauri app'

    # 5: nothing of the Tauri app changed, the legacy app left nothing in its data.
    $result.after = [ordered]@{ budget = Get-Sha256 $budget; sentinel = Get-Sha256 $sentinel; tauri_exe = Get-Sha256 $tauriExe }
    if (($result.after | ConvertTo-Json) -cne ($before | ConvertTo-Json)) { throw 'Tauri data or executable changed' }
    $dataAfter = Get-DataFiles $data
    $result.data_files_added = @($dataAfter | Where-Object { $dataBefore -notcontains $_ })
    if ($result.data_files_added.Count -ne 0) { throw 'Files added to %LOCALAPPDATA%\Lintra outside the WebView2 profile' }
    $result.roaming_lintra_added = @(Get-ChildItem -LiteralPath $env:APPDATA -Directory -Force | Where-Object { $_.Name -match 'lintra' -and $roaming -notcontains $_.Name } | ForEach-Object { $_.Name })
    if ($result.roaming_lintra_added.Count -ne 0) { throw 'A Lintra folder appeared in %APPDATA%' }
    $result.passed = $true
} catch {
    $result.error = $_.Exception.Message
} finally {
    foreach ($p in @($legacyApp, $tauri)) { if ($null -ne $p -and -not $p.HasExited) { Stop-Process -Id $p.Id -Force -ErrorAction SilentlyContinue } }
    $result | ConvertTo-Json -Depth 6 | Set-Content -LiteralPath (Join-Path $resultRoot 'legacy-result.json') -Encoding utf8
}
if (-not $result.passed) { exit 1 }

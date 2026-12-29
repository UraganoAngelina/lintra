# T-MIG-P8-04, Windows 11 qualification of the NSIS installer. Runs only in a
# standard account's real console desktop (scheduled task, Interactive and
# Limited, prepared by the administrator); SSH session 0 is refused. Uses only
# synthetic data. It never installs, updates or uninstalls: the administrator
# does that between stages and checks HKLM, Program Files and the hashes.
#
# Each stage:
# - on the first stage only, writes the account's synthetic data under
#   %LOCALAPPDATA%\Lintra: a valid resource-budget.json (a real product
#   configuration file, read by the app) and a sentinel file; later stages
#   never rewrite them, so their hashes prove conservation;
# - opens the installed app normally, requires a visible window in this
#   session, captures the desktop and closes it normally (exit 0); then
#   --smoke-test must print LINTRA_DESKTOP_READY (React/IPC round trip) and
#   exit 0;
# - requires the WebView2 profile in %LOCALAPPDATA%\Lintra\webview and nothing
#   in the Tauri default folders (%APPDATA% and %LOCALAPPDATA%\it.lintra.desktop);
# - requires Program Files unchanged by use and not writable by the account;
# - with -Other, requires an access denial (not "missing") on the other
#   account's data; the administrator first checks that it exists.
# T-MIG-P9-02 adds the rollback stage: after uninstalling the newer version
# and installing the older one, as update and reinstall it requires the
# install-stage data unchanged.
param(
    [Parameter(Mandatory = $true)][ValidateSet('install', 'update', 'reinstall', 'rollback')][string]$Stage,
    [string]$Other
)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$resultRoot = Join-Path $env:LOCALAPPDATA 'LintraQualification\P8-04'
New-Item -ItemType Directory -Path $resultRoot -Force | Out-Null
$result = [ordered]@{ stage = $Stage; passed = $false; account = [Security.Principal.WindowsIdentity]::GetCurrent().Name }
$app = $null
function Get-Sha256([string]$path) { (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash.ToLowerInvariant() }
try {
    Add-Type -AssemblyName System.Windows.Forms
    Add-Type -AssemblyName System.Drawing
    Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class LintraInstallerProbe {
    [DllImport("kernel32.dll")] public static extern uint WTSGetActiveConsoleSessionId();
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr hWnd, uint msg, IntPtr w, IntPtr l);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint pid);
    delegate bool EnumProc(IntPtr hWnd, IntPtr l);
    [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc f, IntPtr l);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetWindowText(IntPtr hWnd, System.Text.StringBuilder s, int n);
    // The process owns other windows: find the visible one with this title
    // (as windows_capture.ps1 does), not Process.MainWindowHandle.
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
    $result.console_session = [LintraInstallerProbe]::WTSGetActiveConsoleSessionId()
    if ($result.elevated -or $result.session -eq 0 -or $result.session -ne $result.console_session) {
        throw 'A non-elevated active console desktop is required; SSH session 0 is insufficient'
    }
    # Let first-logon Explorer and profile initialization finish.
    Start-Sleep -Seconds 20

    $data = Join-Path $env:LOCALAPPDATA 'Lintra'
    $config = Join-Path $data 'config'
    $budget = Join-Path $config 'resource-budget.json'
    $sentinel = Join-Path $data 'qualification-sentinel.txt'
    if ($Stage -eq 'install') {
        if ((Test-Path -LiteralPath $budget) -or (Test-Path -LiteralPath $sentinel)) { throw 'Synthetic data already present before the first stage' }
        New-Item -ItemType Directory -Path $config -Force | Out-Null
        $source = "Qualifica sintetica T-MIG-P8-04, account $env:USERNAME"
        # Under Windows PowerShell 5.1 this writes a UTF-8 byte order mark, as an
        # operator's own copy would: Lintra accepts one since M-FLUSSI-07.
        Set-Content -LiteralPath $budget -Encoding utf8 -Value ('{ "version": 1, "measurement_source": "' + $source + '", "input_bytes": null, "reference_bytes": null }')
        Set-Content -LiteralPath $sentinel -Encoding ascii -Value "synthetic sentinel of $env:USERNAME, written at the install stage"
    } elseif (-not (Test-Path -LiteralPath $budget) -or -not (Test-Path -LiteralPath $sentinel)) {
        throw "Synthetic data of the install stage missing at the $Stage stage"
    }
    $result.data = [ordered]@{ budget = $budget; budget_sha256 = Get-Sha256 $budget; sentinel = $sentinel; sentinel_sha256 = Get-Sha256 $sentinel }

    $exe = Join-Path $env:ProgramFiles 'Lintra\lintra-desktop.exe'
    if (-not (Test-Path -LiteralPath $exe)) { throw "Installed app missing: $exe" }
    $installRoot = Split-Path -Parent $exe
    $result.exe = [ordered]@{ path = $exe; sha256 = Get-Sha256 $exe; file_version = (Get-Item -LiteralPath $exe).VersionInfo.FileVersion }
    function Get-InstallManifest {
        @(Get-ChildItem -LiteralPath $installRoot -File -Recurse -Force | Sort-Object FullName | ForEach-Object {
            $_.FullName.Substring($installRoot.Length) + ':' + (Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash
        })
    }
    $before = Get-InstallManifest

    $stdout = Join-Path $resultRoot "$Stage-interactive-stdout.txt"
    $app = Start-Process -FilePath $exe -PassThru -RedirectStandardOutput $stdout -RedirectStandardError (Join-Path $resultRoot "$Stage-interactive-stderr.txt")
    $null = $app.Handle
    $deadline = [DateTime]::UtcNow.AddSeconds(90)
    do {
        Start-Sleep -Seconds 1
        if ($app.HasExited) { throw "App exited before its window appeared: $($app.ExitCode)" }
        $window = [LintraInstallerProbe]::FindVisible([uint32]$app.Id, 'Lintra')
    } until ($window -ne [IntPtr]::Zero -or [DateTime]::UtcNow -ge $deadline)
    if ($window -eq [IntPtr]::Zero) { throw 'No visible Lintra window in 90 s' }
    $result.window_title = 'Lintra'
    if ($app.SessionId -ne $result.session) { throw 'App window outside this console session' }
    [LintraInstallerProbe]::SetForegroundWindow($window) | Out-Null
    # The page renders after the window shows; the smoke below proves the
    # React/IPC round trip, the capture shows what the account sees.
    Start-Sleep -Seconds 8
    $bounds = [Windows.Forms.Screen]::PrimaryScreen.Bounds
    $bitmap = [Drawing.Bitmap]::new($bounds.Width, $bounds.Height)
    $graphics = [Drawing.Graphics]::FromImage($bitmap)
    try {
        $graphics.CopyFromScreen($bounds.Location, [Drawing.Point]::Empty, $bounds.Size)
        $bitmap.Save((Join-Path $resultRoot "$Stage-desktop.png"), [Drawing.Imaging.ImageFormat]::Png)
    } finally { $graphics.Dispose(); $bitmap.Dispose() }
    # WM_CLOSE to the Lintra window, as a click on its close button.
    if (-not [LintraInstallerProbe]::PostMessage($window, 0x0010, [IntPtr]::Zero, [IntPtr]::Zero)) { throw 'Normal window close request failed' }
    if (-not $app.WaitForExit(30000)) { throw 'App did not close normally' }
    $result.interactive_exit = $app.ExitCode
    if ($app.ExitCode -ne 0) { throw "App closed with exit $($app.ExitCode)" }

    $smokeOut = Join-Path $resultRoot "$Stage-smoke-stdout.txt"
    $app = Start-Process -FilePath $exe -ArgumentList '--smoke-test' -PassThru -RedirectStandardOutput $smokeOut -RedirectStandardError (Join-Path $resultRoot "$Stage-smoke-stderr.txt")
    $null = $app.Handle
    if (-not $app.WaitForExit(90000)) { throw 'Smoke timed out' }
    $result.smoke_exit = $app.ExitCode
    $result.smoke_stdout = (Get-Content -LiteralPath $smokeOut -Raw).Trim()
    if ($app.ExitCode -ne 0 -or $result.smoke_stdout -ne 'LINTRA_DESKTOP_READY') { throw 'Smoke without READY and exit 0' }

    $profile = Join-Path $data 'webview'
    $result.webview_profile = [ordered]@{ path = $profile; exists = Test-Path -LiteralPath (Join-Path $profile 'EBWebView') }
    if (-not $result.webview_profile.exists) { throw 'WebView2 profile not in %LOCALAPPDATA%\Lintra\webview' }
    $defaults = @((Join-Path $env:APPDATA 'it.lintra.desktop'), (Join-Path $env:LOCALAPPDATA 'it.lintra.desktop'))
    $result.tauri_default_folders = @($defaults | Where-Object { Test-Path -LiteralPath $_ })
    if ($result.tauri_default_folders.Count -ne 0) { throw 'Data in a Tauri default folder' }

    $result.program_files_unchanged = ((Get-InstallManifest) -join "`n") -ceq ($before -join "`n")
    if (-not $result.program_files_unchanged) { throw 'Ordinary use changed Program Files' }
    $probe = Join-Path $installRoot "p8-04-write-probe-$env:USERNAME.txt"
    try {
        [IO.File]::Open($probe, [IO.FileMode]::CreateNew).Dispose()
        Remove-Item -LiteralPath $probe -Force
        throw 'Program Files writable by a standard account'
    } catch [UnauthorizedAccessException] { $result.program_files_write = 'denied' }

    if ($Other) {
        $otherData = "C:\Users\$Other\AppData\Local\Lintra"
        $denied = @()
        foreach ($attempt in @(
                { Get-ChildItem -LiteralPath $otherData -Force -ErrorAction Stop | Out-Null },
                { [IO.File]::ReadAllBytes("$otherData\qualification-sentinel.txt") | Out-Null },
                { [IO.File]::ReadAllBytes("$otherData\config\resource-budget.json") | Out-Null })) {
            try { & $attempt; throw "Read of $Other data allowed" }
            catch [UnauthorizedAccessException] { $denied += 'denied' }
            catch { if ($_.Exception.InnerException -is [UnauthorizedAccessException] -or $_.CategoryInfo.Category -eq 'PermissionDenied') { $denied += 'denied' } else { throw } }
        }
        $result.other_account = [ordered]@{ account = $Other; attempts = $denied }
    }
    $result.passed = $true
} catch {
    $result.error = $_.Exception.Message
} finally {
    if ($null -ne $app -and -not $app.HasExited) { Stop-Process -Id $app.Id -Force -ErrorAction SilentlyContinue }
    $result | ConvertTo-Json -Depth 6 | Set-Content -LiteralPath (Join-Path $resultRoot "$Stage-result.json") -Encoding utf8
}
if (-not $result.passed) { exit 1 }

# T-MIG-P8-07: Windows counterpart of extracted_smoke.py (the Windows 11 VM
# has no Python). Same steps and the same result fields, for the zip Actions
# serves for the Windows desktop artifact of T-MIG-P8-06:
# 1. zip digest = the one Actions reported; otherwise the zip is refused before
#    anything is extracted or started;
# 2. extraction into a new folder whose name has spaces and accented letters;
#    exactly the executable, BUILD.json and SHA256SUMS, no folders;
# 3. SHA256SUMS covers exactly the other two files, BUILD.json names the same
#    executable digest;
# 4. smoke: `--smoke-test` as tests/native_smoke.py runs it (exit 0, exactly
#    one LINTRA_DESKTOP_READY line);
# 5. Windows and WebView2 versions recorded;
# 6. negative: a copy with one flipped byte must fail step 3;
# 7. negative: WEBVIEW2_BROWSER_EXECUTABLE_FOLDER set to an empty folder. Tauri
#    shows a modal "Could not find the WebView2 Runtime" dialog and waits for
#    the user: the dialog must appear within 30 s with that text, without
#    READY; after the dialog is closed (WM_CLOSE, the dialog's X button; with
#    a single OK button a message box treats it as OK) the app must end
#    non-zero, and no EdgeUpdate process may appear (no online repair).
# Every started app is owned by a try/finally that kills (if still running),
# waits for and releases it before the extraction folder is removed, also
# when the script fails midway. -InjectDialogFailure throws right after the
# negative's launch: the fault-injection check of that cleanup.
# Must run in the real console session of a standard user (scheduled task,
# Interactive/Limited): WebView2 needs a desktop, SSH's session 0 has none.
# Written for Windows PowerShell 5.1: no BOM in the output, the accented folder
# name built from code points so the script's own encoding does not matter.
param(
    [Parameter(Mandatory)] [string] $Zip,
    [Parameter(Mandatory)] [string] $ExpectedSha256,
    [Parameter(Mandatory)] [string] $Output,
    [switch] $InjectDialogFailure
)
$ErrorActionPreference = 'Stop'
# The result must not replace the zip under test. While the zip is held open,
# opening an existing result exclusively fails if it is the same file, whatever
# its spelling (relative, 8.3, link): the filesystem decides. Nothing is written.
$held = [IO.File]::Open($Zip, 'Open', 'Read', 'Read')
try { if ([IO.File]::Exists($Output)) { [IO.File]::Open($Output, 'Open', 'Write', 'None').Dispose() } }
catch { throw "-Output is the zip itself or cannot be written: $Output ($($_.Exception.Message))" }
finally { $held.Dispose() }
Add-Type -AssemblyName System.IO.Compression.FileSystem
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type @'
using System.Runtime.InteropServices;
public static class LintraExtractedSmoke {
    [DllImport("kernel32.dll")] public static extern uint WTSGetActiveConsoleSessionId();
    [DllImport("user32.dll")] public static extern bool PostMessage(System.IntPtr window, uint message, System.IntPtr w, System.IntPtr l);
}
'@

function Get-Sha256([byte[]] $Bytes) {
    $sha = [Security.Cryptography.SHA256]::Create()
    try { return ([BitConverter]::ToString($sha.ComputeHash($Bytes)) -replace '-', '').ToLowerInvariant() }
    finally { $sha.Dispose() }
}

function Test-ArtifactFolder([string] $Folder) {
    $names = @(Get-ChildItem -LiteralPath $Folder -Force | ForEach-Object Name | Sort-Object)
    if ($names.Count -ne 3 -or ($names -join '|') -ne 'BUILD.json|lintra-desktop.exe|SHA256SUMS') {
        throw "unexpected files: $($names -join ', ')"
    }
    $listed = @{}
    foreach ($line in [IO.File]::ReadAllLines((Join-Path $Folder 'SHA256SUMS'))) {
        $parts = $line -split '  ', 2
        if ($parts.Count -ne 2 -or $listed.ContainsKey($parts[1])) { throw "malformed SHA256SUMS line: $line" }
        $listed[$parts[1]] = $parts[0]
    }
    if ((@($listed.Keys | Sort-Object) -join '|') -ne 'BUILD.json|lintra-desktop.exe') { throw "SHA256SUMS lists $($listed.Keys -join ', ')" }
    foreach ($name in $listed.Keys) {
        if ((Get-Sha256 ([IO.File]::ReadAllBytes((Join-Path $Folder $name)))) -ne $listed[$name]) { throw "digest mismatch: $name" }
    }
    $build = [IO.File]::ReadAllText((Join-Path $Folder 'BUILD.json')) | ConvertFrom-Json
    if ($build.binary_sha256 -ne $listed['lintra-desktop.exe'] -or $build.product -ne 'desktop') { throw 'BUILD.json does not describe this executable' }
    return $build
}

function Get-EdgeUpdatePids { @(Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.ProcessName -like '*EdgeUpdate*' } | ForEach-Object Id) }

function Start-App([string] $Exe, [string] $WorkDir, [hashtable] $Environment) {
    $info = New-Object Diagnostics.ProcessStartInfo
    $info.FileName = $Exe
    $info.Arguments = '--smoke-test'
    $info.WorkingDirectory = $WorkDir
    $info.UseShellExecute = $false
    $info.RedirectStandardOutput = $true
    $info.RedirectStandardError = $true
    foreach ($key in $Environment.Keys) { $info.EnvironmentVariables[$key] = $Environment[$key] }
    $process = [Diagnostics.Process]::Start($info)
    # SessionId is only readable while the process runs.
    return @{ process = $process; session = $process.SessionId
              stdout = $process.StandardOutput.ReadToEndAsync(); stderr = $process.StandardError.ReadToEndAsync() }
}

function Stop-App($started, [int] $TimeoutMs) {
    $process = $started.process
    $hung = -not $process.WaitForExit($TimeoutMs)
    if ($hung) { $process.Kill(); $process.WaitForExit(10000) | Out-Null }
    return @{ exit_code = $(if ($hung) { $null } else { $process.ExitCode }); hung = $hung
              stdout = $started.stdout.Result; stderr = $started.stderr.Result; session = $started.session }
}

function Close-App($started) {
    # Only the process this script started: kill if still running, wait, release.
    $process = $started.process
    try { if (-not $process.HasExited) { $process.Kill(); $process.WaitForExit(10000) | Out-Null } }
    finally { $process.Dispose() }
}

function Find-ErrorDialog($process, [int] $TimeoutMs) {
    # The dialog is the process's main window; its text is read through UI Automation.
    $deadline = [DateTime]::UtcNow.AddMilliseconds($TimeoutMs)
    while ([DateTime]::UtcNow -lt $deadline -and -not $process.HasExited) {
        $process.Refresh()
        if ($process.MainWindowHandle -ne [IntPtr]::Zero -and $process.MainWindowTitle -eq 'Error') {
            $window = [Windows.Automation.AutomationElement]::FromHandle($process.MainWindowHandle)
            $all = $window.FindAll([Windows.Automation.TreeScope]::Descendants, [Windows.Automation.Condition]::TrueCondition)
            $texts = @($all | ForEach-Object { $_.Current.Name } | Where-Object { $_ } | Select-Object -Unique)
            return @{ title = $process.MainWindowTitle; texts = $texts; handle = $process.MainWindowHandle }
        }
        Start-Sleep -Milliseconds 250
    }
    return $null
}

$identity = [Security.Principal.WindowsIdentity]::GetCurrent()
$session = (Get-Process -Id $PID).SessionId
$current = Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion'
$webview = (Get-ItemProperty 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}' -ErrorAction SilentlyContinue).pv
$record = [ordered]@{
    artifact = Split-Path -Leaf $Zip
    # ProductName still says "Windows 10" on Windows 11; build 22000+ is Windows 11.
    os = [ordered]@{ system = 'Windows'; windows_11 = [int]$current.CurrentBuildNumber -ge 22000
                     registry_product_name = $current.ProductName; display_version = $current.DisplayVersion
                     build = "$($current.CurrentBuildNumber).$($current.UBR)"; machine = $env:PROCESSOR_ARCHITECTURE }
    webview = [ordered]@{ runtime = 'WebView2'; version = $webview; registry = 'HKLM' }
    user = $identity.Name
    elevated = ([Security.Principal.WindowsPrincipal] $identity).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
    session = $session
    console_session = [LintraExtractedSmoke]::WTSGetActiveConsoleSessionId()
}
if ($record.elevated -or $session -eq 0 -or $session -ne $record.console_session) {
    throw 'A non-elevated active console desktop is required; SSH session 0 is insufficient'
}

$record.zip_sha256 = Get-Sha256 ([IO.File]::ReadAllBytes($Zip))
$record.zip_digest_matches_actions = $record.zip_sha256 -eq ($ExpectedSha256 -replace '^sha256:', '')
if (-not $record.zip_digest_matches_actions) {
    $record.rejected_before_extraction = $true
    $record.passed = $false
    [IO.File]::WriteAllText($Output, ($record | ConvertTo-Json -Depth 6), (New-Object Text.UTF8Encoding($false)))
    'EXTRACTED_SMOKE_FAIL zip digest differs from Actions'
    exit 1
}
$folderName = 'Lintra prova ' + [char]0xE0 + [char]0xE8 + ' ' + [Guid]::NewGuid().ToString('N').Substring(0, 8)
$scratch = Join-Path ([IO.Path]::GetTempPath()) $folderName
New-Item -ItemType Directory -Path $scratch | Out-Null
try {
    $folder = Join-Path $scratch 'artifact'
    New-Item -ItemType Directory -Path $folder | Out-Null
    $archive = [IO.Compression.ZipFile]::OpenRead($Zip)
    try {
        $entries = @($archive.Entries)
        $names = @($entries | ForEach-Object FullName | Sort-Object)
        if ($names.Count -ne 3 -or ($names -join '|') -ne 'BUILD.json|lintra-desktop.exe|SHA256SUMS') { throw "unexpected artifact inventory: $($names -join ', ')" }
        foreach ($entry in $entries) { [IO.Compression.ZipFileExtensions]::ExtractToFile($entry, (Join-Path $folder $entry.FullName)) }
    } finally { $archive.Dispose() }
    $build = Test-ArtifactFolder $folder
    $exe = Join-Path $folder 'lintra-desktop.exe'
    $record.extraction_path = $folder
    $record.binary_sha256 = $build.binary_sha256
    $record.source_sha = $build.source_sha
    $record.ci_run = $build.ci_run.GITHUB_RUN_ID

    $started = Start-App $exe $scratch @{}
    try { $smoke = Stop-App $started 60000 } finally { Close-App $started }
    $ready = @(($smoke.stdout -split "`r?`n") | Where-Object { $_ -eq 'LINTRA_DESKTOP_READY' }).Count
    $smoke.passed = (-not $smoke.hung) -and $smoke.exit_code -eq 0 -and $ready -eq 1 -and $smoke.session -eq $session
    $record.smoke = $smoke

    $tampered = Join-Path $scratch 'tampered'
    Copy-Item -LiteralPath $folder -Destination $tampered -Recurse
    $target = Join-Path $tampered 'lintra-desktop.exe'
    $bytes = [IO.File]::ReadAllBytes($target)
    $bytes[[int]($bytes.Length / 2)] = $bytes[[int]($bytes.Length / 2)] -bxor 0xFF
    [IO.File]::WriteAllBytes($target, $bytes)
    try { Test-ArtifactFolder $tampered | Out-Null; $record.tampered = @{ rejected = $false; passed = $false } }
    catch { $record.tampered = @{ rejected = $true; error = $_.Exception.Message; passed = $true } }

    $empty = Join-Path $scratch 'empty webview2 runtime'
    New-Item -ItemType Directory -Path $empty | Out-Null
    $before = Get-EdgeUpdatePids
    $started = Start-App $exe $scratch @{ WEBVIEW2_BROWSER_EXECUTABLE_FOLDER = $empty }
    try {
        if ($InjectDialogFailure) { throw 'injected failure after the launch, before the dialog is handled' }
        $dialog = Find-ErrorDialog $started.process 30000
        $closed = [bool]$dialog -and [LintraExtractedSmoke]::PostMessage($dialog.handle, 0x0010, [IntPtr]::Zero, [IntPtr]::Zero)
        $missing = Stop-App $started 30000
    } finally { Close-App $started }
    $missing.dialog_title = $dialog.title
    $missing.dialog_texts = $dialog.texts
    $missing.dialog_closed = $closed
    $missing.new_edgeupdate_processes = @(Get-EdgeUpdatePids | Where-Object { $before -notcontains $_ })
    $missing.method = 'WEBVIEW2_BROWSER_EXECUTABLE_FOLDER set to an empty folder'
    $missing.passed = $closed -and (@($dialog.texts) -match 'Could not find the WebView2 Runtime').Count -gt 0 -and
        (-not $missing.hung) -and $null -ne $missing.exit_code -and $missing.exit_code -ne 0 -and
        $missing.stdout -notmatch 'LINTRA_DESKTOP_READY' -and $missing.new_edgeupdate_processes.Count -eq 0
    $record.missing_runtime = $missing
} finally {
    Remove-Item -LiteralPath $scratch -Recurse -Force -ErrorAction SilentlyContinue
}
$record.extraction_folder_removed = -not (Test-Path -LiteralPath $scratch)
$record.passed = $record.zip_digest_matches_actions -and $record.smoke.passed -and $record.tampered.passed -and
    $record.missing_runtime.passed -and $record.extraction_folder_removed
[IO.File]::WriteAllText($Output, ($record | ConvertTo-Json -Depth 6), (New-Object Text.UTF8Encoding($false)))
if ($record.passed) { 'EXTRACTED_SMOKE_PASS' } else { 'EXTRACTED_SMOKE_FAIL'; exit 1 }

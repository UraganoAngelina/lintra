# M-FLUSSI-05 review R1-01 (bench of U-REL-02, adapted): one functional
# stage of a standard account in its own console session (scheduled task,
# Interactive, Limited). Starts the installed candidate with no external
# bundle (clean install: no LINTRA_SCHEMA_DIR or LINTRA_REFERENCE_DATA_DIR)
# and the WebView2 DevTools port open for this process only, runs flows.js in
# the page and answers each native dialog with Win32 messages in the order the
# flow opens it. Writes result.json, a capture and the account's data manifest
# to C:\LintraMF05\out\<account>-func-<stage>.
#   -Stage first   catalog, LocalOnly of every trace of CAD and SIOC, key and
#                  flow archives, Full of SIOC and CAD with the automatic
#                  commit, XLSX import into the account folder and its runs,
#                  XLSX and CSV export, history read, record, backup, restore
#   -Stage reopen-update, reopen-reinstall
#                  after the update and after uninstall and reinstall:
#                  imported flow, remembered key, both histories and the record
#   -Stage other   the other account: its catalog has only the embedded flows
#                  (the imported one stays in the account that imported it)
param([Parameter(Mandatory)][ValidateSet('first', 'reopen-update', 'reopen-reinstall', 'other')][string]$Stage)
$ErrorActionPreference = 'Stop'; $ProgressPreference = 'SilentlyContinue'
$bench = 'C:\LintraMF05'
$user = $env:USERNAME
$out = Join-Path $bench "out\$user-func-$Stage"
if (Test-Path -LiteralPath $out) { throw "Refusing to overwrite $out" }
New-Item -ItemType Directory -Path $out | Out-Null
$exe = 'C:\Program Files\Lintra\lintra-desktop.exe'
$local = $env:LOCALAPPDATA
$keyDir = Join-Path $local 'LintraMF05Key'
$keyFile = Join-Path $keyDir 'hmac.key'
$reports = Join-Path $env:USERPROFILE 'Documents\LintraMF05'
# One public synthetic key per account (32 bytes), never a real one.
$keyText = @{ 'lintra-agent' = 'PUBLIC-SYNTHETIC-M-FLUSSI05-K-01'; 'lintra-test2' = 'PUBLIC-SYNTHETIC-M-FLUSSI05-K-02' }[$user]
$keyId = @{ 'lintra-agent' = 'mf05-a'; 'lintra-test2' = 'mf05-b' }[$user]
$other = @{ 'lintra-agent' = 'lintra-test2'; 'lintra-test2' = 'lintra-agent' }[$user]
if (-not $keyText) { throw "Unexpected account $user" }
$result = [ordered]@{ account = $user; stage = $Stage; started_utc = [DateTime]::UtcNow.ToString('o'); typed_without_foreground = 0 }

Add-Type -AssemblyName System.Drawing, System.Windows.Forms
Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class RelWin {
    [StructLayout(LayoutKind.Sequential)] public struct Rect { public int Left, Top, Right, Bottom; }
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr w, out Rect r);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr w);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr w);
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] static extern void keybd_event(byte vk, byte scan, uint flags, UIntPtr extra);
    // Windows lets a background process take the foreground right after a
    // key event of its own; an Alt tap is the documented-neutral one.
    [DllImport("user32.dll")] static extern bool AttachThreadInput(uint a, uint b, bool attach);
    [DllImport("kernel32.dll")] static extern uint GetCurrentThreadId();
    public static bool Front(IntPtr w) {
        for (int i = 0; i < 10; i++) {
            keybd_event(0x12, 0, 0, UIntPtr.Zero); keybd_event(0x12, 0, 2, UIntPtr.Zero);
            uint unused; uint owner = GetWindowThreadProcessId(GetForegroundWindow(), out unused);
            uint me = GetCurrentThreadId();
            bool attached = owner != 0 && owner != me && AttachThreadInput(me, owner, true);
            SetForegroundWindow(w);
            if (attached) AttachThreadInput(me, owner, false);
            System.Threading.Thread.Sleep(200);
            if (GetForegroundWindow() == w) return true;
        }
        return false;
    }
    [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr w, uint msg, IntPtr wp, IntPtr lp);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr SendMessage(IntPtr w, uint msg, IntPtr wp, string lp);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr SendMessage(IntPtr w, uint msg, IntPtr wp, System.Text.StringBuilder lp);
    [DllImport("user32.dll")] public static extern IntPtr GetDlgItem(IntPtr w, int id);
    [DllImport("user32.dll")] static extern IntPtr GetParent(IntPtr w);
    [DllImport("user32.dll")] static extern bool EnumChildWindows(IntPtr w, EnumProc f, IntPtr l);
    // The name box of a common file dialog: the folder picker's «Cartella:»
    // edit (id 1152), else the visible Edit whose parent is a ComboBox (file
    // name); the search box sits elsewhere.
    public static IntPtr NameBox(IntPtr dialog) {
        IntPtr folder = GetDlgItem(dialog, 1152);
        if (folder != IntPtr.Zero && Class(folder) == "Edit" && IsWindowVisible(folder)) return folder;
        IntPtr found = IntPtr.Zero;
        EnumChildWindows(dialog, (w, l) => { if (Class(w) == "Edit" && IsWindowVisible(w) && Class(GetParent(w)) == "ComboBox") { found = w; return false; } return true; }, IntPtr.Zero);
        return found;
    }
    [DllImport("user32.dll")] static extern int GetDlgCtrlID(IntPtr w);
    // Diagnostics: every child window of a dialog (class, id, text, visible).
    public static string[] Children(IntPtr dialog) {
        var list = new System.Collections.Generic.List<string>();
        EnumChildWindows(dialog, (w, l) => { list.Add(Class(w) + "|" + GetDlgCtrlID(w) + "|" + Text(w) + "|" + IsWindowVisible(w)); return true; }, IntPtr.Zero);
        return list.ToArray();
    }
    // Types into an edit without the foreground: WM_SETTEXT empties it, then
    // one WM_CHAR per character, as the keyboard would; returns the text held.
    public static string TypeChars(IntPtr w, string value) {
        SendMessage(w, 0x000C, IntPtr.Zero, "");
        foreach (char c in value) SendMessage(w, 0x0102, (IntPtr)c, (string)null);
        var b = new System.Text.StringBuilder(1024); SendMessage(w, 0x000D, (IntPtr)1024, b); return b.ToString();
    }
    // WM_SETTEXT then WM_GETTEXT: the text the control really holds.
    public static string SetText(IntPtr w, string value) {
        SendMessage(w, 0x000C, IntPtr.Zero, value);
        var b = new System.Text.StringBuilder(1024); SendMessage(w, 0x000D, (IntPtr)1024, b); return b.ToString();
    }
    [DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr value);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr w, out uint pid);
    [DllImport("kernel32.dll")] public static extern uint WTSGetActiveConsoleSessionId();
    delegate bool EnumProc(IntPtr w, IntPtr l);
    [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc f, IntPtr l);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetWindowText(IntPtr w, System.Text.StringBuilder s, int n);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr w, System.Text.StringBuilder s, int n);
    public static string Text(IntPtr w) { var b = new System.Text.StringBuilder(512); GetWindowText(w, b, 512); return b.ToString(); }
    public static string Class(IntPtr w) { var b = new System.Text.StringBuilder(256); GetClassName(w, b, 256); return b.ToString(); }
    // Visible top-level windows of the process with this class and title; null
    // matches any (PowerShell passes [NullString]::Value, not $null, for null).
    public static IntPtr[] Find(uint pid, string cls, string title) {
        var list = new System.Collections.Generic.List<IntPtr>();
        EnumWindows((w, l) => { uint p; GetWindowThreadProcessId(w, out p);
            if (p == pid && IsWindowVisible(w) && (cls == null || Class(w) == cls) && (title == null || Text(w) == title)) list.Add(w);
            return true; }, IntPtr.Zero);
        return list.ToArray();
    }
}
'@
if (-not [RelWin]::SetProcessDpiAwarenessContext([IntPtr]::new(-4))) { throw 'Cannot make the bench DPI aware' }
$result.console_session = [RelWin]::WTSGetActiveConsoleSessionId()
$result.process_session = (Get-Process -Id $PID).SessionId
$result.elevated = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)

function Get-Sha256([string]$path) { (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash.ToLowerInvariant() }

# The other account's data must stay out of reach (two accounts, one machine).
# Only an explicit denial proves it: Windows denies what exists, and says "not
# found" of what does not. The first stage runs before the other profile is
# created, so there a missing folder is no proof, and is recorded as such.
function Get-OtherListing([string]$path, [string]$stage) {
    try { Get-ChildItem -LiteralPath $path -ErrorAction Stop | Out-Null; 'allowed' }
    catch [System.UnauthorizedAccessException] { 'denied' }
    catch [System.Management.Automation.ItemNotFoundException] { if ($stage -eq 'first') { 'not_applicable' } else { 'missing' } }
    catch { "$($_.Exception.GetType().Name)" }
}
$result.other_account_listing = Get-OtherListing "C:\Users\$other\AppData\Local\Lintra" $Stage

if ($Stage -eq 'first') {
    if (Test-Path -LiteralPath $keyDir) { throw 'Key folder already present on a first stage' }
    New-Item -ItemType Directory -Path $keyDir, $reports -Force | Out-Null
    [IO.File]::WriteAllBytes($keyFile, [Text.Encoding]::ASCII.GetBytes($keyText))
    # The core accepts a key readable only by this account and SYSTEM.
    icacls $keyFile /inheritance:r /grant:r "${env:USERDOMAIN}\${user}:F" '*S-1-5-18:F' | Out-Null
    if ($LASTEXITCODE -ne 0) { throw 'icacls on the key failed' }
}
$data = Join-Path $local 'Lintra'
$backups = Join-Path $data 'backups'
$fixtures = Join-Path $bench 'fixtures'
# The answers, in the order flows.js opens the dialogs.
$answers = [System.Collections.Generic.Queue[object]]::new()
function Want([string]$kind, $value) { $answers.Enqueue([pscustomobject]@{ kind = $kind; value = $value }) }
if ($Stage -eq 'first') {
    foreach ($trace in 'A', 'B1', 'B2', 'C', 'D') { Want open (Join-Path $fixtures "CAD\$trace\valid.dat") }
    foreach ($trace in '1', '2', '3') { Want open (Join-Path $fixtures "SIOC\$trace\valid.dat") }
    Want open $keyFile
    foreach ($trace in '1', '2', '3') { Want open (Join-Path $fixtures "full\sioc-$trace.dat") }
    foreach ($trace in 'A', 'B1', 'B2', 'C', 'D') { Want open (Join-Path $fixtures "full\cad-$trace.dat") }
    Want open (Join-Path $fixtures 'structural\regionale.xlsx')
    Want open (Join-Path $fixtures 'structural\valid.txt')
    Want open (Join-Path $fixtures 'structural\invalid.txt')
    Want save (Join-Path $reports 'esempio.xlsx')
    Want save (Join-Path $reports 'esempio.csv')
    Want record @('501', '000000000001')
    Want folder { Get-ChildItem -LiteralPath $backups -Directory | Sort-Object CreationTimeUtc | Select-Object -Last 1 -ExpandProperty FullName }
} elseif ($Stage -like 'reopen-*') {
    Want open (Join-Path $fixtures 'structural\valid.txt')
    Want record @('501', '000000000001')
}

# Common dialogs are answered with plain Win32 messages: the managed UI
# Automation client of Windows PowerShell exposes their controls only as panes.
function Set-Box([IntPtr]$box, [string]$value, [string]$what) {
    if ($box -eq [IntPtr]::Zero) { throw "No $what box" }
    $held = [RelWin]::SetText($box, $value)
    if ($held -ne $value) { throw "The $what box holds «$held»" }
}
# Types into the focused name box of the dialog and presses Invio.
function Type-Keys([IntPtr]$dialog, [string]$value) {
    if (-not [RelWin]::Front($dialog)) {
        # Without the foreground: the characters straight to the name box,
        # then the default button.
        $box = [RelWin]::NameBox($dialog)
        if ($box -eq [IntPtr]::Zero) { throw 'No foreground and no name box' }
        $held = [RelWin]::TypeChars($box, $value)
        if ($held -ne $value) { throw "The name box holds «$held»" }
        $script:result.typed_without_foreground += 1
        Start-Sleep -Milliseconds 300
        Click $dialog 1
        return
    }
    $typed = [regex]::Replace($value, '[+^%~(){}\[\]]', '{$0}')
    [Windows.Forms.SendKeys]::SendWait('^a' + $typed)
    Start-Sleep -Milliseconds 300
    [Windows.Forms.SendKeys]::SendWait('{ENTER}')
}
function Click([IntPtr]$dialog, [int]$id) {
    $button = [RelWin]::GetDlgItem($dialog, $id)
    if ($button -eq [IntPtr]::Zero) { throw "No button $id" }
    [RelWin]::PostMessage($button, 0x00F5, [IntPtr]::Zero, [IntPtr]::Zero) | Out-Null  # BM_CLICK
}
$dialogs = [System.Collections.Generic.List[object]]::new()
function Answer([IntPtr]$hwnd) {
    $title = [RelWin]::Text($hwnd)
    if ($answers.Count -eq 0) { throw "Unexpected dialog «$title»" }
    $answer = $answers.Dequeue()
    $value = if ($answer.value -is [scriptblock]) { & $answer.value } else { $answer.value }
    # The dialog finishes building its controls after it shows.
    Start-Sleep -Milliseconds 1500
    $script:result.last_dialog_children = @([RelWin]::Children($hwnd))
    switch ($answer.kind) {
        'open' { Set-Box ([RelWin]::NameBox($hwnd)) $value 'name'; Click $hwnd 1 }
        # Folder picker: type the folder, Invio opens it, then «Seleziona
        # cartella» (id 1) chooses the folder shown.
        'folder' {
            if ([RelWin]::Front($hwnd)) {
                Type-Keys $hwnd $value
                Start-Sleep -Milliseconds 1500
                # Invio may already have chosen the folder and closed the dialog.
                if ([RelWin]::IsWindowVisible($hwnd)) { Click $hwnd 1 }
            } else {
                $held = [RelWin]::TypeChars([RelWin]::NameBox($hwnd), $value)
                if ($held -ne $value) { throw "The folder box holds «$held»" }
                $script:result.typed_without_foreground += 1
                Start-Sleep -Milliseconds 300
                Click $hwnd 1
            }
        }
        # The save dialog keeps its own default name when the box is set by
        # message (it then saved to the last folder): type it, as an operator.
        'save' { Type-Keys $hwnd $value }
        'ok' { if ($title -ne $value) { throw "Confirmation «$title», expected «$value»" }; Click $hwnd 1 }
        'record' { for ($i = 0; $i -lt $value.Count; $i++) { Set-Box ([RelWin]::GetDlgItem($hwnd, 100 + $i)) $value[$i] "key $i" }; Click $hwnd 1 }
    }
    $shown = if ($answer.kind -in 'open', 'save', 'folder') { Split-Path -Leaf $value } elseif ($answer.kind -eq 'record') { $value -join '/' } else { $value }
    $dialogs.Add([ordered]@{ title = $title; kind = $answer.kind; answer = $shown })
    $script:result.Remove('last_dialog_children')
    # The dialog goes away before the next one may come.
    $deadline = [DateTime]::UtcNow.AddSeconds(20)
    while ([RelWin]::IsWindowVisible($hwnd) -and [DateTime]::UtcNow -lt $deadline) { Start-Sleep -Milliseconds 200 }
    if ([RelWin]::IsWindowVisible($hwnd)) {
        $screen = [Windows.Forms.Screen]::PrimaryScreen.Bounds
        $bitmap = New-Object Drawing.Bitmap $screen.Width, $screen.Height
        $graphics = [Drawing.Graphics]::FromImage($bitmap)
        $graphics.CopyFromScreen(0, 0, 0, 0, $bitmap.Size)
        $bitmap.Save((Join-Path $out 'dialog-still-open.png'), [Drawing.Imaging.ImageFormat]::Png)
        $graphics.Dispose(); $bitmap.Dispose()
        $script:result.stuck_dialog = [ordered]@{ title = $title; children = @([RelWin]::Children($hwnd)); windows = @([RelWin]::Find([uint32]$app.Id, [NullString]::Value, [NullString]::Value) | ForEach-Object { "$([RelWin]::Class($_))|$([RelWin]::Text($_))" }) }
        throw "Dialog «$title» still open after the answer"
    }
}

# DevTools client over the port of this process only (loopback).
$script:cdpId = 0
function Cdp([string]$method, $params) {
    $script:cdpId++
    $message = [ordered]@{ id = $script:cdpId; method = $method; params = $params } | ConvertTo-Json -Depth 10 -Compress
    $bytes = [Text.Encoding]::UTF8.GetBytes($message)
    $script:ws.SendAsync([ArraySegment[byte]]::new($bytes), [Net.WebSockets.WebSocketMessageType]::Text, $true, [Threading.CancellationToken]::None).Wait()
    $buffer = New-Object byte[] 65536
    for (;;) {
        $stream = New-Object IO.MemoryStream
        do {
            $read = $script:ws.ReceiveAsync([ArraySegment[byte]]::new($buffer), [Threading.CancellationToken]::None).GetAwaiter().GetResult()
            $stream.Write($buffer, 0, $read.Count)
        } while (-not $read.EndOfMessage)
        $reply = [Text.Encoding]::UTF8.GetString($stream.ToArray()) | ConvertFrom-Json
        if ($reply.id -eq $script:cdpId) {
            if ($reply.error) { throw "CDP $method error $($reply.error.message)" }
            return $reply.result
        }
    }
}
function Evaluate([string]$expression) {
    $answer = Cdp 'Runtime.evaluate' @{ expression = $expression; returnByValue = $true }
    if ($answer.exceptionDetails) { throw "Page exception: $($answer.exceptionDetails.exception.description)" }
    $answer.result.value
}

# Clean install: no external bundle for this process, whatever the account had.
Remove-Item Env:LINTRA_SCHEMA_DIR, Env:LINTRA_REFERENCE_DATA_DIR -ErrorAction SilentlyContinue
$result.external_bundle_env = @('LINTRA_SCHEMA_DIR', 'LINTRA_REFERENCE_DATA_DIR' | Where-Object { [Environment]::GetEnvironmentVariable($_, 'User') -or [Environment]::GetEnvironmentVariable($_, 'Machine') })
$env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = '--remote-debugging-port=9227'
$result.exe_sha256 = Get-Sha256 $exe
$result.exe_file_version = (Get-Item -LiteralPath $exe).VersionInfo.FileVersion
$app = Start-Process -FilePath $exe -PassThru
$null = $app.Handle
$result.app_pid = $app.Id
try {
    $deadline = [DateTime]::UtcNow.AddSeconds(90)
    $page = $null
    while (-not $page -and [DateTime]::UtcNow -lt $deadline) {
        try { $page = @(Invoke-RestMethod -Uri 'http://127.0.0.1:9227/json/list' -TimeoutSec 3) | Where-Object { $_.type -eq 'page' -and $_.url -like 'http://tauri.localhost/*' } | Select-Object -First 1 } catch { }
        if (-not $page) { Start-Sleep -Milliseconds 500 }
    }
    if (-not $page) { throw 'No WebView2 page on the DevTools port' }
    $result.page_url = $page.url
    $script:ws = [Net.WebSockets.ClientWebSocket]::new()
    $script:ws.ConnectAsync([Uri]$page.webSocketDebuggerUrl, [Threading.CancellationToken]::None).Wait()
    # The page has loaded the app (React mounted, the service answered).
    $deadline = [DateTime]::UtcNow.AddSeconds(60)
    while (-not (Evaluate "!!document.querySelector('nav')") -and [DateTime]::UtcNow -lt $deadline) { Start-Sleep -Milliseconds 500 }
    $config = @{ stage = $Stage; keyId = $keyId } | ConvertTo-Json -Compress
    $null = Evaluate "window.__mf05Config = $config;"
    $null = Evaluate ([IO.File]::ReadAllText((Join-Path $bench 'flows.js')))
    $deadline = [DateTime]::UtcNow.AddMinutes(25)
    for (;;) {
        foreach ($dialog in [RelWin]::Find([uint32]$app.Id, '#32770', [NullString]::Value)) { Answer $dialog }
        $state = Evaluate 'JSON.stringify({ done: window.__mf05.done, steps: window.__mf05.steps.length })' | ConvertFrom-Json
        if ($state.done) { break }
        if ([DateTime]::UtcNow -gt $deadline) { throw 'Flow still running after 25 minutes' }
        if ($app.HasExited) { throw "Lintra exited with $($app.ExitCode) during the flow" }
        Start-Sleep -Milliseconds 300
    }
    $result.flow = Evaluate 'JSON.stringify(window.__mf05)' | ConvertFrom-Json
    $result.unanswered = $answers.Count
} catch {
    $result.bench_error = "$_"
} finally {
    $result.dialogs = @($dialogs)
    $window = [RelWin]::Find([uint32]$app.Id, [NullString]::Value, 'Lintra') | Select-Object -First 1
    if ($window) {
        [RelWin]::SetForegroundWindow($window) | Out-Null
        Start-Sleep -Milliseconds 500
        $rect = New-Object RelWin+Rect
        [RelWin]::GetWindowRect($window, [ref]$rect) | Out-Null
        $width = $rect.Right - $rect.Left; $height = $rect.Bottom - $rect.Top
        if ($width -gt 0 -and $height -gt 0) {
            $bitmap = New-Object Drawing.Bitmap $width, $height
            $graphics = [Drawing.Graphics]::FromImage($bitmap)
            $graphics.CopyFromScreen($rect.Left, $rect.Top, 0, 0, $bitmap.Size)
            $bitmap.Save((Join-Path $out 'window.png'), [Drawing.Imaging.ImageFormat]::Png)
            $graphics.Dispose(); $bitmap.Dispose()
        }
        [RelWin]::PostMessage($window, 0x0010, [IntPtr]::Zero, [IntPtr]::Zero) | Out-Null
    }
    if ($script:ws) { $script:ws.Dispose() }
    if (-not $app.WaitForExit(30000)) { $app.Kill(); $result.closed = 'killed' } else { $result.closed = "exit $($app.ExitCode)" }
}

# The account's data after the stage, as this account sees it.
$roots = [ordered]@{ storico = (Join-Path $data 'storico'); backups = $backups; schemas = (Join-Path $data 'schemas'); key = $keyDir; reports = $reports }
$result.data = foreach ($name in $roots.Keys) {
    $root = $roots[$name]
    $files = if (Test-Path -LiteralPath $root) { @(Get-ChildItem -LiteralPath $root -File -Recurse -Force | Sort-Object FullName | ForEach-Object { [ordered]@{ path = $_.FullName.Substring($root.Length); bytes = $_.Length; sha256 = Get-Sha256 $_.FullName } }) } else { @() }
    [ordered]@{ root = $name; files = $files }
}
$result.passed = (-not $result.bench_error) -and $result.flow.ok -and $result.unanswered -eq 0 -and $result.closed -eq 'exit 0' -and $result.other_account_listing -in 'denied', 'not_applicable' -and -not $result.elevated -and $result.external_bundle_env.Count -eq 0
$result.finished_utc = [DateTime]::UtcNow.ToString('o')
$result | ConvertTo-Json -Depth 8 | Set-Content -LiteralPath (Join-Path $out 'result.json') -Encoding utf8
if (-not $result.passed) { exit 1 }

# Native Windows shell captures and keyboard interaction (T-MIG-P5-01).
#
# Counterpart of native_capture.py for WebView2. Task evidence, not a CI gate.
# Run in the real console session of a standard user (Interactive/Limited
# scheduled task): the script rejects elevated tokens, session 0 and sessions
# other than the active console. Every scenario starts its own process, acts
# only on that process's verified main window (size, foreground, keys via
# SendKeys only while it owns the foreground), captures its client area, then
# closes it normally and requires exit code 0.
#
# Usage: powershell -NoProfile -ExecutionPolicy Bypass -File windows_capture.ps1 <exe> <output-dir> [-Scale2]
#        ... windows_capture.ps1 <exe> <output-dir> -Flows <fixtures-dir> [-Scale2]   (T-MIG-P5-08)
#        ... -Flows <fixtures-dir> -Only <prefix>[,<prefix>]   (G-MIG-6: only those
#        scenarios plus the untouched baselines of their size and theme; no close
#        during a run). Fixtures: tests/windows_fixtures.py.
# Sizes are CSS pixels; the harness is per-monitor DPI aware and converts them
# with the window DPI, so the same scenarios hold at 100% and 200% scaling.
# -Scale2 runs the 200% set (requires a 192 DPI desktop, e.g. 1920x1080 at 200%).
# T-MIG-P7-08 (checkpoint P7): -Flows also runs the injection-* scenarios of
# T-MIG-P7-02 against a loopback collector; -Privacy -Flows runs the privacy
# sessions of T-MIG-P7-03 instead of the scenarios.
param([Parameter(Mandatory)] [string] $Exe, [Parameter(Mandatory)] [string] $Output, [switch] $Scale2, [string] $Flows, [string] $Only, [switch] $Privacy)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
if (Test-Path -LiteralPath $Output) { throw 'Refusing to overwrite capture evidence' }
New-Item -ItemType Directory -Path $Output | Out-Null
Add-Type -AssemblyName System.Drawing, System.Windows.Forms
Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class LintraShellWindow {
    [StructLayout(LayoutKind.Sequential)] public struct Rect { public int Left, Top, Right, Bottom; }
    [StructLayout(LayoutKind.Sequential)] public struct Point { public int X, Y; }
    [DllImport("kernel32.dll")] public static extern uint WTSGetActiveConsoleSessionId();
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr w, out Rect r);
    [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr w, out Rect r);
    [DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr w, ref Point p);
    [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr w, IntPtr after, int x, int y, int cx, int cy, uint flags);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr w);
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr w);
    [DllImport("user32.dll")] public static extern uint GetDpiForWindow(IntPtr w);
    [DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr value);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr w, out uint pid);
    [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr w, uint msg, IntPtr wp, IntPtr lp);
    delegate bool EnumProc(IntPtr w, IntPtr l);
    [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc f, IntPtr l);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetWindowText(IntPtr w, System.Text.StringBuilder s, int n);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr w, System.Text.StringBuilder s, int n);
    static string Text(IntPtr w) { var b = new System.Text.StringBuilder(256); GetWindowText(w, b, 256); return b.ToString(); }
    static string Class(IntPtr w) { var b = new System.Text.StringBuilder(256); GetClassName(w, b, 256); return b.ToString(); }
    // Visible top-level window of the process with this exact title, or zero.
    public static IntPtr FindVisible(uint pid, string title) {
        IntPtr found = IntPtr.Zero;
        EnumWindows((w, l) => { uint p; GetWindowThreadProcessId(w, out p);
            if (p == pid && IsWindowVisible(w) && Text(w) == title) { found = w; return false; } return true; }, IntPtr.Zero);
        return found;
    }
    // Diagnostic list of every top-level window of the process.
    public static string Describe(uint pid) {
        var list = new System.Collections.Generic.List<string>();
        EnumWindows((w, l) => { uint p; GetWindowThreadProcessId(w, out p);
            if (p == pid) list.Add(Class(w) + "|" + Text(w) + "|visible=" + IsWindowVisible(w)); return true; }, IntPtr.Zero);
        return string.Join("; ", list);
    }
}
'@
# Per-monitor v2 awareness: window, client and screen coordinates are physical.
if (-not [LintraShellWindow]::SetProcessDpiAwarenessContext([IntPtr]::new(-4))) { throw 'Cannot make the harness DPI aware' }

# name, client (CSS) size or $null for the whole work area, SendKeys sequence,
# system theme (light/dark). Tab order: skip link, Analisi, Risultati,
# Informazioni, theme radio group. 640x480 exercises the narrow bar; the work
# area (wider than the 960 px breakpoint) exercises the side column. Larger
# fixed sizes are refused explicitly when the monitor cannot hold them.
$scenarios = @(
    @('analisi-640x480', @(640, 480), @(), 'light'),
    @('analisi-workarea', $null, @(), 'light'),
    @('analisi-system-dark-640x480', @(640, 480), @(), 'dark'),
    @('analisi-system-dark-workarea', $null, @(), 'dark'),
    @('keyboard-skip-link-workarea', $null, @('{TAB}'), 'light'),
    @('keyboard-risultati-workarea', $null, @('{TAB}', '{TAB}', '{TAB}', '{ENTER}'), 'light'),
    @('keyboard-risultati-640x480', @(640, 480), @('{TAB}', '{TAB}', '{TAB}', '{ENTER}'), 'light'),
    @('keyboard-informazioni-640x480', @(640, 480), @('{TAB}', '{TAB}', '{TAB}', '{TAB}', '{ENTER}'), 'light'),
    @('keyboard-theme-light-on-dark-workarea', $null, @('{TAB}', '{TAB}', '{TAB}', '{TAB}', '{TAB}', '{DOWN}'), 'dark'),
    @('keyboard-theme-dark-workarea', $null, @('{TAB}', '{TAB}', '{TAB}', '{TAB}', '{TAB}', '{DOWN}', '{DOWN}'), 'light'),
    @('keyboard-theme-dark-640x480', @(640, 480), @('{TAB}', '{TAB}', '{TAB}', '{TAB}', '{TAB}', '{DOWN}', '{DOWN}'), 'light')
)
# 200% set on a 1920x1080 desktop: the work area is 960x492 logical, so a
# 640x480 CSS viewport plus the title bar cannot fit; every scenario uses the
# whole work area (below the 960 px breakpoint). Tab reaches every control.
$scaledScenarios = @(
    @('scale2-analisi-workarea', $null, @(), 'light'),
    @('scale2-analisi-system-dark-workarea', $null, @(), 'dark'),
    @('scale2-keyboard-skip-link-workarea', $null, @('{TAB}'), 'light'),
    @('scale2-keyboard-risultati-workarea', $null, @('{TAB}', '{TAB}', '{TAB}', '{ENTER}'), 'light'),
    @('scale2-keyboard-informazioni-workarea', $null, @('{TAB}', '{TAB}', '{TAB}', '{TAB}', '{ENTER}'), 'light'),
    @('scale2-keyboard-theme-dark-workarea', $null, @('{TAB}', '{TAB}', '{TAB}', '{TAB}', '{TAB}', '{DOWN}', '{DOWN}'), 'light'),
    @('scale2-keyboard-theme-light-on-dark-workarea', $null, @('{TAB}', '{TAB}', '{TAB}', '{TAB}', '{TAB}', '{DOWN}'), 'dark')
)
if ($Scale2) { $scenarios = $scaledScenarios }

# T-MIG-P5-08: P5-02..P5-10 flows on WebView2 with the real IFileOpenDialog.
# Fifth item: options. full = external synthetic Full bundle (S, T, unit,
# year) through LINTRA_SCHEMA_DIR; live = capture while a run is active (the
# indeterminate bar never gives two equal frames); budget = resource-budget.json
# written in %APPDATA%\it.lintra.desktop (Tauri app_config_dir) before launch.
# Steps: WAIT (a Rust round trip), DIALOG:<file> (typed in the owned dialog's
# file name box), TYPE:<text>, otherwise SendKeys. Tab order as on Linux:
# skip link, Analisi, Risultati, Informazioni, theme, flow, version, mode,
# trace (LocalOnly) or the per-trace buttons and parameters (Full).
$T = '{TAB}'
$select = @($T, $T, $T, $T, $T, $T, '{DOWN}', 'WAIT', $T, '{DOWN}', 'WAIT', $T, $T, '{DOWN}', 'WAIT')
$file = $select + @($T, '{ENTER}', 'DIALOG:partial.txt', 'WAIT')
$fileBig = $select + @($T, '{ENTER}', 'DIALOG:big.txt', 'WAIT')
$start = @($T, $T, $T, $T, '{ENTER}', 'WAIT', 'WAIT')
$full = @($T, $T, $T, $T, $T, $T, '{DOWN}', 'WAIT', $T, '{DOWN}', 'WAIT', $T, '{DOWN}', 'WAIT')
$fullFiles = $full + @($T, '{ENTER}', 'DIALOG:fulls.txt', 'WAIT', $T, '{ENTER}', 'DIALOG:fullt.txt', 'WAIT')
$fullBig = $full + @($T, '{ENTER}', 'DIALOG:big.txt', 'WAIT', $T, '{ENTER}', 'DIALOG:onet.txt', 'WAIT')
$params = @($T, 'TYPE:a', $T, 'WAIT', 'TYPE:2026', $T, 'WAIT', $T, $T, $T, '{ENTER}')
$budget = '{"version":1,"measurement_source":"misura sintetica","input_bytes":65536,"reference_bytes":null}'
# G-MIG-6: P6 flows (results, filters, detail, domains, reference, export,
# Full) as on Linux. After a run, shift-Tab x11 from «Avvia analisi» reaches
# Risultati (x13 in Full: two file buttons and two parameters). From the
# section title: Tab x6 «Riga», x9 the grid (Down selects a row), x10 the
# export formats. In the detail Tab x3 is «Mostra il dominio» (LocalOnly)
# or «Mostra il contesto» (Full cross-trace row).
$toResults = @('WAIT', 'WAIT') + @('+{TAB}') * 11 + @('{ENTER}', 'WAIT', 'WAIT', 'WAIT')
$grid = $select + @($T, '{ENTER}', 'DIALOG:invalid.txt', 'WAIT') + $start + $toResults
$fields = $select + @($T, '{ENTER}', 'DIALOG:fields.txt', 'WAIT') + $start + $toResults
$fullResults = $full + @($T, '{ENTER}', 'DIALOG:fullsr.txt', 'WAIT', $T, '{ENTER}', 'DIALOG:badt.txt', 'WAIT') + $params `
    + @('WAIT', 'WAIT', 'WAIT') + @('+{TAB}') * 13 + @('{ENTER}', 'WAIT', 'WAIT', 'WAIT')
$p6Scenarios = @(
    @('results-grid-workarea', $null, $grid, 'light', @{}),
    @('results-filter-line-workarea', $null, ($grid + @($T) * 6 + @('TYPE:42', '{ENTER}', 'WAIT', 'WAIT')), 'light', @{}),
    @('results-guide-workarea', $null, ($fields + @($T) * 9 + @('{DOWN}', 'WAIT', 'WAIT')), 'light', @{}),
    @('results-domain-values-workarea', $null, ($fields + @($T) * 9 + @('{DOWN}', '{DOWN}', 'WAIT', 'WAIT') + @($T) * 3 + @('{ENTER}', 'WAIT', 'WAIT', $T, '{ENTER}', 'WAIT', 'WAIT')), 'light', @{}),
    @('results-reference-workarea', $null, ($fields + @($T) * 9 + @('{DOWN}', '{DOWN}', 'WAIT', 'WAIT') + @($T) * 3 + @('{ENTER}', 'WAIT', 'WAIT', $T, $T, '{ENTER}', 'WAIT', 'WAIT', 'WAIT')), 'light', @{ bundle = 'reference' }),
    @('results-export-jsonl-workarea', $null, ($fields + @($T) * 10 + @('{DOWN}', 'WAIT', $T, '{ENTER}', 'DIALOG:r', 'WAIT', 'WAIT', 'WAIT')), 'light', @{}),
    @('results-full-workarea', $null, $fullResults, 'light', @{ full = $true }),
    @('results-full-detail-context-workarea', $null, ($fullResults + @($T) * 9 + @('{DOWN}', '{DOWN}', 'WAIT', 'WAIT') + @($T) * 3 + @('{ENTER}', 'WAIT', 'WAIT')), 'light', @{ full = $true }),
    @('results-full-export-workarea', $null, ($fullResults + @($T) * 11 + @('{ENTER}', 'DIALOG:rf', 'WAIT', 'WAIT', 'WAIT')), 'light', @{ full = $true })
)
# T-MIG-P7-02 on WebView2, keys of native_capture.py: hostile.txt on the
# hostile bundle (trace and field names, an allowed value), then the grid, the
# detail of the first row and the values of its domain.
$hostile = $select + @($T, '{ENTER}', 'DIALOG:hostile.txt', 'WAIT') + $start + $toResults
$p7Scenarios = @(
    @('injection-results-workarea', $null, $hostile, 'light', @{ bundle = 'hostile' }),
    @('injection-detail-workarea', $null, ($hostile + @($T) * 9 + @('{DOWN}', 'WAIT', 'WAIT')), 'light', @{ bundle = 'hostile' }),
    @('injection-domain-values-workarea', $null, ($hostile + @($T) * 9 + @('{DOWN}', '{DOWN}', 'WAIT', 'WAIT') + @($T) * 3 + @('{ENTER}', 'WAIT', 'WAIT', $T, '{ENTER}', 'WAIT', 'WAIT')), 'light', @{ bundle = 'hostile' })
)
$flowScenarios = @(
    @('analisi-workarea', $null, @(), 'light', @{}),
    @('analisi-dark-workarea', $null, @(), 'dark', @{}),
    @('analisi-640x480', @(640, 480), @(), 'light', @{}),
    @('selection-workarea', $null, $select, 'light', @{}),
    @('input-partial-workarea', $null, $file, 'light', @{}),
    @('input-partial-640x480', @(640, 480), $file, 'light', @{}),
    @('run-completed-workarea', $null, ($file + $start + @('WAIT')), 'light', @{}),
    # live: the run waits for the D09 choice behind the modal dialog and its
    # indeterminate bar keeps sliding (animated since 616a281), so no two equal frames.
    @('budget-warning-workarea', $null, ($file + $start), 'light', @{ budget = $budget; live = $true }),
    @('run-active-workarea', $null, ($fileBig + @($T, $T, $T, $T, '{ENTER}', 'WAIT', 'WAIT')), 'light', @{ live = $true }),
    @('run-cancelled-workarea', $null, ($fileBig + @($T, $T, $T, $T, '{ENTER}', 'WAIT', $T, '{ENTER}', 'WAIT', 'WAIT', 'WAIT')), 'light', @{}),
    @('informazioni-report-workarea', $null, ($file + $start + @('WAIT') + @('+{TAB}') * 10 + @('{ENTER}', 'WAIT')), 'light', @{}),
    @('run-completed-dark-workarea', $null, ($file + $start + @('WAIT')), 'dark', @{}),
    @('full-selection-workarea', $null, $full, 'light', @{ full = $true }),
    @('full-run-completed-workarea', $null, ($fullFiles + $params + @('WAIT', 'WAIT', 'WAIT')), 'light', @{ full = $true }),
    @('full-monitor-pass1-workarea', $null, ($fullBig + $params + @('WAIT')), 'light', @{ full = $true; live = $true }),
    @('full-run-cancelled-workarea', $null, ($fullBig + $params + @('WAIT', $T, '{ENTER}', 'WAIT', 'WAIT', 'WAIT')), 'light', @{ full = $true }),
    @('full-run-completed-640x480', @(640, 480), ($fullFiles + $params + @('WAIT', 'WAIT', 'WAIT')), 'light', @{ full = $true }),
    # T-MIG-P7-09: the remaining Full states of the Linux campaign, same keys:
    # year "20x6" refused at the field; only S assigned, Rust refuses the plan;
    # T's DATA differs from S's, Rust's terminal is "Violazioni rilevate"; a
    # later capture of the large run.
    @('full-parameter-blocked-workarea', $null, ($fullFiles + @($T, 'TYPE:a', $T, 'WAIT', 'TYPE:20x6', '{ENTER}', 'WAIT', $T)), 'light', @{ full = $true }),
    @('full-prepare-refused-workarea', $null, ($full + @($T, '{ENTER}', 'DIALOG:fulls.txt', 'WAIT', $T, $T, $T) + $start), 'light', @{ full = $true }),
    @('full-run-invalid-workarea', $null, ($full + @($T, '{ENTER}', 'DIALOG:fulls.txt', 'WAIT', $T, '{ENTER}', 'DIALOG:badt.txt', 'WAIT') + $params + @('WAIT', 'WAIT', 'WAIT')), 'light', @{ full = $true }),
    @('full-monitor-later-workarea', $null, ($fullBig + $params + @('WAIT') * 6), 'light', @{ full = $true; live = $true })
)
if ($Flows) {
    $Flows = (Resolve-Path -LiteralPath $Flows).Path
    # -Scale2 -Flows (P508-03): the 200% set, the analysis form by keyboard in
    # the minimum work area (focus scrolls the form) and the close during a run.
    if ($Scale2) {
        # T-MIG-P7-08: Risultati at 200% too, grid and domain values (the views
        # of the overflow corrected in T-MIG-P7-06), keys as the P6 scenarios.
        $scenarios = $scaledScenarios + @(
            @('scale2-input-partial-workarea', $null, $file, 'light', @{}),
            @('scale2-run-completed-workarea', $null, ($file + $start + @('WAIT')), 'light', @{}),
            @('scale2-results-grid-workarea', $null, $grid, 'light', @{}),
            @('scale2-results-domain-values-workarea', $null, ($fields + @($T) * 9 + @('{DOWN}', '{DOWN}', 'WAIT', 'WAIT') + @($T) * 3 + @('{ENTER}', 'WAIT', 'WAIT', $T, '{ENTER}', 'WAIT', 'WAIT')), 'light', @{})
        )
    } else { $scenarios = $flowScenarios + $p6Scenarios + $p7Scenarios }
    if ($Only) {
        $prefixes = $Only -split ','
        $chosen = @($scenarios | Where-Object { $name = $_[0]; $prefixes | Where-Object { $name.StartsWith($_) } })
        if ($chosen.Count -eq 0) { throw "No scenario matches $Only" }
        $scenarios = @($scenarios | Where-Object { $item = $_; ($chosen -contains $item) -or ($item[2].Count -eq 0 -and
            ($chosen | Where-Object { "$($_[1])" -eq "$($item[1])" -and $_[3] -eq $item[3] })) })
    }
}
$configDirectory = Join-Path $env:APPDATA 'it.lintra.desktop'
# The account's own budget file is saved before the first change and put back
# at the end (P508-01); nothing is touched before the console preflight passes.
$budgetPath = Join-Path $configDirectory 'resource-budget.json'
$budgetTouched = $false
$savedBudget = $null
$createdConfigDirectory = $false
# One fresh TEMP per launch: WebView2 helpers of the previous instance can
# still hold files in theirs, so a shared folder cannot be emptied in between.
$runTempBase = Join-Path ([IO.Path]::GetTempPath()) 'lintra-p508-run-temp'
$runTempIndex = 0
$runTemp = $null

$identity = [Security.Principal.WindowsIdentity]::GetCurrent()
$principal = [Security.Principal.WindowsPrincipal]::new($identity)
$session = [Diagnostics.Process]::GetCurrentProcess().SessionId
$result = [ordered]@{
    only = $Only
    passed = $false; account = $identity.Name; os_version = [Environment]::OSVersion.Version.ToString()
    elevated = $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
    session = $session; console_session = [LintraShellWindow]::WTSGetActiveConsoleSessionId()
    exe_sha256 = (Get-FileHash -LiteralPath $Exe -Algorithm SHA256).Hash.ToLowerInvariant()
    scenarios = @()
}
$themeKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize'
$originalTheme = (Get-ItemProperty -Path $themeKey -Name AppsUseLightTheme -ErrorAction SilentlyContinue).AppsUseLightTheme

function Assert-Foreground([IntPtr] $window) {
    if ([LintraShellWindow]::GetForegroundWindow() -ne $window) {
        [LintraShellWindow]::SetForegroundWindow($window) | Out-Null
        Start-Sleep -Milliseconds 300
        if ([LintraShellWindow]::GetForegroundWindow() -ne $window) { throw 'Owned window lost the foreground' }
    }
}

function Get-ClientFrame([IntPtr] $window) {
    # Physical client pixels: SHA-256 of the raw frame and whether it is uniform.
    $client = [LintraShellWindow+Rect]::new(); [LintraShellWindow]::GetClientRect($window, [ref]$client) | Out-Null
    $origin = [LintraShellWindow+Point]::new(); [LintraShellWindow]::ClientToScreen($window, [ref]$origin) | Out-Null
    $bitmap = [Drawing.Bitmap]::new([Math]::Max(1, $client.Right), [Math]::Max(1, $client.Bottom))
    $graphics = [Drawing.Graphics]::FromImage($bitmap)
    try {
        $graphics.CopyFromScreen([Drawing.Point]::new($origin.X, $origin.Y), [Drawing.Point]::Empty, $bitmap.Size)
        $stream = [IO.MemoryStream]::new()
        $bitmap.Save($stream, [Drawing.Imaging.ImageFormat]::Bmp)
        $hash = [BitConverter]::ToString([Security.Cryptography.SHA256]::Create().ComputeHash($stream.ToArray()))
        $first = $bitmap.GetPixel(0, 0); $uniform = $true
        for ($y = 0; $y -lt $bitmap.Height -and $uniform; $y += [Math]::Max(1, [int]($bitmap.Height / 24))) {
            for ($x = 0; $x -lt $bitmap.Width; $x += [Math]::Max(1, [int]($bitmap.Width / 24))) {
                if ($bitmap.GetPixel($x, $y) -ne $first) { $uniform = $false; break }
            }
        }
        return @{ hash = $hash; uniform = $uniform }
    } finally { $graphics.Dispose(); $bitmap.Dispose() }
}

function Wait-StableRender([IntPtr] $window, [int] $seconds) {
    # Software-rendered WebView2 at high DPI can take seconds to paint and to
    # follow a resize: wait for two equal, non-uniform frames one second apart.
    $deadline = [DateTime]::UtcNow.AddSeconds($seconds)
    $previous = $null
    do {
        Start-Sleep -Seconds 1
        $frame = Get-ClientFrame $window
        if (-not $frame.uniform -and $null -ne $previous -and $frame.hash -eq $previous) { return }
        $previous = $frame.hash
    } until ([DateTime]::UtcNow -ge $deadline)
    throw 'Rendering did not become stable'
}

function Invoke-Dialog($app, [IntPtr] $main, [string] $file) {
    # The IFileOpenDialog of the owned process takes the foreground with the
    # focus in its file name box; the full path is typed and confirmed.
    $deadline = [DateTime]::UtcNow.AddSeconds(15)
    do {
        Start-Sleep -Milliseconds 300
        $foreground = [LintraShellWindow]::GetForegroundWindow()
        $owner = [uint32]0; [LintraShellWindow]::GetWindowThreadProcessId($foreground, [ref]$owner) | Out-Null
    } until (($foreground -ne $main -and $owner -eq $app.Id) -or [DateTime]::UtcNow -ge $deadline)
    if ($foreground -eq $main -or $owner -ne $app.Id) { throw 'Native file dialog not in the foreground' }
    Start-Sleep -Milliseconds 800
    [Windows.Forms.SendKeys]::SendWait((Join-Path $Flows $file))
    Start-Sleep -Milliseconds 300
    [Windows.Forms.SendKeys]::SendWait('{ENTER}')
    $deadline = [DateTime]::UtcNow.AddSeconds(15)
    do { Start-Sleep -Milliseconds 300 } until ([LintraShellWindow]::GetForegroundWindow() -eq $main -or [DateTime]::UtcNow -ge $deadline)
    if ([LintraShellWindow]::GetForegroundWindow() -ne $main) { throw 'Native file dialog did not accept the file' }
}

function Set-RunEnvironment($options) {
    # Inherited by the next Start-Process only: Full bundle, private TEMP.
    # full = the Full bundle (fixtures\bundle); bundle = another fixture
    # bundle folder (G-MIG-6: 'reference', P6-06).
    $folder = if ($options.full) { 'bundle' } elseif ($options.bundle) { $options.bundle } else { $null }
    if ($folder) {
        $env:LINTRA_SCHEMA_DIR = Join-Path $Flows "$folder\schemas"
        $env:LINTRA_REFERENCE_DATA_DIR = Join-Path $Flows "$folder\reference-data"
    } else {
        Remove-Item Env:LINTRA_SCHEMA_DIR, Env:LINTRA_REFERENCE_DATA_DIR -ErrorAction SilentlyContinue
    }
    if ($Flows) {
        $script:runTempIndex++
        $script:runTemp = Join-Path $runTempBase $script:runTempIndex
        New-Item -ItemType Directory -Path $script:runTemp -Force | Out-Null
        $env:TEMP = $runTemp; $env:TMP = $runTemp
    }
    if (-not $script:budgetTouched) {
        if (Test-Path -LiteralPath $budgetPath) { $script:savedBudget = [IO.File]::ReadAllBytes($budgetPath) }
        $script:createdConfigDirectory = -not (Test-Path -LiteralPath $configDirectory)
        $script:budgetTouched = $true
    }
    if (Test-Path -LiteralPath $budgetPath) { Remove-Item -LiteralPath $budgetPath }
    if ($options.budget) {
        New-Item -ItemType Directory -Path $configDirectory -Force | Out-Null
        [IO.File]::WriteAllText($budgetPath, $options.budget)
    }
}

function Invoke-Scenario($name, $size, $keys, $theme, $options = @{}) {
    $record = [ordered]@{ name = $name; keys = $keys; system_theme = $theme; options = $options; passed = $false }
    # A malformed scenario row (PowerShell array precedence) must not pass silently.
    if ($theme -isnot [string] -or $theme -notin @('light', 'dark') -or $options -isnot [hashtable]) { throw "Malformed scenario $name" }
    Set-ItemProperty -Path $themeKey -Name AppsUseLightTheme -Value ([int]($theme -eq 'light')) -Type DWord
    Set-RunEnvironment $options
    $app = Start-Process -FilePath $Exe -PassThru
    try {
        $deadline = [DateTime]::UtcNow.AddSeconds(30)
        # The app window is created hidden and shown after its work-area fit,
        # and the process owns other windows: look for the visible "Lintra"
        # window itself instead of Process.MainWindowHandle.
        do { Start-Sleep -Milliseconds 300; $window = [LintraShellWindow]::FindVisible([uint32]$app.Id, 'Lintra') } until ($app.HasExited -or $window -ne [IntPtr]::Zero -or [DateTime]::UtcNow -ge $deadline)
        if ($window -eq [IntPtr]::Zero) { throw "Lintra window not visible after 30 s (exited=$($app.HasExited)): $([LintraShellWindow]::Describe([uint32]$app.Id))" }
        if ($app.SessionId -ne $session) { throw 'Window outside this console session' }
        $area = [Windows.Forms.Screen]::PrimaryScreen.WorkingArea
        # Default placement after the adapter's startup fit, before any resize
        # by this harness: it must lie inside the work area (Tauri brief).
        Wait-StableRender $window 60
        $outer = [LintraShellWindow+Rect]::new(); $client = [LintraShellWindow+Rect]::new()
        [LintraShellWindow]::GetWindowRect($window, [ref]$outer) | Out-Null
        [LintraShellWindow]::GetClientRect($window, [ref]$client) | Out-Null
        # Placement chosen by Windows/Tauri before any resize by this harness.
        $record.default_window = @($outer.Left, $outer.Top, $outer.Right, $outer.Bottom)
        $record.default_window_inside_work_area = ($outer.Left -ge $area.Left -and $outer.Top -ge $area.Top -and $outer.Right -le $area.Right -and $outer.Bottom -le $area.Bottom)
        if (-not $record.default_window_inside_work_area) { throw 'Default window exceeds the work area' }
        $frameW = ($outer.Right - $outer.Left) - $client.Right
        $frameH = ($outer.Bottom - $outer.Top) - $client.Bottom
        $record.dpi = [LintraShellWindow]::GetDpiForWindow($window)
        $scale = $record.dpi / 96.0
        if ($Scale2 -and $record.dpi -ne 192) { throw "Expected 192 DPI, window has $($record.dpi)" }
        if ($null -eq $size) { $size = @([int][Math]::Floor(($area.Width - $frameW) / $scale), [int][Math]::Floor(($area.Height - $frameH) / $scale)) }
        $physical = @([int][Math]::Round($size[0] * $scale), [int][Math]::Round($size[1] * $scale))
        if ($physical[0] + $frameW -gt $area.Width -or $physical[1] + $frameH -gt $area.Height) { throw "Size $size does not fit the work area" }
        $record.work_area_physical = @($area.Width, $area.Height)
        # SWP_NOZORDER: resize/move only, keep activation to the process.
        [LintraShellWindow]::SetWindowPos($window, [IntPtr]::Zero, $area.Left, $area.Top, $physical[0] + $frameW, $physical[1] + $frameH, 0x0004) | Out-Null
        Wait-StableRender $window 60  # bootstrap IPC, local fonts, paint at the new size
        Assert-Foreground $window
        foreach ($key in $keys) {
            if ($key -eq 'WAIT') { Start-Sleep -Milliseconds 1500; continue }
            if ($key.StartsWith('DIALOG:')) { Invoke-Dialog $app $window $key.Substring(7); continue }
            Assert-Foreground $window
            [Windows.Forms.SendKeys]::SendWait($(if ($key.StartsWith('TYPE:')) { $key.Substring(5) } else { $key }))
            Start-Sleep -Milliseconds 400
        }
        if ($options.live) { Start-Sleep -Seconds 1 } else { Wait-StableRender $window 30 }
        Assert-Foreground $window
        [LintraShellWindow]::GetClientRect($window, [ref]$client) | Out-Null
        $origin = [LintraShellWindow+Point]::new()
        [LintraShellWindow]::ClientToScreen($window, [ref]$origin) | Out-Null
        $record.requested = $size
        $record.captured = @($client.Right, $client.Bottom)
        if ($record.captured[0] -ne $physical[0] -or $record.captured[1] -ne $physical[1]) { throw 'Client size differs from the request' }
        $bitmap = [Drawing.Bitmap]::new($client.Right, $client.Bottom)
        $graphics = [Drawing.Graphics]::FromImage($bitmap)
        try {
            $graphics.CopyFromScreen([Drawing.Point]::new($origin.X, $origin.Y), [Drawing.Point]::Empty, $bitmap.Size)
            $image = Join-Path $Output "$name.png"
            $bitmap.Save($image, [Drawing.Imaging.ImageFormat]::Png)
            $record.image_sha256 = (Get-FileHash -LiteralPath $image -Algorithm SHA256).Hash.ToLowerInvariant()
        } finally { $graphics.Dispose(); $bitmap.Dispose() }
        # WM_CLOSE to the Lintra window, as Process.CloseMainWindow would do.
        if (-not [LintraShellWindow]::PostMessage($window, 0x0010, [IntPtr]::Zero, [IntPtr]::Zero) -or -not $app.WaitForExit(15000)) { throw 'Normal close failed' }
        $record.exit_code = $app.ExitCode
        if ($app.ExitCode -ne 0) { throw 'Non-zero exit code' }
        $record.passed = $true
    } catch {
        $record.error = $_.Exception.Message
        # An unstable render is kept as two frames one second apart, for diagnosis.
        if ($record.error -eq 'Rendering did not become stable' -and $window -and -not $app.HasExited) {
            try { $record.unstable_frames = @((Save-LintraCapture $window "$name-unstable-1"), (Start-Sleep -Seconds 1), (Save-LintraCapture $window "$name-unstable-2")) } catch { $record.unstable_frames_error = $_.Exception.Message }
        }
    }
    finally { if (-not $app.HasExited) { Stop-Process -Id $app.Id -Force -ErrorAction SilentlyContinue } }
    return $record
}

function Invoke-CloseDuringRun {
    # Slint parity "Annulla/chiudi": a normal close while a 245 MB run is
    # active must cancel, join and exit 0, leaving no run spool in TEMP.
    $record = [ordered]@{ name = 'close-during-run'; passed = $false }
    Set-ItemProperty -Path $themeKey -Name AppsUseLightTheme -Value 1 -Type DWord
    Set-RunEnvironment @{}
    $app = Start-Process -FilePath $Exe -PassThru
    try {
        $deadline = [DateTime]::UtcNow.AddSeconds(30)
        do { Start-Sleep -Milliseconds 300; $window = [LintraShellWindow]::FindVisible([uint32]$app.Id, 'Lintra') } until ($app.HasExited -or $window -ne [IntPtr]::Zero -or [DateTime]::UtcNow -ge $deadline)
        if ($window -eq [IntPtr]::Zero) { throw "Lintra window not visible after 30 s: $([LintraShellWindow]::Describe([uint32]$app.Id))" }
        Wait-StableRender $window 60
        foreach ($key in $fileBig + @($T, $T, $T, $T, '{ENTER}', 'WAIT', 'WAIT')) {
            if ($key -eq 'WAIT') { Start-Sleep -Milliseconds 1500; continue }
            if ($key.StartsWith('DIALOG:')) { Invoke-Dialog $app $window $key.Substring(7); continue }
            Assert-Foreground $window
            [Windows.Forms.SendKeys]::SendWait($key); Start-Sleep -Milliseconds 400
        }
        Assert-Foreground $window
        $client = [LintraShellWindow+Rect]::new(); [LintraShellWindow]::GetClientRect($window, [ref]$client) | Out-Null
        $origin = [LintraShellWindow+Point]::new(); [LintraShellWindow]::ClientToScreen($window, [ref]$origin) | Out-Null
        $bitmap = [Drawing.Bitmap]::new($client.Right, $client.Bottom)
        $graphics = [Drawing.Graphics]::FromImage($bitmap)
        try {
            $graphics.CopyFromScreen([Drawing.Point]::new($origin.X, $origin.Y), [Drawing.Point]::Empty, $bitmap.Size)
            $image = Join-Path $Output 'close-during-run.png'
            $bitmap.Save($image, [Drawing.Imaging.ImageFormat]::Png)
            $record.image_sha256 = (Get-FileHash -LiteralPath $image -Algorithm SHA256).Hash.ToLowerInvariant()
        } finally { $graphics.Dispose(); $bitmap.Dispose() }
        # Checked last before closing (P508-02): the atomic writer keeps
        # errors.jsonl.part until publication renames it, so a spool already
        # holding a completed report (errors.jsonl) is not an active run.
        $record.spools_while_running = @(Get-ChildItem -LiteralPath $runTemp -Directory -Filter 'lintra-desktop-run-*' | Where-Object {
            (Test-Path -LiteralPath (Join-Path $_.FullName 'errors.jsonl.part') -PathType Leaf) -and -not (Test-Path -LiteralPath (Join-Path $_.FullName 'errors.jsonl'))
        } | ForEach-Object { $_.Name })
        if ($record.spools_while_running.Count -eq 0) { throw 'No spool with a pending report: the run was not active when closed' }
        $closed = [DateTime]::UtcNow
        if (-not [LintraShellWindow]::PostMessage($window, 0x0010, [IntPtr]::Zero, [IntPtr]::Zero) -or -not $app.WaitForExit(60000)) { throw 'Close during the run did not end the process' }
        $record.seconds_to_exit = [Math]::Round(([DateTime]::UtcNow - $closed).TotalSeconds, 2)
        $record.exit_code = $app.ExitCode
        $record.spools_after_exit = @(Get-ChildItem -LiteralPath $runTemp -Filter 'lintra-desktop-run-*' -Name)
        if ($app.ExitCode -ne 0 -or $record.spools_after_exit.Count -ne 0) { throw 'Exit code or spool cleanup failed' }
        $record.passed = $true
    } catch { $record.error = $_.Exception.Message }
    finally { if (-not $app.HasExited) { Stop-Process -Id $app.Id -Force -ErrorAction SilentlyContinue } }
    return $record
}

# T-MIG-P7-03 on WebView2 (-Privacy -Flows), the sessions of privacy_capture.py.
# The sentinel of sentinel.txt (F2 of its only record) stands for personal
# data: Rust reports it as the value read, the grid and the detail show it.
# After each session every file of the app's surfaces is searched for it in
# ASCII and UTF-16LE: the WebView2 profile (%LOCALAPPDATA%\it.lintra.desktop,
# EBWebView), the configuration (%APPDATA%\it.lintra.desktop), the private
# TEMP of the session and the per-user crash dumps and WER reports.
# - closed: normal close. Expected exit 0, the report spool holds the sentinel
#   while open, no spool and no sentinel anywhere after the exit.
# - killed: TerminateProcess with the report published, then a new launch on
#   the same TEMP. Expected: the spool of the killed run is left (D05),
#   owned by the account with no Everyone/Users/Authenticated Users/Guests
#   access, untouched by the next launch, which shows no report; the
#   sentinel is nowhere else.
# A crash dump is not provoked (no external way to crash the app without a
# debugger): the WER LocalDumps policy is recorded, as the dump limitation.
$privacyRun = $select + @($T, '{ENTER}', 'DIALOG:sentinel.txt', 'WAIT') + $start + $toResults
$privacyDetail = @($T) * 9 + @('{DOWN}', 'WAIT', 'WAIT', $T, $T, 'WAIT')
$sentinel = $null
$profileDirectory = Join-Path $env:LOCALAPPDATA 'it.lintra.desktop'
# Everyone, Users, Authenticated Users, Guests: SIDs, names are localized.
$broadSids = @('S-1-1-0', 'S-1-5-32-545', 'S-1-5-11', 'S-1-5-32-546')

function Get-SentinelHits([byte[]] $bytes, [int] $length) {
    $latin1 = [Text.Encoding]::GetEncoding(28591)
    $text = $latin1.GetString($bytes, 0, $length)
    $hits = [ordered]@{}
    $patterns = [ordered]@{ ascii = $sentinel; utf16le = $latin1.GetString([Text.Encoding]::Unicode.GetBytes($sentinel)) }
    foreach ($name in $patterns.Keys) {
        $count = ([regex]::Matches($text, [regex]::Escape($patterns[$name]))).Count
        if ($count) { $hits[$name] = $count }
    }
    return $hits
}

function Read-Shared([string] $path) {
    # Shared read: a WebView2 helper may still hold the file open.
    $stream = [IO.File]::Open($path, [IO.FileMode]::Open, [IO.FileAccess]::Read, [IO.FileShare]'ReadWrite, Delete')
    try {
        $bytes = [byte[]]::new($stream.Length); $read = 0
        while ($read -lt $bytes.Length) { $n = $stream.Read($bytes, $read, $bytes.Length - $read); if ($n -le 0) { break }; $read += $n }
        return @{ bytes = $bytes; length = $read }
    } finally { $stream.Dispose() }
}

function Find-Sentinel([string] $root, [switch] $SkipSpools) {
    # Files under root holding the sentinel, or that cannot be read (both fail
    # the session). -SkipSpools leaves out the run spools, checked apart.
    $found = @()
    if (-not (Test-Path -LiteralPath $root)) { return ,$found }
    foreach ($file in Get-ChildItem -LiteralPath $root -Recurse -File -Force -ErrorAction SilentlyContinue) {
        $relative = $file.FullName.Substring($root.Length).TrimStart('\')
        if ($SkipSpools -and $relative -like 'lintra-desktop-run-*') { continue }
        try {
            $data = Read-Shared $file.FullName
            $hits = Get-SentinelHits $data.bytes $data.length
            if ($hits.Count) { $found += [ordered]@{ path = $relative; bytes = $data.length; hits = $hits } }
        } catch { $found += [ordered]@{ path = $relative; unreadable = $_.Exception.Message } }
    }
    return ,$found
}

function Get-PrivacySurfaces([switch] $SkipSpools) {
    return [ordered]@{
        profile = Find-Sentinel $profileDirectory
        configuration = Find-Sentinel $configDirectory
        temp = Find-Sentinel $runTemp -SkipSpools:$SkipSpools
        crash_dumps = Find-Sentinel (Join-Path $env:LOCALAPPDATA 'CrashDumps')
        wer = Find-Sentinel (Join-Path $env:LOCALAPPDATA 'Microsoft\Windows\WER')
    }
}

function Test-Clean($surfaces) { return -not ($surfaces.Values | Where-Object { $_.Count -gt 0 }) }

function Get-RunSpools {
    # Run spools of the session TEMP: files with size, SHA-256 and hits; the
    # directory owner and its access rules (SID, rights, allow/deny, inherited).
    $me = [Security.Principal.WindowsIdentity]::GetCurrent().User.Value
    return ,@(Get-ChildItem -LiteralPath $runTemp -Directory -Filter 'lintra-desktop-run-*' -Force | ForEach-Object {
        $acl = Get-Acl -LiteralPath $_.FullName
        $rules = @($acl.Access | ForEach-Object { [ordered]@{
            sid = $_.IdentityReference.Translate([Security.Principal.SecurityIdentifier]).Value
            rights = "$($_.FileSystemRights)"; type = "$($_.AccessControlType)"; inherited = $_.IsInherited } })
        $owner = ([Security.Principal.NTAccount]$acl.Owner).Translate([Security.Principal.SecurityIdentifier]).Value
        [ordered]@{
            name = $_.Name; owner_is_account = ($owner -eq $me); rules = $rules
            broad_access = @($rules | Where-Object { $_.type -eq 'Allow' -and $broadSids -contains $_.sid }).Count -gt 0
            files = @(Get-ChildItem -LiteralPath $_.FullName -File -Force | ForEach-Object {
                $data = Read-Shared $_.FullName
                [ordered]@{ name = $_.Name; bytes = $data.length
                    sha256 = [BitConverter]::ToString([Security.Cryptography.SHA256]::Create().ComputeHash($data.bytes, 0, $data.length)).Replace('-', '').ToLowerInvariant()
                    hits = Get-SentinelHits $data.bytes $data.length } })
        } })
}

function Wait-WebViewExit {
    # The WebView2 processes of the instance (their command line names the
    # app's profile) outlive it briefly: the profile is read once they end.
    $deadline = [DateTime]::UtcNow.AddSeconds(30)
    do {
        $left = @(Get-CimInstance Win32_Process -Filter "Name = 'msedgewebview2.exe'" | Where-Object { $_.CommandLine -like '*it.lintra.desktop*' })
        if ($left.Count -eq 0) { return }
        Start-Sleep -Seconds 1
    } until ([DateTime]::UtcNow -ge $deadline)
    throw "WebView2 processes of the app still running: $($left.ProcessId -join ', ')"
}

function Start-Lintra {
    # Launch with the current environment; the visible owned window, painted.
    $app = Start-Process -FilePath $Exe -PassThru
    $deadline = [DateTime]::UtcNow.AddSeconds(30)
    do { Start-Sleep -Milliseconds 300; $window = [LintraShellWindow]::FindVisible([uint32]$app.Id, 'Lintra') } until ($app.HasExited -or $window -ne [IntPtr]::Zero -or [DateTime]::UtcNow -ge $deadline)
    if ($window -eq [IntPtr]::Zero) { Stop-Process -Id $app.Id -Force -ErrorAction SilentlyContinue; throw "Lintra window not visible after 30 s: $([LintraShellWindow]::Describe([uint32]$app.Id))" }
    if ($app.SessionId -ne $session) { Stop-Process -Id $app.Id -Force; throw 'Window outside this console session' }
    Wait-StableRender $window 60
    return @{ app = $app; window = $window }
}

function Send-LintraKeys($app, [IntPtr] $window, $keys) {
    foreach ($key in $keys) {
        if ($key -eq 'WAIT') { Start-Sleep -Milliseconds 1500; continue }
        if ($key.StartsWith('DIALOG:')) { Invoke-Dialog $app $window $key.Substring(7); continue }
        Assert-Foreground $window
        [Windows.Forms.SendKeys]::SendWait($key); Start-Sleep -Milliseconds 400
    }
    Wait-StableRender $window 30
}

function Save-LintraCapture([IntPtr] $window, [string] $name) {
    Assert-Foreground $window
    $client = [LintraShellWindow+Rect]::new(); [LintraShellWindow]::GetClientRect($window, [ref]$client) | Out-Null
    $origin = [LintraShellWindow+Point]::new(); [LintraShellWindow]::ClientToScreen($window, [ref]$origin) | Out-Null
    $bitmap = [Drawing.Bitmap]::new($client.Right, $client.Bottom)
    $graphics = [Drawing.Graphics]::FromImage($bitmap)
    try {
        $graphics.CopyFromScreen([Drawing.Point]::new($origin.X, $origin.Y), [Drawing.Point]::Empty, $bitmap.Size)
        $image = Join-Path $Output "$name.png"
        $bitmap.Save($image, [Drawing.Imaging.ImageFormat]::Png)
        return (Get-FileHash -LiteralPath $image -Algorithm SHA256).Hash.ToLowerInvariant()
    } finally { $graphics.Dispose(); $bitmap.Dispose() }
}

function Close-Lintra($app, [IntPtr] $window) {
    if (-not [LintraShellWindow]::PostMessage($window, 0x0010, [IntPtr]::Zero, [IntPtr]::Zero) -or -not $app.WaitForExit(15000)) { throw 'Normal close failed' }
    if ($app.ExitCode -ne 0) { throw "Exit code $($app.ExitCode) after a normal close" }
}

function Invoke-PrivacyClosed {
    $record = [ordered]@{ name = 'closed'; passed = $false }
    Set-ItemProperty -Path $themeKey -Name AppsUseLightTheme -Value 1 -Type DWord
    Set-RunEnvironment @{ bundle = 'sentinel' }
    $lintra = $null
    try {
        $lintra = Start-Lintra
        Send-LintraKeys $lintra.app $lintra.window $privacyRun
        $record.results_sha256 = Save-LintraCapture $lintra.window 'privacy-closed-results'
        Send-LintraKeys $lintra.app $lintra.window $privacyDetail
        $record.detail_sha256 = Save-LintraCapture $lintra.window 'privacy-closed-detail'
        $record.spools_while_open = Get-RunSpools
        if (-not ($record.spools_while_open.files | Where-Object { $_.name -eq 'errors.jsonl' -and $_.hits.Count })) { throw 'The published report does not hold the sentinel' }
        Close-Lintra $lintra.app $lintra.window
        $record.exit_code = $lintra.app.ExitCode
        Wait-WebViewExit
        $record.spools_after_exit = Get-RunSpools
        $record.surfaces = Get-PrivacySurfaces
        # The file dialog records the chosen file (a shortcut, the name, not
        # the content) in the account's recent items: recorded as a limitation.
        $record.recent_items_shortcut = Test-Path -LiteralPath (Join-Path $env:APPDATA 'Microsoft\Windows\Recent\sentinel.txt.lnk')
        if ($record.spools_after_exit.Count) { throw 'Run spool left after a normal close' }
        if (-not (Test-Clean $record.surfaces)) { throw 'Sentinel or unreadable file outside the run spool' }
        $record.passed = $true
    } catch { $record.error = $_.Exception.Message }
    finally { if ($lintra -and -not $lintra.app.HasExited) { Stop-Process -Id $lintra.app.Id -Force -ErrorAction SilentlyContinue } }
    return $record
}

function Invoke-PrivacyKilled {
    $record = [ordered]@{ name = 'killed'; passed = $false }
    Set-ItemProperty -Path $themeKey -Name AppsUseLightTheme -Value 1 -Type DWord
    Set-RunEnvironment @{ bundle = 'sentinel' }
    $lintra = $null; $again = $null
    try {
        $lintra = Start-Lintra
        Send-LintraKeys $lintra.app $lintra.window $privacyRun
        $record.before_kill_sha256 = Save-LintraCapture $lintra.window 'privacy-killed-results'
        Stop-Process -Id $lintra.app.Id -Force
        if (-not $lintra.app.WaitForExit(30000)) { throw 'Killed process did not end' }
        $record.kill_exit = $lintra.app.ExitCode
        Wait-WebViewExit
        $left = Get-RunSpools
        $record.spools_after_kill = $left
        $record.surfaces_after_kill = Get-PrivacySurfaces -SkipSpools
        if ($left.Count -ne 1) { throw "Expected the one spool of the killed run, found $($left.Count)" }
        if (-not $left[0].owner_is_account -or $left[0].broad_access) { throw 'Spool of the killed run not private to the account' }
        if (-not ($left[0].files | Where-Object { $_.name -eq 'errors.jsonl' -and $_.hits.Count })) { throw 'The spool of the killed run does not hold the report' }
        # Same TEMP and bundle: the new instance starts with no report and
        # leaves the spool as it was, for the operator (D05).
        $again = Start-Lintra
        $record.restart_sha256 = Save-LintraCapture $again.window 'privacy-restart-analisi'
        Send-LintraKeys $again.app $again.window @($T, $T, $T, '{ENTER}', 'WAIT')
        $record.restart_results_sha256 = Save-LintraCapture $again.window 'privacy-restart-risultati'
        Close-Lintra $again.app $again.window
        $record.restart_exit = $again.app.ExitCode
        Wait-WebViewExit
        $record.spools_after_restart = Get-RunSpools
        $record.surfaces_after_restart = Get-PrivacySurfaces -SkipSpools
        if (($record.spools_after_restart | ConvertTo-Json -Depth 10) -ne ($left | ConvertTo-Json -Depth 10)) { throw 'The next launch changed the spool of the killed run' }
        if (-not (Test-Clean $record.surfaces_after_kill) -or -not (Test-Clean $record.surfaces_after_restart)) { throw 'Sentinel or unreadable file outside the run spool' }
        $record.passed = $true
    } catch { $record.error = $_.Exception.Message }
    finally {
        foreach ($instance in @($lintra, $again)) { if ($instance -and -not $instance.app.HasExited) { Stop-Process -Id $instance.app.Id -Force -ErrorAction SilentlyContinue } }
    }
    return $record
}

function Get-WerState {
    # WER LocalDumps policy (machine and user) and any report naming the app.
    $state = [ordered]@{ dump_provoked = $false; reason = 'No external way to crash the app without a debugger' }
    foreach ($hive in @('HKLM', 'HKCU')) {
        $key = "${hive}:\SOFTWARE\Microsoft\Windows\Windows Error Reporting\LocalDumps"
        $state["local_dumps_$hive"] = if (Test-Path $key) { (Get-ItemProperty $key | Select-Object DumpFolder, DumpCount, DumpType | ConvertTo-Json -Compress) } else { $null }
    }
    $state.reports_naming_app = @(foreach ($folder in @((Join-Path $env:LOCALAPPDATA 'CrashDumps'), (Join-Path $env:LOCALAPPDATA 'Microsoft\Windows\WER'))) {
        if (Test-Path -LiteralPath $folder) { Get-ChildItem -LiteralPath $folder -Recurse -Force -ErrorAction SilentlyContinue | Where-Object { $_.Name -like '*lintra*' } | ForEach-Object { $_.FullName } } })
    return $state
}

# T-MIG-P7-02 on WebView2: every hostile string of the injection bundle points
# at this loopback port (native_capture.COLLECTOR_PORT), so a markup
# injection, a CSP bypass or a remote load shows up as a connection. The
# backlog keeps a completed connection until accepted, so draining it after
# each scenario counts what that scenario caused.
$collectorPort = 49183
$collector = $null
function Get-CollectorConnections {
    $count = 0
    while ($collector.Pending()) { $collector.AcceptTcpClient().Close(); $count++ }
    return $count
}

try {
    if ($result.elevated -or $session -eq 0 -or $session -ne $result.console_session) {
        throw 'A real non-elevated console desktop is required'
    }
    if ($Privacy) {
        if (-not $Flows) { throw '-Privacy requires -Flows' }
        $script:sentinel = [IO.File]::ReadAllText((Join-Path $Flows 'sentinel.txt')).Trim().Substring(3)
        if ($sentinel -notmatch '^[A-Z0-9]{20}$') { throw 'sentinel.txt does not hold the 20-character sentinel' }
        $result.sentinel = $sentinel
        $result.privacy = @((Invoke-PrivacyClosed), (Invoke-PrivacyKilled))
        $result.wer = Get-WerState
        $result.passed = -not ($result.privacy | Where-Object { -not $_.passed })
    } else {
        if ($scenarios | Where-Object { $_[0].StartsWith('injection-') }) {
            $script:collector = [Net.Sockets.TcpListener]::new([Net.IPAddress]::Loopback, $collectorPort)
            $collector.Start()
            $result.collector_port = $collectorPort
        }
        foreach ($item in $scenarios) {
            $record = Invoke-Scenario $item[0] $item[1] $item[2] $item[3] $(if ($item.Count -gt 4) { $item[4] } else { @{} })
            if ($item[0].StartsWith('injection-')) {
                $record.collector_connections = Get-CollectorConnections
                if ($record.collector_connections -ne 0) { $record.passed = $false; $record.error = "Loopback collector reached $($record.collector_connections) times" }
            }
            $result.scenarios += $record
        }
        if ($Flows -and -not $Only) { $result.close_during_run = Invoke-CloseDuringRun }
        # G-MIG-6: the reports the export scenarios saved (r.jsonl, rf.xlsx and
        # their summaries), copied next to the captures with size and SHA-256.
        if ($Flows) {
            $result.exported = @(Get-ChildItem -LiteralPath $Flows -File | Where-Object { $_.Name -match '^(r|rf)\.' } | ForEach-Object {
                Copy-Item -LiteralPath $_.FullName -Destination $Output
                [ordered]@{ name = $_.Name; bytes = $_.Length; sha256 = (Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant() } })
        }
        # A key sequence must change the pixels of the untouched capture with the
        # same size and system theme.
        foreach ($record in $result.scenarios | Where-Object { $_.passed -and $_.keys.Count -gt 0 }) {
            $base = $result.scenarios | Where-Object { $_.passed -and $_.keys.Count -eq 0 -and $_.system_theme -eq $record.system_theme -and "$($_.captured)" -eq "$($record.captured)" } | Select-Object -First 1
            if ($null -eq $base -or $base.image_sha256 -eq $record.image_sha256) { $record.passed = $false; $record.error = 'No pixel change against the baseline' }
        }
        $result.passed = -not ($result.scenarios | Where-Object { -not $_.passed }) -and (-not $Flows -or $Only -or $result.close_during_run.passed)
    }
} catch { $result.error = $_.Exception.Message }
finally {
    if ($collector) { $collector.Stop() }
    Remove-Item Env:LINTRA_SCHEMA_DIR, Env:LINTRA_REFERENCE_DATA_DIR -ErrorAction SilentlyContinue
    if ($budgetTouched) {
        if ($null -ne $savedBudget) { [IO.File]::WriteAllBytes($budgetPath, $savedBudget) }
        else {
            Remove-Item -LiteralPath $budgetPath -ErrorAction SilentlyContinue
            if ($createdConfigDirectory -and -not (Get-ChildItem -LiteralPath $configDirectory -Force -ErrorAction SilentlyContinue)) { Remove-Item -LiteralPath $configDirectory -ErrorAction SilentlyContinue }
        }
    }
    Remove-Item -LiteralPath $runTempBase -Recurse -Force -ErrorAction SilentlyContinue
    if ($null -eq $originalTheme) { Remove-ItemProperty -Path $themeKey -Name AppsUseLightTheme -ErrorAction SilentlyContinue }
    else { Set-ItemProperty -Path $themeKey -Name AppsUseLightTheme -Value $originalTheme -Type DWord }
    $result | ConvertTo-Json -Depth 10 | Set-Content -LiteralPath (Join-Path $Output 'receipt.json') -Encoding utf8
}
if (-not $result.passed) { exit 1 }

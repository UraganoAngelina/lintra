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
# sessions of T-MIG-P7-03 instead of the scenarios. Review round 1: -SelfTest
# runs the negatives of the privacy helpers, -Perf -Flows the native
# measurements of perf_native.py on WebView2.
param([Parameter(Mandatory)] [string] $Exe, [Parameter(Mandatory)] [string] $Output, [switch] $Scale2, [string] $Flows, [string] $Only, [switch] $Privacy, [switch] $Perf, [switch] $SelfTest)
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
# system theme (light/dark). Tab order: skip link, Analisi, Risultati, Storico,
# Informazioni, theme radio group. 640x480 exercises the narrow bar; the work
# area (wider than the 960 px breakpoint) exercises the side column. Larger
# fixed sizes are refused explicitly when the monitor cannot hold them.
# Tab stops from the start of the page and shift-Tab stops back from «Avvia
# analisi» in LocalOnly (T-UR-134), as in native_capture.py; checked against
# the real components by tests/native-probes.test.mjs.
$stops = @{ collegamento = 1; risultati = 3; storico = 4; informazioni = 5; tema = 6; flusso = 9 }
$back = @{ risultati = 14; informazioni = 12 }
$fullExtra = 2
# {DOWN} from «Scegli» to SYNTHETIC, the flow of every fixture: a release embeds
# CAD and SIOC and lists them before it (T-UR-163), as FLOW_STEPS on Linux.
$flowSteps = 3
$scenarios = @(
    @('analisi-640x480', @(640, 480), @(), 'light'),
    @('analisi-workarea', $null, @(), 'light'),
    @('analisi-system-dark-640x480', @(640, 480), @(), 'dark'),
    @('analisi-system-dark-workarea', $null, @(), 'dark'),
    @('keyboard-skip-link-workarea', $null, @('{TAB}'), 'light'),
    @('keyboard-risultati-workarea', $null, (@('{TAB}') * $stops.risultati + @('{ENTER}')), 'light'),
    @('keyboard-risultati-640x480', @(640, 480), (@('{TAB}') * $stops.risultati + @('{ENTER}')), 'light'),
    @('keyboard-informazioni-640x480', @(640, 480), (@('{TAB}') * $stops.informazioni + @('{ENTER}')), 'light'),
    @('keyboard-theme-light-on-dark-workarea', $null, (@('{TAB}') * $stops.tema + @('{DOWN}')), 'dark'),
    @('keyboard-theme-dark-workarea', $null, (@('{TAB}') * $stops.tema + @('{DOWN}', '{DOWN}')), 'light'),
    @('keyboard-theme-dark-640x480', @(640, 480), (@('{TAB}') * $stops.tema + @('{DOWN}', '{DOWN}')), 'light')
)
# 200% set on a 1920x1080 desktop: the work area is 960x492 logical, so a
# 640x480 CSS viewport plus the title bar cannot fit; every scenario uses the
# whole work area (below the 960 px breakpoint). Tab reaches every control.
$scaledScenarios = @(
    @('scale2-analisi-workarea', $null, @(), 'light'),
    @('scale2-analisi-system-dark-workarea', $null, @(), 'dark'),
    @('scale2-keyboard-skip-link-workarea', $null, @('{TAB}'), 'light'),
    @('scale2-keyboard-risultati-workarea', $null, (@('{TAB}') * $stops.risultati + @('{ENTER}')), 'light'),
    @('scale2-keyboard-informazioni-workarea', $null, (@('{TAB}') * $stops.informazioni + @('{ENTER}')), 'light'),
    @('scale2-keyboard-theme-dark-workarea', $null, (@('{TAB}') * $stops.tema + @('{DOWN}', '{DOWN}')), 'light'),
    @('scale2-keyboard-theme-light-on-dark-workarea', $null, (@('{TAB}') * $stops.tema + @('{DOWN}')), 'dark')
)
if ($Scale2) { $scenarios = $scaledScenarios }

# T-MIG-P5-08: P5-02..P5-10 flows on WebView2 with the real IFileOpenDialog.
# Fifth item: options. full = external synthetic Full bundle (S, T, unit,
# year) through LINTRA_SCHEMA_DIR; live = capture while a run is active (the
# indeterminate bar never gives two equal frames); budget = resource-budget.json
# written in %LOCALAPPDATA%\Lintra\config (T-MIG-P8-04) before launch.
# Steps: WAIT (a Rust round trip), DIALOG:<file> (typed in the owned dialog's
# file name box), TYPE:<text>, otherwise SendKeys. Tab order as on Linux:
# skip link, Analisi, Risultati, Storico, Informazioni, theme, import, refresh,
# flow, version, mode,
# trace (LocalOnly) or the per-trace buttons and parameters (Full).
$T = '{TAB}'
$select = @($T) * $stops.flusso + @('{DOWN}') * $flowSteps + @('WAIT', $T, '{DOWN}', 'WAIT', $T, $T, '{DOWN}', 'WAIT')
$file = $select + @($T, '{ENTER}', 'DIALOG:partial.txt', 'WAIT')
$fileBig = $select + @($T, '{ENTER}', 'DIALOG:big.txt', 'WAIT')
$start = @($T, $T, $T, $T, '{ENTER}', 'WAIT', 'WAIT')
$full = @($T) * $stops.flusso + @('{DOWN}') * $flowSteps + @('WAIT', $T, '{DOWN}', 'WAIT', $T, '{DOWN}', 'WAIT')
$fullFiles = $full + @($T, '{ENTER}', 'DIALOG:fulls.txt', 'WAIT', $T, '{ENTER}', 'DIALOG:fullt.txt', 'WAIT')
$fullBig = $full + @($T, '{ENTER}', 'DIALOG:big.txt', 'WAIT', $T, '{ENTER}', 'DIALOG:onet.txt', 'WAIT')
$params = @($T, 'TYPE:a', $T, 'WAIT', 'TYPE:2026', $T, 'WAIT', $T, $T, $T, '{ENTER}')
$budget = '{"version":1,"measurement_source":"misura sintetica","input_bytes":65536,"reference_bytes":null}'
# G-MIG-6: P6 flows (results, filters, detail, domains, reference, export,
# Full) as on Linux. After a run, shift-Tab ($back) from «Avvia analisi» reaches
# Risultati ($fullExtra more in Full: two file buttons and two parameters). From the
# section title: Tab x6 «Riga», x9 the grid (Down selects a row), x10 the
# export formats. In the detail Tab x3 is «Mostra il dominio» (LocalOnly)
# or «Mostra il contesto» (Full cross-trace row).
$toResults = @('WAIT', 'WAIT') + @('+{TAB}') * $back.risultati + @('{ENTER}', 'WAIT', 'WAIT', 'WAIT')
$grid = $select + @($T, '{ENTER}', 'DIALOG:invalid.txt', 'WAIT') + $start + $toResults
$fields = $select + @($T, '{ENTER}', 'DIALOG:fields.txt', 'WAIT') + $start + $toResults
$fullResults = $full + @($T, '{ENTER}', 'DIALOG:fullsr.txt', 'WAIT', $T, '{ENTER}', 'DIALOG:badt.txt', 'WAIT') + $params `
    + @('WAIT', 'WAIT', 'WAIT') + @('+{TAB}') * ($back.risultati + $fullExtra) + @('{ENTER}', 'WAIT', 'WAIT', 'WAIT')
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
    @('informazioni-report-workarea', $null, ($file + $start + @('WAIT') + @('+{TAB}') * $back.informazioni + @('{ENTER}', 'WAIT')), 'light', @{}),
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
$configDirectory = Join-Path $env:LOCALAPPDATA 'Lintra\config'
# The account's own budget file is saved before the first change and put back
# at the end (P508-01); nothing is touched before the console preflight passes.
$budgetPath = Join-Path $configDirectory 'resource-budget.json'
$budgetTouched = $false
$savedBudget = $null
$createdConfigDirectory = $false
# One fresh TEMP per launch: WebView2 helpers of the previous instance can
# still hold files in theirs, so a shared folder cannot be emptied in between.
# The folder is of this invocation (T-UR-164) and exists only once a launch
# needs it, so a run refused earlier has nothing to remove.
$runTempBase = Join-Path ([IO.Path]::GetTempPath()) "lintra-capture-$([Guid]::NewGuid().ToString('N'))"
$runTempIndex = 0
$runTemp = $null
# Run spools: `spool` of the per-account data root, never TEMP (U-OPS-03,
# account.rs; T-UR-162). The account may already hold others, left by a killed
# run (D05): only those that appear after Set-RunEnvironment are observed and,
# at the end, removed.
$accountSpool = Join-Path $env:LOCALAPPDATA 'Lintra\spool'
$spoolsBefore = $null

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
$themeTouched = $false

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

function Get-RunDirectories {
    # The run spools of the current launch. One in TEMP is a fallback the
    # product excludes.
    if ($runTemp -and (Get-ChildItem -LiteralPath $runTemp -Directory -Filter 'lintra-desktop-run-*' -Force)) { throw 'Run spool in TEMP, outside the account folder' }
    if (Test-Path -LiteralPath $accountSpool) {
        Get-ChildItem -LiteralPath $accountSpool -Directory -Filter 'lintra-desktop-run-*' -Force | Where-Object { $spoolsBefore -notcontains $_.Name }
    }
}

function Remove-RunSpools {
    # What a launch of this invocation left (a killed run keeps its spool).
    if ($null -eq $spoolsBefore) { return }
    foreach ($spool in Get-RunDirectories) { Remove-Item -LiteralPath $spool.FullName -Recurse -Force -ErrorAction SilentlyContinue }
}

function Set-SystemTheme([int] $light) {
    # The account's theme is put back at the end only if a launch changed it.
    $script:themeTouched = $true
    Set-ItemProperty -Path $themeKey -Name AppsUseLightTheme -Value $light -Type DWord
}

function Assert-Synthetic {
    # The published report must name SYNTHETIC/v1 as the schema of the run
    # (T-UR-163), as require_synthetic in native_capture.py: a measure of
    # another flow is not a measure of this workload.
    $reports = @(Get-RunDirectories | ForEach-Object { Join-Path $_.FullName 'errors.jsonl' } | Where-Object { Test-Path -LiteralPath $_ -PathType Leaf })
    if ($reports.Count -ne 1) { throw "Expected one published report, found $($reports.Count)" }
    $stream = [IO.File]::Open($reports[0], [IO.FileMode]::Open, [IO.FileAccess]::Read, [IO.FileShare]'ReadWrite, Delete')
    try { $line = [IO.StreamReader]::new($stream).ReadLine() } finally { $stream.Dispose() }
    $row = if ($line) { $line | ConvertFrom-Json } else { $null }
    if ($row.flow -cne 'SYNTHETIC' -or $row.schema_version -cne 'v1') { throw "The run used $($row.flow)/$($row.schema_version), not SYNTHETIC/v1" }
    return [ordered]@{ flow = 'SYNTHETIC'; version = 'v1'; bundle = 'external'
        sha256 = (Get-FileHash -LiteralPath (Join-Path $Flows 'synthetic\schemas\SYNTHETIC\v1\flow.json') -Algorithm SHA256).Hash.ToLowerInvariant() }
}

function Set-RunEnvironment($options) {
    # Inherited by the next Start-Process only: external bundle, private TEMP.
    # full = the Full bundle (fixtures\bundle); bundle = another fixture
    # bundle folder (G-MIG-6: 'reference', P6-06); otherwise SYNTHETIC, which
    # no release embeds (T-UR-163).
    # The account's spool folder is the app's own (U-OPS-03): with no other
    # Lintra running, what appears there from now on is of this launch.
    $deadline = [DateTime]::UtcNow.AddSeconds(15)
    while (Get-Process -Name ([IO.Path]::GetFileNameWithoutExtension($Exe)) -ErrorAction SilentlyContinue) {
        if ([DateTime]::UtcNow -ge $deadline) { throw 'Another Lintra is running in this account: nothing was touched for this launch' }
        Start-Sleep -Milliseconds 300
    }
    Remove-RunSpools
    $script:spoolsBefore = @(Get-ChildItem -LiteralPath $accountSpool -Directory -Filter 'lintra-desktop-run-*' -Name -Force -ErrorAction SilentlyContinue)
    $folder = if ($options.full) { 'bundle' } elseif ($options.bundle) { $options.bundle } elseif ($Flows) { 'synthetic' } else { $null }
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

# What a probe must leave on screen (T-UR-134), as EXPECTED in
# native_capture.py: name of the focused control, its kind and a text only the
# action can produce. Read through UI Automation; an unreadable tree proves
# nothing and the scenario fails.
$expected = @(
    @('skip-link', 'Hyperlink', 'Vai al contenuto', $null),
    @('keyboard-risultati', 'Heading', 'Risultati', $null),
    @('informazioni', 'Heading', 'Informazioni', $null),
    @('theme-light', 'RadioButton', 'Chiaro', $null),
    @('theme-dark', 'RadioButton', 'Scuro', $null),
    @('full-selection', 'RadioButton', 'Flusso completo (Full)', 'Scegli i file dei tracciati del flusso.'),
    @('selection-workarea', 'ComboBox', 'Tracciato', 'Scegli il file del tracciato.')
)
function Assert-Evidence($name, $window) {
    $want = $expected | Where-Object { $name.Contains($_[0]) } | Select-Object -First 1
    if ($null -eq $want) { return $null }
    Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
    $automation = [Windows.Automation.AutomationElement]
    # The first request switches the web accessibility tree on.
    $deadline = [DateTime]::UtcNow.AddSeconds(10)
    do {
        $focused = $automation::FocusedElement
        $kind = if ($focused) { $focused.Current.ControlType.ProgrammaticName -replace '^ControlType\.', '' } else { 'none' }
        $found = $focused -and $focused.Current.Name.StartsWith($want[2])
        # A section title is text; the button of the bar has the same name.
        $right = if ($want[1] -eq 'Heading') { $kind -notin @('Button', 'none') } else { $kind -eq $want[1] }
        $chosen = $true
        if ($want[1] -eq 'RadioButton' -and $found -and $right) {
            $pattern = $null
            $chosen = $focused.TryGetCurrentPattern([Windows.Automation.SelectionItemPattern]::Pattern, [ref]$pattern) -and $pattern.Current.IsSelected
        }
        $shown = $true
        if ($want[3]) {
            $condition = [Windows.Automation.PropertyCondition]::new($automation::NameProperty, $want[3])
            $shown = $null -ne $automation::FromHandle($window).FindFirst([Windows.Automation.TreeScope]::Descendants, $condition)
        }
        if ($found -and $right -and $chosen -and $shown) { return "$kind $($focused.Current.Name)" }
        Start-Sleep -Milliseconds 300
    } while ([DateTime]::UtcNow -lt $deadline)
    throw "Probe did not reach $($want[1]) '$($want[2])': focus on $kind '$(if ($focused) { $focused.Current.Name })', chosen=$chosen, text=$shown"
}

function Invoke-Scenario($name, $size, $keys, $theme, $options = @{}) {
    $record = [ordered]@{ name = $name; keys = $keys; system_theme = $theme; options = $options; passed = $false }
    # A malformed scenario row (PowerShell array precedence) must not pass silently.
    if ($theme -isnot [string] -or $theme -notin @('light', 'dark') -or $options -isnot [hashtable]) { throw "Malformed scenario $name" }
    Set-RunEnvironment $options
    Set-SystemTheme ([int]($theme -eq 'light'))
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
        $record.evidence = Assert-Evidence $name $window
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
    # active must cancel, join and exit 0, leaving no run spool in the account.
    $record = [ordered]@{ name = 'close-during-run'; passed = $false }
    Set-RunEnvironment @{}
    Set-SystemTheme 1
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
        $record.spools_while_running = @(Get-RunDirectories | Where-Object {
            (Test-Path -LiteralPath (Join-Path $_.FullName 'errors.jsonl.part') -PathType Leaf) -and -not (Test-Path -LiteralPath (Join-Path $_.FullName 'errors.jsonl'))
        } | ForEach-Object { $_.Name })
        if ($record.spools_while_running.Count -eq 0) { throw 'No spool with a pending report: the run was not active when closed' }
        $closed = [DateTime]::UtcNow
        if (-not [LintraShellWindow]::PostMessage($window, 0x0010, [IntPtr]::Zero, [IntPtr]::Zero) -or -not $app.WaitForExit(60000)) { throw 'Close during the run did not end the process' }
        $record.seconds_to_exit = [Math]::Round(([DateTime]::UtcNow - $closed).TotalSeconds, 2)
        $record.exit_code = $app.ExitCode
        $record.spools_after_exit = @(Get-RunDirectories | ForEach-Object { $_.Name })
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
# ASCII and UTF-16LE: the WebView2 profile (%LOCALAPPDATA%\Lintra\webview,
# EBWebView), the configuration (%LOCALAPPDATA%\Lintra\config), the run
# spools (%LOCALAPPDATA%\Lintra\spool), the private TEMP of the session and the
# per-user crash dumps and WER reports.
# - closed: normal close. Expected exit 0, the report spool holds the sentinel
#   while open, no spool and no sentinel anywhere after the exit.
# - killed: TerminateProcess with the report published, then a new launch on
#   the same account. Expected: the spool of the killed run is left (D05),
#   owned by the account with no Everyone/Users/Authenticated Users/Guests
#   access, untouched by the next launch, which shows no report; the
#   sentinel is nowhere else.
# A crash dump is not provoked (no external way to crash the app without a
# debugger): the WER LocalDumps policy is recorded, as the dump limitation.
$privacyRun = $select + @($T, '{ENTER}', 'DIALOG:sentinel.txt', 'WAIT') + $start + $toResults
$privacyDetail = @($T) * 9 + @('{DOWN}', 'WAIT', 'WAIT', $T, $T, 'WAIT')
$sentinel = $null
$profileDirectory = Join-Path $env:LOCALAPPDATA 'Lintra\webview'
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
    # The scan of one surface: files holding the sentinel or unreadable
    # (found), folders that could not be listed (unlisted), files and bytes
    # read. complete is false when anything was skipped (review R3: a folder
    # the enumeration cannot open must not leave the surface clean); an
    # absent root is reported as such, not as a scan. -SkipSpools leaves out
    # the run spools, checked apart.
    $scan = [ordered]@{ root_present = (Test-Path -LiteralPath $root); files = 0; bytes = 0; found = @(); unlisted = @(); complete = $true }
    if (-not $scan.root_present) { return $scan }
    $listing = $null
    $files = @(Get-ChildItem -LiteralPath $root -Recurse -File -Force -ErrorAction SilentlyContinue -ErrorVariable listing)
    foreach ($problem in @($listing)) {
        if ($null -ne $problem) { $scan.unlisted += [ordered]@{ path = "$($problem.TargetObject)"; error = $problem.Exception.Message } }
    }
    foreach ($file in $files) {
        $relative = $file.FullName.Substring($root.Length).TrimStart('\')
        if ($SkipSpools -and $relative -like 'lintra-desktop-run-*') { continue }
        try {
            $data = Read-Shared $file.FullName
            $scan.files++; $scan.bytes += $data.length
            $hits = Get-SentinelHits $data.bytes $data.length
            if ($hits.Count) { $scan.found += [ordered]@{ path = $relative; bytes = $data.length; hits = $hits } }
        } catch { $scan.found += [ordered]@{ path = $relative; unreadable = $_.Exception.Message } }
    }
    $scan.complete = $scan.unlisted.Count -eq 0
    return $scan
}

function Get-PrivacySurfaces {
    return [ordered]@{
        profile = Find-Sentinel $profileDirectory
        configuration = Find-Sentinel $configDirectory
        temp = Find-Sentinel $runTemp
        spool = Find-Sentinel $accountSpool -SkipSpools  # Get-RunSpools reads the launch's
        crash_dumps = Find-Sentinel (Join-Path $env:LOCALAPPDATA 'CrashDumps')
        wer = Find-Sentinel (Join-Path $env:LOCALAPPDATA 'Microsoft\Windows\WER')
    }
}

function Test-Clean($surfaces) { return -not ($surfaces.Values | Where-Object { $_.found.Count -gt 0 -or -not $_.complete }) }

function Get-RunSpools {
    # Run spools of the launch: files with size, SHA-256 and hits; the
    # directory owner and its access rules (SID, rights, allow/deny, inherited).
    $me = [Security.Principal.WindowsIdentity]::GetCurrent().User.Value
    return ,@(Get-RunDirectories | ForEach-Object {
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
        $left = @(Get-CimInstance Win32_Process -Filter "Name = 'msedgewebview2.exe'" | Where-Object { $_.CommandLine -like '*\Lintra\webview*' })
        if ($left.Count -eq 0) { return }
        Start-Sleep -Seconds 1
    } until ([DateTime]::UtcNow -ge $deadline)
    throw "WebView2 processes of the app still running: $($left.ProcessId -join ', ')"
}

function Start-Lintra([string] $Path = $Exe, [string[]] $Arguments = @()) {
    # Launch with the current environment; the visible owned window, painted.
    # The caller owns the process only once this returns: on any failure of
    # the setup the process is ended and collected here (review R2, as
    # privacy_capture.launch), then the error goes on.
    $app = if ($Arguments.Count) { Start-Process -FilePath $Path -ArgumentList $Arguments -PassThru } else { Start-Process -FilePath $Path -PassThru }
    try {
        $deadline = [DateTime]::UtcNow.AddSeconds(30)
        do { Start-Sleep -Milliseconds 300; $window = [LintraShellWindow]::FindVisible([uint32]$app.Id, 'Lintra') } until ($app.HasExited -or $window -ne [IntPtr]::Zero -or [DateTime]::UtcNow -ge $deadline)
        if ($window -eq [IntPtr]::Zero) { throw "Lintra window not visible after 30 s: $([LintraShellWindow]::Describe([uint32]$app.Id))" }
        if ($app.SessionId -ne $session) { throw 'Window outside this console session' }
        Wait-StableRender $window 60
        return @{ app = $app; window = $window }
    } catch {
        if (-not $app.HasExited) { Stop-Process -Id $app.Id -Force -ErrorAction SilentlyContinue }
        if (-not $app.WaitForExit(15000)) { throw "Process $($app.Id) did not end after a failed setup: $($_.Exception.Message)" }
        throw
    }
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
    Set-RunEnvironment @{ bundle = 'sentinel' }
    Set-SystemTheme 1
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
    Set-RunEnvironment @{ bundle = 'sentinel' }
    Set-SystemTheme 1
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
        $record.surfaces_after_kill = Get-PrivacySurfaces
        if ($left.Count -ne 1) { throw "Expected the one spool of the killed run, found $($left.Count)" }
        if (-not $left[0].owner_is_account -or $left[0].broad_access) { throw 'Spool of the killed run not private to the account' }
        if (-not ($left[0].files | Where-Object { $_.name -eq 'errors.jsonl' -and $_.hits.Count })) { throw 'The spool of the killed run does not hold the report' }
        # Same account and bundle: the new instance starts with no report and
        # leaves the spool as it was, for the operator (D05).
        $again = Start-Lintra
        $record.restart_sha256 = Save-LintraCapture $again.window 'privacy-restart-analisi'
        Send-LintraKeys $again.app $again.window @($T, $T, $T, '{ENTER}', 'WAIT')
        $record.restart_results_sha256 = Save-LintraCapture $again.window 'privacy-restart-risultati'
        Close-Lintra $again.app $again.window
        $record.restart_exit = $again.app.ExitCode
        Wait-WebViewExit
        $record.spools_after_restart = Get-RunSpools
        $record.surfaces_after_restart = Get-PrivacySurfaces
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

# T-MIG-P7-08 review round 1 (-SelfTest): the negatives of R2 and R3 on the
# real helpers, with no product process.
# - R3: a folder the account cannot list (deny ListDirectory) holding a copy
#   of the sentinel makes the surface incomplete, so not clean; readable
#   copies (ASCII, UTF-16LE) are found; a clean folder is complete with its
#   files counted; an absent root is reported as absent.
# - R2: a stand-in process whose window is titled «Lintra» and repaints every
#   200 ms never gives two equal frames: Start-Lintra must throw and leave no
#   such process behind.
# - T-UR-162, T-UR-163, T-UR-164: a spool the account already held is neither
#   observed nor removed, the launch's own is; a spool in TEMP is refused; the
#   measure needs the report of SYNTHETIC/v1.
function Test-RunSpools([string] $base) {
    $script:accountSpool = Join-Path $base 'account'
    $script:runTemp = Join-Path $base 'temp'
    $script:Flows = Join-Path $base 'fixtures'
    $schema = Join-Path $Flows 'synthetic\schemas\SYNTHETIC\v1'
    New-Item -ItemType Directory -Path "$accountSpool\lintra-desktop-run-earlier", $runTemp, $schema -Force | Out-Null
    [IO.File]::WriteAllText((Join-Path $schema 'flow.json'), '{}')
    $script:spoolsBefore = @('lintra-desktop-run-earlier')
    $none = @(Get-RunDirectories).Count
    $own = Join-Path $accountSpool 'lintra-desktop-run-own'
    New-Item -ItemType Directory -Path $own | Out-Null
    $seen = @(Get-RunDirectories | ForEach-Object { $_.Name })
    $report = Join-Path $own 'errors.jsonl'
    $refused = @(foreach ($line in @('{"flow":"CAD","schema_version":"2024-06.runtime-candidate.1"}', '{"flow":"SYNTHETIC","schema_version":"v2"}', '')) {
        [IO.File]::WriteAllText($report, $line)
        try { Assert-Synthetic | Out-Null } catch { $_.Exception.Message }
    })
    [IO.File]::WriteAllText($report, '{"flow":"SYNTHETIC","schema_version":"v1"}')
    $identity = Assert-Synthetic
    Remove-RunSpools
    $left = @(Get-ChildItem -LiteralPath $accountSpool -Name)
    New-Item -ItemType Directory -Path (Join-Path $runTemp 'lintra-desktop-run-fallback') | Out-Null
    $fallback = $null
    try { Get-RunDirectories | Out-Null } catch { $fallback = $_.Exception.Message }
    $script:spoolsBefore = $null; $script:runTemp = $null
    [ordered]@{ name = 'only-the-spools-of-the-launch'; passed = ($none -eq 0 -and "$seen" -eq 'lintra-desktop-run-own' -and "$left" -eq 'lintra-desktop-run-earlier'); seen = $seen; left = $left }
    [ordered]@{ name = 'spool-in-temp-refused'; passed = ($fallback -eq 'Run spool in TEMP, outside the account folder') }
    [ordered]@{ name = 'measure-needs-the-synthetic-schema'; passed = ($refused.Count -eq 3 -and $identity.bundle -eq 'external' -and $identity.sha256.Length -eq 64); refused = $refused }
}

function Invoke-SelfTest {
    $cases = @()
    $script:sentinel = 'ZQSELFTESTSENTINEL42'
    # Names of this invocation only (T-UR-164): another self-test keeps its own.
    $id = [Guid]::NewGuid().ToString('N')
    $base = Join-Path ([IO.Path]::GetTempPath()) "lintra-selftest-$id"
    New-Item -ItemType Directory -Path "$base\clean\sub", "$base\hits\sub", "$base\locked\deny" -Force | Out-Null
    [IO.File]::WriteAllText("$base\clean\a.txt", 'nothing here'); [IO.File]::WriteAllText("$base\clean\sub\b.txt", 'nor here')
    [IO.File]::WriteAllText("$base\hits\sub\ascii.txt", "x$($sentinel)y")
    [IO.File]::WriteAllBytes("$base\hits\utf16.bin", [Text.Encoding]::Unicode.GetBytes("x$($sentinel)y"))
    [IO.File]::WriteAllText("$base\locked\open.txt", 'nothing')
    [IO.File]::WriteAllText("$base\locked\deny\hidden.txt", $sentinel)
    $me = [Security.Principal.WindowsIdentity]::GetCurrent().User
    $denied = "$base\locked\deny"
    $acl = Get-Acl -LiteralPath $denied
    $rule = [Security.AccessControl.FileSystemAccessRule]::new($me, 'ListDirectory', 'Deny')
    $acl.AddAccessRule($rule); Set-Acl -LiteralPath $denied -AclObject $acl
    try {
        $scan = Find-Sentinel "$base\clean"
        $cases += [ordered]@{ name = 'clean-folder-complete'; passed = ($scan.complete -and $scan.files -eq 2 -and $scan.found.Count -eq 0 -and (Test-Clean @{ s = $scan })); scan = $scan }
        $scan = Find-Sentinel "$base\hits"
        $cases += [ordered]@{ name = 'ascii-and-utf16-found'; passed = ($scan.complete -and $scan.found.Count -eq 2 -and -not (Test-Clean @{ s = $scan })); scan = $scan }
        $scan = Find-Sentinel "$base\locked"
        $cases += [ordered]@{ name = 'unlistable-folder-not-clean'; passed = (-not $scan.complete -and $scan.unlisted.Count -ge 1 -and $scan.found.Count -eq 0 -and -not (Test-Clean @{ s = $scan })); scan = $scan }
        $scan = Find-Sentinel "$base\absent"
        $cases += [ordered]@{ name = 'absent-root-reported'; passed = (-not $scan.root_present -and $scan.files -eq 0); scan = $scan }
        $cases += Test-RunSpools "$base\spools"
    } finally {
        $acl = Get-Acl -LiteralPath $denied; $acl.RemoveAccessRule($rule) | Out-Null; Set-Acl -LiteralPath $denied -AclObject $acl
        Remove-Item -LiteralPath $base -Recurse -Force -ErrorAction SilentlyContinue
    }
    $stub = Join-Path ([IO.Path]::GetTempPath()) "lintra-unstable-window-$id.ps1"
    Set-Content -LiteralPath $stub -Encoding utf8 -Value @'
Add-Type -AssemblyName System.Windows.Forms
$form = [Windows.Forms.Form]::new(); $form.Text = 'Lintra'; $form.Width = 600; $form.Height = 400
$label = [Windows.Forms.Label]::new(); $label.Dock = 'Fill'; $label.Font = [Drawing.Font]::new('Consolas', 28); $form.Controls.Add($label)
$timer = [Windows.Forms.Timer]::new(); $timer.Interval = 200
$timer.Add_Tick({ $label.Text = [DateTime]::Now.ToString('HH:mm:ss.fff') }); $timer.Start()
[Windows.Forms.Application]::Run($form)
'@
    $record = [ordered]@{ name = 'start-lintra-failed-setup-collects-the-process'; passed = $false }
    try {
        $threw = $null
        try { Start-Lintra 'powershell.exe' @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', $stub) | Out-Null } catch { $threw = $_.Exception.Message }
        $left = @(Get-CimInstance Win32_Process -Filter "Name = 'powershell.exe'" | Where-Object { $_.CommandLine -like "*lintra-unstable-window-$id*" })
        $record.error_seen = $threw; $record.processes_left = $left.Count
        $record.passed = ($threw -eq 'Rendering did not become stable' -and $left.Count -eq 0)
        foreach ($process in $left) { Stop-Process -Id $process.ProcessId -Force -ErrorAction SilentlyContinue }
    } finally { Remove-Item -LiteralPath $stub -ErrorAction SilentlyContinue }
    $cases += $record
    return ,$cases
}

# T-MIG-P7-08 review round 1 (-Perf -Flows): the native measurements of
# perf_native.py on WebView2, same samples (stress300k.txt, stress1m.txt of
# windows_fixtures.py, the bytes of the Rust input writer) and same keys.
# Measured per session: launch → window painted (Start-Lintra, includes the
# first stable render, so not comparable with the Linux setup time); Return
# on «Avvia analisi» → published spool (errors.jsonl, polled every 10 ms);
# End/Home in the grid and «Pagina 2»/«Pagina 1» → first frame that differs
# (resolution: the frame capture time, recorded); memory of the app process
# and of each WebView2 process of its profile (working set, private bytes,
# peak) at each stage. Each stage also records its UTC and local start/end
# so the frame intervals PresentMon records (started outside, elevated) can
# be cut by stage.
function Get-Percentiles($samples) {
    $values = @($samples | Where-Object { $null -ne $_ } | Sort-Object)
    if ($values.Count -eq 0) { return [ordered]@{ n = 0; timeouts = @($samples).Count } }
    $rank = { param($p) $values[[Math]::Max(1, [Math]::Min($values.Count, [int][Math]::Ceiling($values.Count * $p))) - 1] }
    return [ordered]@{ n = $values.Count; timeouts = @($samples).Count - $values.Count; p50_ms = (& $rank 0.5); p95_ms = (& $rank 0.95); max_ms = $values[-1]; samples_ms = @($samples) }
}

function Get-LintraMemory($app) {
    $processes = @(Get-CimInstance Win32_Process | Where-Object { $_.ProcessId -eq $app.Id -or ($_.Name -eq 'msedgewebview2.exe' -and $_.CommandLine -like '*\Lintra\webview*') } | ForEach-Object {
        $live = Get-Process -Id $_.ProcessId -ErrorAction SilentlyContinue
        if ($live) {
            $type = if ($_.ProcessId -eq $app.Id) { 'app' } elseif ($_.CommandLine -match '--type=([\w-]+)') { $Matches[1] } else { 'browser' }
            [ordered]@{ pid = $_.ProcessId; type = $type; working_set_kib = [int64]($live.WorkingSet64 / 1KB); private_kib = [int64]($live.PrivateMemorySize64 / 1KB); peak_working_set_kib = [int64]($live.PeakWorkingSet64 / 1KB) }
        } })
    return [ordered]@{ processes = $processes
        total_working_set_kib = [int64](($processes | ForEach-Object { $_.working_set_kib } | Measure-Object -Sum).Sum)
        total_private_kib = [int64](($processes | ForEach-Object { $_.private_kib } | Measure-Object -Sum).Sum) }
}

function Get-Mark { return [ordered]@{ utc = [DateTime]::UtcNow.ToString('o'); local = [DateTime]::Now.ToString('o') } }

function Measure-Change([IntPtr] $window, [string] $key) {
    # ms from the key to the first client frame that differs; frame time apart.
    $before = (Get-ClientFrame $window).hash
    Assert-Foreground $window
    $clock = [Diagnostics.Stopwatch]::StartNew()
    [Windows.Forms.SendKeys]::SendWait($key)
    $frames = @()
    while ($clock.Elapsed.TotalSeconds -lt 10) {
        $grab = $clock.Elapsed.TotalMilliseconds
        $hash = (Get-ClientFrame $window).hash
        $frames += $clock.Elapsed.TotalMilliseconds - $grab
        if ($hash -ne $before) {
            $ms = [Math]::Round($clock.Elapsed.TotalMilliseconds, 2)
            Start-Sleep -Milliseconds 500  # let loading finish before the next sample
            return @{ ms = $ms; frame_ms = ($frames | Measure-Object -Maximum).Maximum }
        }
    }
    return @{ ms = $null; frame_ms = ($frames | Measure-Object -Maximum).Maximum }
}

function Invoke-PerfSession([string] $name, [string] $sample) {
    $record = [ordered]@{ name = $name; sample = $sample; status = 'FAILED'; marks = [ordered]@{} }
    Set-RunEnvironment @{}
    Set-SystemTheme 1
    $record.sample_sha256 = (Get-FileHash -LiteralPath (Join-Path $Flows $sample) -Algorithm SHA256).Hash.ToLowerInvariant()
    $lintra = $null
    try {
        $clock = [Diagnostics.Stopwatch]::StartNew()
        $lintra = Start-Lintra
        $record.launch_to_painted_ms = [Math]::Round($clock.Elapsed.TotalMilliseconds, 1)
        $client = [LintraShellWindow+Rect]::new(); [LintraShellWindow]::GetClientRect($lintra.window, [ref]$client) | Out-Null
        $record.client_physical = @($client.Right, $client.Bottom); $record.dpi = [LintraShellWindow]::GetDpiForWindow($lintra.window)
        $start = Get-Mark; Start-Sleep -Seconds 2; $record.marks.idle = @($start, (Get-Mark))
        $memory = [ordered]@{ idle = Get-LintraMemory $lintra.app }
        Send-LintraKeys $lintra.app $lintra.window ($select + @($T, '{ENTER}', "DIALOG:$sample", 'WAIT') + @($T) * 4)
        Assert-Foreground $lintra.window
        $start = Get-Mark; $clock.Restart()
        [Windows.Forms.SendKeys]::SendWait('{ENTER}')
        while (-not (Get-RunDirectories | Where-Object { Test-Path -LiteralPath (Join-Path $_.FullName 'errors.jsonl') -PathType Leaf })) {
            if ($clock.Elapsed.TotalSeconds -gt 600) { throw 'Run not published in 600 s' }
            Start-Sleep -Milliseconds 10
        }
        $record.run_to_published_ms = [Math]::Round($clock.Elapsed.TotalMilliseconds, 1)
        $record.marks.run = @($start, (Get-Mark))
        $record.schema = Assert-Synthetic
        # The spool is published before the index is built (1M: seconds) and
        # the run stays active, with «Interrompi analisi» in the tab order:
        # the keys to Risultati wait for the terminal state, when the sliding
        # bar stops and two frames are equal.
        $clock.Restart(); Wait-StableRender $lintra.window 300
        $record.published_to_settled_ms = [Math]::Round($clock.Elapsed.TotalMilliseconds, 1)
        $memory.after_run = Get-LintraMemory $lintra.app
        Send-LintraKeys $lintra.app $lintra.window ($toResults + @($T) * 9 + @('{DOWN}', 'WAIT'))
        $record.results_sha256 = Save-LintraCapture $lintra.window "perf-$name-results"
        $start = Get-Mark
        $selection = @(for ($i = 0; $i -lt 20; $i++) { Measure-Change $lintra.window $(if ($i % 2 -eq 0) { '{END}' } else { '{HOME}' }) })
        $record.marks.selection = @($start, (Get-Mark))
        $memory.after_selection = Get-LintraMemory $lintra.app
        Send-LintraKeys $lintra.app $lintra.window (@($T) * 3)
        $start = Get-Mark
        $paging = @(for ($i = 0; $i -lt 10; $i++) {
            Measure-Change $lintra.window '{ENTER}'  # «Pagina 2», then «Pagina 1»
            Assert-Foreground $lintra.window
            [Windows.Forms.SendKeys]::SendWait($(if ($i % 2 -eq 0) { '+{TAB}' } else { '{TAB}' })); Start-Sleep -Milliseconds 400
        })
        $record.marks.paging = @($start, (Get-Mark))
        $record.paged_sha256 = Save-LintraCapture $lintra.window "perf-$name-paged"
        $memory.after_paging = Get-LintraMemory $lintra.app
        $record.memory = $memory
        $record.selection_input_to_change = Get-Percentiles @($selection | ForEach-Object { $_.ms })
        $record.page_input_to_change = Get-Percentiles @($paging | ForEach-Object { $_.ms })
        $record.frame_capture_ms_max = [Math]::Round((@($selection + $paging) | ForEach-Object { $_.frame_ms } | Measure-Object -Maximum).Maximum, 2)
        Close-Lintra $lintra.app $lintra.window
        $record.exit_code = $lintra.app.ExitCode
        Wait-WebViewExit
        $record.spools_after_exit = @(Get-RunDirectories | ForEach-Object { $_.Name })
        if ($record.spools_after_exit.Count) { throw 'Run spool left after a normal close' }
        $record.status = 'MEASURED'
    } catch { $record.error = $_.Exception.Message }
    finally { if ($lintra -and -not $lintra.app.HasExited) { Stop-Process -Id $lintra.app.Id -Force -ErrorAction SilentlyContinue } }
    return $record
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
    if ($SelfTest) {
        $result.self_test = Invoke-SelfTest
        $result.passed = -not ($result.self_test | Where-Object { -not $_.passed })
    } elseif ($Perf) {
        if (-not $Flows) { throw '-Perf requires -Flows' }
        $result.perf = @((Invoke-PerfSession 'stress-300k' 'stress300k.txt'), (Invoke-PerfSession 'stress-1m' 'stress1m.txt'))
        $result.passed = -not ($result.perf | Where-Object { $_.status -ne 'MEASURED' -or $_.exit_code -ne 0 })
    } elseif ($Privacy) {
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
    if ($runTempIndex -gt 0) {
        try { Remove-RunSpools } catch { $result.cleanup_error = $_.Exception.Message }
        Remove-Item -LiteralPath $runTempBase -Recurse -Force -ErrorAction SilentlyContinue
    }
    if ($themeTouched) {
        if ($null -eq $originalTheme) { Remove-ItemProperty -Path $themeKey -Name AppsUseLightTheme -ErrorAction SilentlyContinue }
        else { Set-ItemProperty -Path $themeKey -Name AppsUseLightTheme -Value $originalTheme -Type DWord }
    }
    $result | ConvertTo-Json -Depth 10 | Set-Content -LiteralPath (Join-Path $Output 'receipt.json') -Encoding utf8
}
if (-not $result.passed) { exit 1 }

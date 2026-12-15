# Diagnostic: which top-level windows exist while the file dialog is open.
$ErrorActionPreference = 'Stop'
$out = "C:\LintraUREL02\out\diag3-$env:USERNAME.json"
Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class DiagWin {
    delegate bool EnumProc(IntPtr w, IntPtr l);
    [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc f, IntPtr l);
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr w);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr w, out uint pid);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetWindowText(IntPtr w, System.Text.StringBuilder s, int n);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr w, System.Text.StringBuilder s, int n);
    public static IntPtr Dialog(uint pid) {
        IntPtr found = IntPtr.Zero;
        EnumWindows((w, l) => { uint p; GetWindowThreadProcessId(w, out p); var c = new System.Text.StringBuilder(256); GetClassName(w, c, 256);
            if (p == pid && IsWindowVisible(w) && c.ToString() == "#32770") { found = w; return false; } return true; }, IntPtr.Zero);
        return found;
    }
    public static string[] All() {
        var list = new System.Collections.Generic.List<string>();
        EnumWindows((w, l) => { uint p; GetWindowThreadProcessId(w, out p);
            if (IsWindowVisible(w)) { var t = new System.Text.StringBuilder(256); GetWindowText(w, t, 256); var c = new System.Text.StringBuilder(256); GetClassName(w, c, 256);
                list.Add(p + "|" + c + "|" + t); } return true; }, IntPtr.Zero);
        return list.ToArray();
    }
}
'@
$env:LINTRA_SCHEMA_DIR = 'C:\LintraUREL02\fixtures\bundle\schemas'
$env:LINTRA_REFERENCE_DATA_DIR = 'C:\LintraUREL02\fixtures\bundle\reference-data'
$env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = '--remote-debugging-port=9227'
$app = Start-Process -FilePath 'C:\Program Files\Lintra\lintra-desktop.exe' -PassThru
Start-Sleep -Seconds 15
$page = @(Invoke-RestMethod -Uri 'http://127.0.0.1:9227/json/list') | Where-Object { $_.type -eq 'page' } | Select-Object -First 1
$ws = [Net.WebSockets.ClientWebSocket]::new()
$ws.ConnectAsync([Uri]$page.webSocketDebuggerUrl, [Threading.CancellationToken]::None).Wait()
$js = "(() => { const s = [...document.querySelectorAll('select')]; const f = document.getElementById('selection-flow'); Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype,'value').set.call(f,[...f.options].find(o=>o.textContent.startsWith('SYNTHETIC')).value); f.dispatchEvent(new Event('change',{bubbles:true})); setTimeout(()=>{ const v=document.getElementById('selection-version'); Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype,'value').set.call(v,[...v.options].find(o=>o.value!=='').value); v.dispatchEvent(new Event('change',{bubbles:true})); setTimeout(()=>{ document.querySelector('input[name=analysis-mode][value=full]').click(); setTimeout(()=>{ [...document.querySelectorAll('button')].find(b=>b.getAttribute('aria-label')==='Scegli il file per il tracciato S').click(); }, 2000); }, 2000); }, 2000); return 'ok'; })()"
$msg = @{ id = 1; method = 'Runtime.evaluate'; params = @{ expression = $js } } | ConvertTo-Json -Compress -Depth 5
$ws.SendAsync([ArraySegment[byte]]::new([Text.Encoding]::UTF8.GetBytes($msg)), 'Text', $true, [Threading.CancellationToken]::None).Wait()
Start-Sleep -Seconds 12
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
$uia = [Windows.Automation.AutomationElement]
$h = [DiagWin]::Dialog([uint32]$app.Id)
$dlg = if ($h -ne [IntPtr]::Zero) { $uia::FromHandle($h) } else { $null }
$walker = [Windows.Automation.TreeWalker]::RawViewWalker
function Walk($e, $depth) { if ($depth -gt 12) { return }; $c = $walker.GetFirstChild($e); while ($c) { "$('  ' * $depth)$($c.Current.AutomationId)|$($c.Current.ControlType.ProgrammaticName)|$($c.Current.ClassName)|$($c.Current.Name)"; Walk $c ($depth + 1); $c = $walker.GetNextSibling($c) } }
$tree = if ($dlg) { @("hwnd $h"; Walk $dlg 0) } else { @('no dialog') }
$procs = @(Get-Process | Where-Object { $_.Name -match 'lintra|msedgewebview2' } | ForEach-Object { "$($_.Id)|$($_.Name)|session $($_.SessionId)" })
[ordered]@{ app_pid = $app.Id; processes = $procs; windows = [DiagWin]::All(); tree = $tree } | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath $out -Encoding utf8
$app.Kill()

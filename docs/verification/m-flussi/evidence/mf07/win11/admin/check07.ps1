# M-FLUSSI-07 on Windows 11: one standard account in its own console session
# (scheduled task, Interactive, Limited), with the installed candidate.
#  1. resource-budget.json written as the P804-15 probe writes it, with
#     Windows PowerShell 5.1 Set-Content -Encoding utf8, so with a BOM: the
#     app must read it as configured (finding 1).
#  2. The version the app shows, in the side bar and in Informazioni, is the
#     installer's own (finding 6): -Expected.
# The page is reached over the WebView2 DevTools port of this process only;
# the budget state is asked to the backend over the app's own IPC channel.
# Writes C:\LintraMF05\out\<account>-check07\result.json and page.png.
param([Parameter(Mandatory)][string]$Expected)
$ErrorActionPreference = 'Stop'; $ProgressPreference = 'SilentlyContinue'
$out = "C:\LintraMF05\out\$env:USERNAME-check07"
if (Test-Path -LiteralPath $out) { throw "Refusing to overwrite $out" }
New-Item -ItemType Directory -Path $out | Out-Null
$exe = 'C:\Program Files\Lintra\lintra-desktop.exe'
$result = [ordered]@{ user = $env:USERNAME; powershell = $PSVersionTable.PSVersion.ToString(); expected_version = $Expected }

$config = Join-Path $env:LOCALAPPDATA 'Lintra\config'
New-Item -ItemType Directory -Force $config | Out-Null
$budget = Join-Path $config 'resource-budget.json'
Set-Content -LiteralPath $budget -Encoding utf8 -Value '{ "version": 1, "measurement_source": "Qualifica sintetica M-FLUSSI-07", "input_bytes": null, "reference_bytes": 1048576 }'
$bytes = [IO.File]::ReadAllBytes($budget)
$result.budget_first_bytes = ($bytes[0..2] | ForEach-Object { '{0:x2}' -f $_ }) -join ' '
$result.budget_bom = $result.budget_first_bytes -eq 'ef bb bf'
$result.exe_sha256 = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash.ToLowerInvariant()
$result.exe_product_version = (Get-Item -LiteralPath $exe).VersionInfo.ProductVersion

$script:cdpId = 0
function Cdp([string]$method, $params) {
    $script:cdpId++
    $message = [ordered]@{ id = $script:cdpId; method = $method; params = $params } | ConvertTo-Json -Depth 10 -Compress
    $send = [Text.Encoding]::UTF8.GetBytes($message)
    $script:ws.SendAsync([ArraySegment[byte]]::new($send), [Net.WebSockets.WebSocketMessageType]::Text, $true, [Threading.CancellationToken]::None).Wait()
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
    $answer = Cdp 'Runtime.evaluate' @{ expression = $expression; returnByValue = $true; awaitPromise = $true }
    if ($answer.exceptionDetails) { throw "Page exception: $($answer.exceptionDetails.exception.description)" }
    $answer.result.value
}

Remove-Item Env:LINTRA_SCHEMA_DIR, Env:LINTRA_REFERENCE_DATA_DIR -ErrorAction SilentlyContinue
$env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = '--remote-debugging-port=9227'
$app = Start-Process -FilePath $exe -PassThru
$null = $app.Handle
try {
    $deadline = [DateTime]::UtcNow.AddSeconds(90)
    $page = $null
    while (-not $page -and [DateTime]::UtcNow -lt $deadline) {
        try { $page = @(Invoke-RestMethod -Uri 'http://127.0.0.1:9227/json/list' -TimeoutSec 3) | Where-Object { $_.type -eq 'page' -and $_.url -like 'http://tauri.localhost/*' } | Select-Object -First 1 } catch { }
        if (-not $page) { Start-Sleep -Milliseconds 500 }
    }
    if (-not $page) { throw 'No WebView2 page on the DevTools port' }
    $script:ws = [Net.WebSockets.ClientWebSocket]::new()
    $script:ws.ConnectAsync([Uri]$page.webSocketDebuggerUrl, [Threading.CancellationToken]::None).Wait()
    # The side bar shows the version once app_info has answered.
    $deadline = [DateTime]::UtcNow.AddSeconds(60)
    while (-not (Evaluate "!!document.querySelector('.service-version')") -and [DateTime]::UtcNow -lt $deadline) { Start-Sleep -Milliseconds 500 }
    $result.sidebar_text = Evaluate "document.querySelector('.service-version')?.textContent ?? null"
    $result.informazioni_text = Evaluate @'
(async () => {
  const button = [...document.querySelectorAll('nav[aria-label="Sezioni"] button')].find(b => b.textContent.includes('Informazioni'));
  if (!button) return null;
  button.click();
  for (let i = 0; i < 50; i += 1) {
    const dd = document.querySelector('section[aria-labelledby="about-version"] dd');
    if (dd) return dd.textContent;
    await new Promise(resolve => setTimeout(resolve, 100));
  }
  return null;
})()
'@
    $result.budget_reply = Evaluate @'
(async () => {
  const request = { schemaVersion: 1, request_id: 'mf07_budget', kind: 'request', operation: 'resource_budget_state', payload: { schemaVersion: 1 } };
  const raw = await window.__TAURI_INTERNALS__.invoke('lintra_ipc', new TextEncoder().encode(JSON.stringify(request)));
  return new TextDecoder().decode(raw);
})()
'@
    $shot = Cdp 'Page.captureScreenshot' @{ format = 'png' }
    [IO.File]::WriteAllBytes((Join-Path $out 'page.png'), [Convert]::FromBase64String($shot.data))
} catch {
    $result.bench_error = "$_"
} finally {
    if ($script:ws) { $script:ws.Dispose() }
    if (-not $app.HasExited) { $app.CloseMainWindow() | Out-Null }
    if (-not $app.WaitForExit(30000)) { $app.Kill(); $result.closed = 'killed' } else { $result.closed = "exit $($app.ExitCode)" }
}

$reply = if ($result.budget_reply) { $result.budget_reply | ConvertFrom-Json } else { $null }
$result.budget_state = $reply.payload.state
$result.budget_reference_bytes = $reply.payload.reference_bytes
$result.checks = [ordered]@{
    budget_written_with_bom = [bool]$result.budget_bom
    budget_read_as_configured = $result.budget_state -eq 'configured' -and $result.budget_reference_bytes -eq '1048576'
    sidebar_shows_installer_version = $result.sidebar_text -like "v$Expected *"
    informazioni_shows_installer_version = $result.informazioni_text -eq $Expected
}
$result.passed = (-not $result.bench_error) -and -not ($result.checks.Values -contains $false)
$result.finished_utc = [DateTime]::UtcNow.ToString('o')
$result | ConvertTo-Json -Depth 6 | Set-Content -LiteralPath (Join-Path $out 'result.json') -Encoding utf8
if (-not $result.passed) { exit 1 }

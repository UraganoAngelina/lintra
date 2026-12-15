# Administrator snapshot __LABEL__: installation, runtime, network, and both
# accounts' data hashed by a one-shot SYSTEM task (bench\data.ps1).
$ErrorActionPreference = 'Stop'; $ProgressPreference = 'SilentlyContinue'
$label = '__LABEL__'
$target = "C:\LintraUREL02\out\data-$label.json"
if (Test-Path -LiteralPath $target) { throw "Snapshot $label exists" }
$action = New-ScheduledTaskAction -Execute 'powershell.exe' -Argument "-NoProfile -ExecutionPolicy Bypass -File C:\LintraUREL02\data.ps1 -Label $label"
Register-ScheduledTask -TaskName 'Lintra-UREL02-data' -Action $action -Principal (New-ScheduledTaskPrincipal -UserId 'SYSTEM' -LogonType ServiceAccount -RunLevel Highest) -Force | Out-Null
Start-ScheduledTask -TaskName 'Lintra-UREL02-data'
$deadline = [DateTime]::UtcNow.AddMinutes(5)
while (-not (Test-Path -LiteralPath $target) -and [DateTime]::UtcNow -lt $deadline) { Start-Sleep -Seconds 2 }
Unregister-ScheduledTask -TaskName 'Lintra-UREL02-data' -Confirm:$false
if (-not (Test-Path -LiteralPath $target)) { throw 'No data snapshot' }
$uninstall = @(Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*', 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*' -ErrorAction SilentlyContinue |
    Where-Object { $_.DisplayName -eq 'Lintra' } | Select-Object DisplayName, DisplayVersion, Publisher, InstallLocation)
$exe = 'C:\Program Files\Lintra\lintra-desktop.exe'
$probes = foreach ($t in '1.1.1.1', '8.8.8.8') {
    $client = [Net.Sockets.TcpClient]::new()
    try { $ok = $client.ConnectAsync($t, 443).Wait(5000) -and $client.Connected } catch { $ok = $false } finally { $client.Dispose() }
    [ordered]@{ target = "${t}:443"; connected = $ok }
}
[ordered]@{
    label = $label
    hklm_uninstall = $uninstall
    program_files = if (Test-Path -LiteralPath 'C:\Program Files\Lintra') { @(Get-ChildItem -LiteralPath 'C:\Program Files\Lintra' -File -Recurse | ForEach-Object { $_.FullName.Substring(25) }) } else { @() }
    installed_exe_sha256 = if (Test-Path -LiteralPath $exe) { (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash.ToLowerInvariant() } else { $null }
    webview2_runtime = @(Get-ItemProperty 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\*' -ErrorAction SilentlyContinue | Where-Object { $_.name -match 'WebView2' } | Select-Object name, pv)
    internet_probes = @($probes)
    lintra_services = @(Get-Service | Where-Object { $_.DisplayName -match 'Lintra' } | Select-Object -ExpandProperty Name)
    start_menu = @(Get-ChildItem 'C:\ProgramData\Microsoft\Windows\Start Menu\Programs' -Recurse -Filter 'Lintra*.lnk' -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Name)
    data = Get-Content -LiteralPath $target -Raw | ConvertFrom-Json
} | ConvertTo-Json -Depth 10

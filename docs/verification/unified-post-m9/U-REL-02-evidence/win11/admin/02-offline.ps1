# Guest-only outbound block to the Internet (SSH from the host subnet keeps working).
$ErrorActionPreference = 'Stop'; $ProgressPreference = 'SilentlyContinue'
if (-not (Get-NetFirewallRule -DisplayName 'Lintra-UREL02-Offline' -ErrorAction SilentlyContinue)) {
    New-NetFirewallRule -DisplayName 'Lintra-UREL02-Offline' -Direction Outbound -Action Block -RemoteAddress Internet -Profile Any | Out-Null
}
$probes = foreach ($target in @('1.1.1.1', '8.8.8.8')) {
    $client = [Net.Sockets.TcpClient]::new()
    try { $ok = $client.ConnectAsync($target, 443).Wait(5000) -and $client.Connected } catch { $ok = $false } finally { $client.Dispose() }
    [ordered]@{ target = "${target}:443"; connected = $ok }
}
[ordered]@{ rule = (Get-NetFirewallRule -DisplayName 'Lintra-UREL02-Offline' | Select-Object Enabled, Direction, Action); internet_probes = @($probes) } | ConvertTo-Json -Depth 4
if (@($probes | Where-Object { $_.connected }).Count -ne 0) { throw 'Internet still reachable' }

# Administrator snapshot of installation and per-account data (read only).
$ErrorActionPreference = 'Stop'; $ProgressPreference = 'SilentlyContinue'
function Get-Sha256([string]$path) { if (Test-Path -LiteralPath $path) { (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash.ToLowerInvariant() } else { $null } }
$uninstall = @(Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*', 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*' -ErrorAction SilentlyContinue |
    Where-Object { $_.DisplayName -eq 'Lintra' } | Select-Object PSPath, DisplayName, DisplayVersion, Publisher, InstallLocation, UninstallString)
$userUninstall = @(Get-ChildItem 'Registry::HKEY_USERS' -ErrorAction SilentlyContinue | ForEach-Object { Get-ItemProperty "Registry::$($_.Name)\Software\Microsoft\Windows\CurrentVersion\Uninstall\*" -ErrorAction SilentlyContinue } | Where-Object { $_.DisplayName -eq 'Lintra' } | Select-Object PSPath, DisplayVersion)
$root = 'C:\Program Files\Lintra'
$files = if (Test-Path -LiteralPath $root) { @(Get-ChildItem -LiteralPath $root -File -Recurse | Sort-Object FullName | ForEach-Object { [ordered]@{ path = $_.FullName.Substring($root.Length); bytes = $_.Length; sha256 = Get-Sha256 $_.FullName } }) } else { @() }
$accounts = foreach ($user in @('lintra-agent', 'lintra-test2')) {
    $local = "C:\Users\$user\AppData\Local"
    [ordered]@{
        account = $user
        budget_sha256 = Get-Sha256 "$local\Lintra\config\resource-budget.json"
        sentinel_sha256 = Get-Sha256 "$local\Lintra\qualification-sentinel.txt"
        webview_profile = Test-Path -LiteralPath "$local\Lintra\webview\EBWebView"
        webview_profile_files = @(Get-ChildItem -LiteralPath "$local\Lintra\webview" -File -Recurse -Force -ErrorAction SilentlyContinue).Count
        tauri_default_folders = @("C:\Users\$user\AppData\Roaming\it.lintra.desktop", "$local\it.lintra.desktop" | Where-Object { Test-Path -LiteralPath $_ })
        data_acl = if (Test-Path -LiteralPath "$local\Lintra") { @((Get-Acl -LiteralPath "$local\Lintra").Access | ForEach-Object { "$($_.IdentityReference):$($_.FileSystemRights):$($_.AccessControlType)" }) } else { @() }
    }
}
$runtime = @(Get-ItemProperty 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\*', 'HKLM:\SOFTWARE\Microsoft\EdgeUpdate\Clients\*' -ErrorAction SilentlyContinue | Where-Object { $_.name -match 'WebView2' } | Select-Object name, pv)
$probes = foreach ($target in @('1.1.1.1', '8.8.8.8')) {
    $client = [Net.Sockets.TcpClient]::new()
    try { $ok = $client.ConnectAsync($target, 443).Wait(5000) -and $client.Connected } catch { $ok = $false } finally { $client.Dispose() }
    [ordered]@{ target = "${target}:443"; connected = $ok }
}
[ordered]@{
    hklm_uninstall = $uninstall
    per_user_uninstall = $userUninstall
    program_files = $files
    webview2_runtime = $runtime
    accounts = @($accounts)
    offline_rule = [bool](Get-NetFirewallRule -DisplayName 'Lintra-P9-02-Offline' -ErrorAction SilentlyContinue)
    internet_probes = @($probes)
    lintra_services = @(Get-Service | Where-Object { $_.DisplayName -match 'Lintra' } | Select-Object Name)
} | ConvertTo-Json -Depth 5

# Run as SYSTEM: SHA-256 of the synthetic data the P804-15 probe writes at the
# install stage (budget and sentinel) in both accounts, and (review R1-01) of
# every file of the account data folders except the WebView2 profile and the
# run spool, plus the bench key folder, into out\data-<Label>.json.
param([Parameter(Mandatory)][string]$Label)
$ErrorActionPreference = 'Stop'
$accounts = foreach ($user in 'lintra-agent', 'lintra-test2') {
    $root = "C:\Users\$user\AppData\Local\Lintra"
    [ordered]@{
        account = $user
        lintra_owner = if (Test-Path -LiteralPath $root) { (Get-Acl -LiteralPath $root).Owner } else { $null }
        files = @(foreach ($f in 'config\resource-budget.json', 'qualification-sentinel.txt') {
            $p = Join-Path $root $f
            [ordered]@{ path = $f; sha256 = if (Test-Path -LiteralPath $p) { (Get-FileHash -LiteralPath $p -Algorithm SHA256).Hash.ToLowerInvariant() } else { $null } }
        })
        tree = @(foreach ($base in $root, "C:\Users\$user\AppData\Local\LintraMF05Key") {
            if (Test-Path -LiteralPath $base) {
                Get-ChildItem -LiteralPath $base -File -Recurse -Force | Where-Object { $_.FullName -notmatch '\\(webview|spool)\\' } | Sort-Object FullName | ForEach-Object {
                    [ordered]@{ path = $_.FullName.Substring("C:\Users\$user\AppData\Local\".Length); bytes = $_.Length; sha256 = (Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant() }
                }
            }
        })
    }
}
[ordered]@{ label = $Label; time_utc = [DateTime]::UtcNow.ToString('o'); accounts = @($accounts) } | ConvertTo-Json -Depth 6 | Set-Content -LiteralPath "C:\LintraMF05\out\data-$Label.json" -Encoding utf8

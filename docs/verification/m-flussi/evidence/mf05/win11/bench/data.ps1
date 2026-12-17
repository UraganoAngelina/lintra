# Run as SYSTEM: SHA-256 of the synthetic data the P804-15 probe writes at the
# install stage (budget and sentinel) in both accounts, into out\data-<Label>.json.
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
    }
}
[ordered]@{ label = $Label; time_utc = [DateTime]::UtcNow.ToString('o'); accounts = @($accounts) } | ConvertTo-Json -Depth 6 | Set-Content -LiteralPath "C:\LintraMF05\out\data-$Label.json" -Encoding utf8

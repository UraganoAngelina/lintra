# Run as SYSTEM (the account folders admit only their owner and SYSTEM):
# SHA-256 of every file of both accounts' archives, backups, key and reports,
# and the ACL owner of the Lintra folders, into out\data-<Label>.json.
param([Parameter(Mandatory)][string]$Label)
$ErrorActionPreference = 'Stop'
$accounts = foreach ($user in 'lintra-agent', 'lintra-test2') {
    $userRoot = "C:\Users\$user"
    $roots = [ordered]@{
        archives = "$userRoot\AppData\Local\Lintra\archives"; backups = "$userRoot\AppData\Local\Lintra\backups"
        key = "$userRoot\AppData\Local\LintraUREL02Key"; reports = "$userRoot\Documents\LintraUREL02"
    }
    [ordered]@{
        account = $user
        lintra_owner = if (Test-Path -LiteralPath "$userRoot\AppData\Local\Lintra") { (Get-Acl -LiteralPath "$userRoot\AppData\Local\Lintra").Owner } else { $null }
        data = foreach ($name in $roots.Keys) {
            $root = $roots[$name]
            $files = if (Test-Path -LiteralPath $root) { @(Get-ChildItem -LiteralPath $root -File -Recurse -Force | Sort-Object FullName | ForEach-Object { [ordered]@{ path = $_.FullName.Substring($root.Length); bytes = $_.Length; sha256 = (Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant() } }) } else { @() }
            [ordered]@{ root = $name; files = $files }
        }
    }
}
[ordered]@{ label = $Label; time_utc = [DateTime]::UtcNow.ToString('o'); accounts = @($accounts) } | ConvertTo-Json -Depth 8 | Set-Content -LiteralPath "C:\LintraUREL02\out\data-$Label.json" -Encoding utf8

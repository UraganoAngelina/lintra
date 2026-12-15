# Final bench files as deployed in the VM (after the fixes of the attempts).
$ErrorActionPreference = 'Stop'
Get-ChildItem C:\LintraUREL02 -File -Recurse | Where-Object { $_.FullName -notlike 'C:\LintraUREL02\out\*' } | Sort-Object FullName | ForEach-Object { "$((Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant())  $($_.FullName.Substring(16))" }

# Bench integrity: standard accounts may read and run, never change, the bench,
# the fixtures and the installers; only out\ takes their results. Also parses
# every script, so a syntax error stops here and not in the console session.
$ErrorActionPreference = 'Stop'
New-Item -ItemType Directory -Force 'C:\LintraUREL02\out' | Out-Null
icacls C:\LintraUREL02 /inheritance:r /grant:r '*S-1-5-32-544:(OI)(CI)F' '*S-1-5-18:(OI)(CI)F' '*S-1-5-32-545:(OI)(CI)RX' | Out-Null
if ($LASTEXITCODE -ne 0) { throw 'icacls failed' }
icacls 'C:\LintraUREL02\*' /reset /T /Q | Out-Null
icacls 'C:\LintraUREL02\out' /grant '*S-1-5-32-545:(OI)(CI)M' | Out-Null
$parse = foreach ($f in Get-ChildItem C:\LintraUREL02 -Filter *.ps1) {
  $errors = $null; [System.Management.Automation.Language.Parser]::ParseFile($f.FullName, [ref]$null, [ref]$errors) | Out-Null
  [ordered]@{ file = $f.Name; errors = @($errors | ForEach-Object { $_.Message }) }
}
[ordered]@{
  acl = @((Get-Acl C:\LintraUREL02).Access | ForEach-Object { "$($_.IdentityReference):$($_.FileSystemRights)" })
  files = @(Get-ChildItem C:\LintraUREL02 -File -Recurse | Where-Object { $_.FullName -notlike 'C:\LintraUREL02\out\*' } | Sort-Object FullName | ForEach-Object { [ordered]@{ name = $_.FullName.Substring(16); bytes = $_.Length; sha256 = (Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant() } })
  parse = @($parse)
} | ConvertTo-Json -Depth 4
if (@($parse | Where-Object { $_.errors.Count -gt 0 }).Count -ne 0) { throw 'Script parse errors' }

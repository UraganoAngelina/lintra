# Harness integrity: standard accounts may read and run, never change, the probes and artifacts.
# Also parses every probe, so a syntax error stops here and not in the console session.
$ErrorActionPreference = 'Stop'
icacls C:\LintraP902 /inheritance:r /grant:r '*S-1-5-32-544:(OI)(CI)F' '*S-1-5-18:(OI)(CI)F' '*S-1-5-32-545:(OI)(CI)RX' | Out-Null
if ($LASTEXITCODE -ne 0) { throw 'icacls failed' }
icacls 'C:\LintraP902\*' /reset /T /Q | Out-Null
$parse = foreach ($f in Get-ChildItem C:\LintraP902 -Filter *.ps1) {
  $errors = $null; [System.Management.Automation.Language.Parser]::ParseFile($f.FullName, [ref]$null, [ref]$errors) | Out-Null
  [ordered]@{ file = $f.Name; errors = @($errors | ForEach-Object { $_.Message }) }
}
[ordered]@{
  acl = @((Get-Acl C:\LintraP902).Access | ForEach-Object { "$($_.IdentityReference):$($_.FileSystemRights)" })
  files = @(Get-ChildItem C:\LintraP902 -File | ForEach-Object { [ordered]@{ name = $_.Name; bytes = $_.Length; sha256 = (Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant() } })
  parse = @($parse)
} | ConvertTo-Json -Depth 4
if (@($parse | Where-Object { $_.errors.Count -gt 0 }).Count -ne 0) { throw 'Probe parse errors' }

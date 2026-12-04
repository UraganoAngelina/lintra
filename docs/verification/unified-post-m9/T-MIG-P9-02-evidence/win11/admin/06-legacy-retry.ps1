# Legacy attempt 1 failed in the probe (case-insensitive Sort-Object against an
# ASCII-ordered list). Keep its result, remove only the empty extraction folder it
# created, install the fixed probe and run the task again in the console session.
$ErrorActionPreference = 'Stop'
$q = 'C:\Users\lintra-agent\AppData\Local\LintraQualification\P9-02'
Rename-Item -LiteralPath "$q\legacy-result.json" -NewName 'attempt1-legacy-result.json'
$folder = 'C:\Users\lintra-agent\AppData\Local\LintraLegacy\lintra-ui-0.1.1-rc.1'
$left = @(Get-ChildItem -LiteralPath $folder -Force -Recurse)
if ($left.Count -ne 0) { throw "Extraction folder not empty: $($left.Count) entries" }
Remove-Item -LiteralPath $folder
icacls 'C:\LintraP902\windows_legacy_probe.ps1' /reset /Q | Out-Null
$errors = $null; [System.Management.Automation.Language.Parser]::ParseFile('C:\LintraP902\windows_legacy_probe.ps1', [ref]$null, [ref]$errors) | Out-Null
if ($errors.Count) { throw 'Probe parse errors' }
Start-ScheduledTask -TaskName 'Lintra-P9-02-lintra-agent'
[ordered]@{ probe_sha256 = (Get-FileHash C:\LintraP902\windows_legacy_probe.ps1 -Algorithm SHA256).Hash.ToLowerInvariant(); kept = @(Get-ChildItem -LiteralPath $q -File | Select-Object -ExpandProperty Name); task = "$((Get-ScheduledTask -TaskName 'Lintra-P9-02-lintra-agent').State)" } | ConvertTo-Json

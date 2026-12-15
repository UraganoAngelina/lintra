# Waits for out\__USER__-__STAGE__\result.json and prints it with the transcript.
$ErrorActionPreference = 'Stop'
$folder = 'C:\LintraUREL02\out\__USER__-__STAGE__'
$deadline = [DateTime]::UtcNow.AddMinutes(25)
while (-not (Test-Path -LiteralPath "$folder\result.json") -and [DateTime]::UtcNow -lt $deadline) { Start-Sleep -Seconds 5 }
$log = 'C:\LintraUREL02\out\__USER__-__STAGE__.log'
if (Test-Path -LiteralPath $log) { Get-Content -LiteralPath $log -Raw | Write-Output }
if (-not (Test-Path -LiteralPath "$folder\result.json")) { throw 'No result after 25 minutes' }
Get-Content -LiteralPath "$folder\result.json" -Raw
if (-not ((Get-Content -LiteralPath "$folder\result.json" -Raw | ConvertFrom-Json).passed)) { exit 1 }

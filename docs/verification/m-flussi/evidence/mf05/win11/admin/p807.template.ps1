# P807-04: one-shot task, Interactive and Limited, in the console session of
# __USER__ (already logged on): bench\run-p807.ps1 with the Actions digest.
$ErrorActionPreference = 'Stop'
$arguments = '-NoProfile -ExecutionPolicy Bypass -File C:\LintraMF05\run-p807.ps1 -Digest __DIGEST__'
$principal = New-ScheduledTaskPrincipal -UserId "$env:COMPUTERNAME\__USER__" -LogonType Interactive -RunLevel Limited
Register-ScheduledTask -TaskName 'Lintra-MF05-p807' -Action (New-ScheduledTaskAction -Execute 'powershell.exe' -Argument $arguments) -Principal $principal -Settings (New-ScheduledTaskSettingsSet -ExecutionTimeLimit (New-TimeSpan -Minutes 20)) -Force | Out-Null
Start-ScheduledTask -TaskName 'Lintra-MF05-p807'
$done = 'C:\LintraMF05\out\__USER__-p807\done.txt'
$deadline = [DateTime]::UtcNow.AddMinutes(15)
while (-not (Test-Path -LiteralPath $done) -and [DateTime]::UtcNow -lt $deadline) { Start-Sleep -Seconds 5 }
Unregister-ScheduledTask -TaskName 'Lintra-MF05-p807' -Confirm:$false
if (-not (Test-Path -LiteralPath $done)) { throw 'P807-04 did not finish in 15 minutes' }
Get-Content -Raw 'C:\LintraMF05\out\__USER__-p807\p807-exit.json'
Get-Content -Raw 'C:\LintraMF05\out\__USER__-p807\windows11.json'

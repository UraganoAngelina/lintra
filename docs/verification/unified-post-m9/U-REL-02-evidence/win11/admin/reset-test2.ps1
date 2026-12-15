# Bench only: remove a failed attempt's data of lintra-test2, as SYSTEM (the
# account folders admit only their owner and SYSTEM).
$ErrorActionPreference = 'Stop'
$cmd = "Remove-Item -Recurse -Force -ErrorAction SilentlyContinue 'C:\Users\lintra-test2\AppData\Local\LintraUREL02Key','C:\Users\lintra-test2\AppData\Local\Lintra\archives\*','C:\Users\lintra-test2\AppData\Local\Lintra\backups\*','C:\Users\lintra-test2\Documents\LintraUREL02\*'; Get-ChildItem -Recurse -Force 'C:\Users\lintra-test2\AppData\Local\Lintra\archives','C:\Users\lintra-test2\AppData\Local\Lintra\backups','C:\Users\lintra-test2\Documents\LintraUREL02' | ForEach-Object FullName | Set-Content C:\LintraUREL02\out\reset-left.txt; 'done' | Add-Content C:\LintraUREL02\out\reset-left.txt"
Remove-Item C:\LintraUREL02\out\reset-left.txt -ErrorAction SilentlyContinue
$action = New-ScheduledTaskAction -Execute 'powershell.exe' -Argument "-NoProfile -Command `"$cmd`""
Register-ScheduledTask -TaskName 'Lintra-UREL02-reset' -Action $action -Principal (New-ScheduledTaskPrincipal -UserId 'SYSTEM' -LogonType ServiceAccount -RunLevel Highest) -Force | Out-Null
Start-ScheduledTask -TaskName 'Lintra-UREL02-reset'
$deadline = [DateTime]::UtcNow.AddMinutes(2)
while (-not (Test-Path C:\LintraUREL02\out\reset-left.txt) -and [DateTime]::UtcNow -lt $deadline) { Start-Sleep 1 }
Start-Sleep 1
Unregister-ScheduledTask -TaskName 'Lintra-UREL02-reset' -Confirm:$false
Get-Content C:\LintraUREL02\out\reset-left.txt
Test-Path 'C:\Users\lintra-test2\AppData\Local\LintraUREL02Key'

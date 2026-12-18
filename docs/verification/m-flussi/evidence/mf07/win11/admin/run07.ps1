# Console-session entry of the scheduled task: check07.ps1 in a child process,
# so a throw lands in its log instead of being lost. Results into out\.
param([Parameter(Mandatory = $true)][string]$Expected)
& powershell.exe -NoProfile -ExecutionPolicy Bypass -File 'C:\LintraMF05\check07.ps1' -Expected $Expected *> "C:\LintraMF05\out\$env:USERNAME-check07.log"
exit $LASTEXITCODE

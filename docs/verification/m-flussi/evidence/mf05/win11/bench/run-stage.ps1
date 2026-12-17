# Console-session entry of the scheduled task: the P804-15 probe of
# T-MIG-P8-04 (windows_installer_probe.ps1), then its results into out\.
param([Parameter(Mandatory = $true)][string]$Stage, [string]$Other)
$out = "C:\LintraMF05\out\$env:USERNAME-$Stage"
$log = "$out.log"
if ($Other) { & 'C:\LintraMF05\windows_installer_probe.ps1' -Stage $Stage -Other $Other *> $log }
else { & 'C:\LintraMF05\windows_installer_probe.ps1' -Stage $Stage *> $log }
$code = $LASTEXITCODE
New-Item -ItemType Directory -Force $out | Out-Null
Copy-Item "$env:LOCALAPPDATA\LintraQualification\P8-04\$Stage-*" $out -Force
Copy-Item "$out\$Stage-result.json" "$out\result.json" -Force
exit $code

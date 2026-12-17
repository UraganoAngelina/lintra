# Console-session entry of the scheduled task. First the functional stage
# (stage.ps1, review R1-01) when -Func is given, then the P804-15 probe of
# T-MIG-P8-04 (windows_installer_probe.ps1). The probe writes its synthetic
# resource-budget.json with a BOM (Windows PowerShell 5.1), which the app reads
# as an invalid budget and which would hold every validation: so the
# functional stage always runs before it. Results into out\.
param([Parameter(Mandatory = $true)][string]$Stage, [string]$Other, [ValidateSet('', 'first', 'reopen-update', 'reopen-reinstall', 'other')][string]$Func = '')
$codes = [ordered]@{}
if ($Func) {
    # A child process: a throw in stage.ps1 lands in its log and its exit code
    # instead of ending this script before the probe.
    & powershell.exe -NoProfile -ExecutionPolicy Bypass -File 'C:\LintraMF05\stage.ps1' -Stage $Func *> "C:\LintraMF05\out\$env:USERNAME-func-$Func.log"
    $codes.func = $LASTEXITCODE
}
# -Stage none: the functional stage alone (the reopen after an update, whose
# probe stage runs on its own, and the bench's dry runs).
if ($Stage -eq 'none') { if ($codes.func -ne 0) { exit 1 }; exit 0 }
$out = "C:\LintraMF05\out\$env:USERNAME-$Stage"
$log = "$out.log"
if ($Other) { & 'C:\LintraMF05\windows_installer_probe.ps1' -Stage $Stage -Other $Other *> $log }
else { & 'C:\LintraMF05\windows_installer_probe.ps1' -Stage $Stage *> $log }
$codes.probe = $LASTEXITCODE
New-Item -ItemType Directory -Force $out | Out-Null
Copy-Item "$env:LOCALAPPDATA\LintraQualification\P8-04\$Stage-*" $out -Force
Copy-Item "$out\$Stage-result.json" "$out\result.json" -Force
$codes | ConvertTo-Json | Set-Content "$out\codes.json" -Encoding ascii
if ($codes.Values | Where-Object { $_ -ne 0 }) { exit 1 }
exit 0

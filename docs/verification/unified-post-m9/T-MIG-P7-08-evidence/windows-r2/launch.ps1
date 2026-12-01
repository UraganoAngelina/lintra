# T-MIG-P7-08: run by the interactive task in the console session of lintra-agent.
# Mode: flows (every -Flows scenario, injection included), privacy (-Privacy),
# scale2 (-Scale2 -Flows, 192 DPI desktop), perf (-Perf), selftest (-SelfTest). Output, log and exit code per mode.
# -Only/-Name: a scenario subset (windows_capture.ps1 -Only) under its own output name.
param([Parameter(Mandatory)] [ValidateSet('flows', 'privacy', 'scale2', 'perf', 'selftest')] [string] $Mode, [string] $Only, [string] $Name = $Mode)
$root = 'C:\Users\lintra-agent\LintraQualification\P7-08'
$desk = "$root\src\apps\lintra-desktop"
$exe = "$desk\src-tauri\target\x86_64-pc-windows-msvc\release\lintra-desktop.exe"
$switches = @{ flows = @{}; privacy = @{ Privacy = $true }; scale2 = @{ Scale2 = $true }; perf = @{ Perf = $true }; selftest = @{ SelfTest = $true } }[$Mode]
if ($Only) { $switches.Only = $Only }
Set-Location $desk
# windows_capture.ps1 calls exit only on failure (exit 1): start from 0 so success records 0.
$global:LASTEXITCODE = 0
# An error thrown before the harness's own try (window station, DPI awareness)
# would end this launcher too: record it in the log with exit code 2.
try { & "$desk\tests\windows_capture.ps1" -Exe $exe -Output "$root\evidence\$Name" -Flows "$root\fixtures" @switches *> "$root\evidence\$Name.log" }
catch { $_ | Out-String | Add-Content -LiteralPath "$root\evidence\$Name.log"; $global:LASTEXITCODE = 2 }
Set-Content -LiteralPath "$root\evidence\$Name-exit.txt" -Value $LASTEXITCODE

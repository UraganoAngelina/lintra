# T-MIG-P7-08 review round 1: PresentMon around the -Perf run, elevated (ETW
# needs it). start: a SYSTEM scheduled task runs pm-run.ps1 (a process started
# from ssh ends with the ssh session); stop: ends the named session, PresentMon
# writes the CSV and exits, the task is removed.
param([Parameter(Mandatory)] [ValidateSet('start', 'stop')] [string] $Action)
$root = 'C:\Users\lintra-agent\LintraQualification\P7-08'
if ($Action -eq 'start') {
    schtasks /Create /TN LintraP708PresentMon /RU SYSTEM /RL HIGHEST /SC ONCE /ST 23:59 /F /TR "powershell.exe -NoProfile -ExecutionPolicy Bypass -File $root\pm-run.ps1" | Out-Null
    schtasks /Run /TN LintraP708PresentMon | Out-Null
    Start-Sleep -Seconds 5
    $running = @(Get-Process -Name 'PresentMon-2.6.0-x64' -ErrorAction SilentlyContinue).Count
    "presentmon_running=$running"
} else {
    & "$root\PresentMon-2.6.0-x64.exe" --terminate_existing_session --session_name LintraP708 2>&1 | Out-Null
    $deadline = [DateTime]::UtcNow.AddSeconds(60)
    while (-not (Test-Path "$root\evidence\presentmon-exit.txt") -and [DateTime]::UtcNow -lt $deadline) { Start-Sleep -Seconds 1 }
    schtasks /Delete /TN LintraP708PresentMon /F | Out-Null
    "stopped exit=$(Get-Content "$root\evidence\presentmon-exit.txt" -ErrorAction SilentlyContinue) csv_bytes=$((Get-Item "$root\evidence\presentmon.csv" -ErrorAction SilentlyContinue).Length)"
}

#!/usr/bin/env bash
# T-MIG-P7-08 review round 1: console session, then selftest, privacy and perf (PresentMon) in the VM.
set -u
R='$HOME\LintraQualification\P7-08'
W=~/.cache/lintra-p708/win2/vm-evidence; mkdir -p $W
q() { grep -v "^\*\*"; }
ssh -o BatchMode=yes lintra-win 'New-Item -Path "HKCU:\Console\%%Startup" -Force | Out-Null; Set-ItemProperty -Path "HKCU:\Console\%%Startup" -Name DelegationConsole -Value "{B23D10C0-E52E-411E-9D5B-C09FDF709C7D}"; Set-ItemProperty -Path "HKCU:\Console\%%Startup" -Name DelegationTerminal -Value "{B23D10C0-E52E-411E-9D5B-C09FDF709C7D}"; foreach ($k in @("HKCU:\Software\Microsoft\Windows\CurrentVersion\PushNotifications", "HKCU:\Software\Microsoft\Windows\CurrentVersion\Notifications\Settings")) { if (-not (Test-Path $k)) { New-Item -Path $k | Out-Null } }; Set-ItemProperty -Path "HKCU:\Software\Microsoft\Windows\CurrentVersion\PushNotifications" -Name ToastEnabled -Value 0 -Type DWord; Set-ItemProperty -Path "HKCU:\Software\Microsoft\Windows\CurrentVersion\Notifications\Settings" -Name NOC_GLOBAL_SETTING_TOASTS_ENABLED -Value 0 -Type DWord; Set-ItemProperty "HKCU:\Control Panel\Accessibility\StickyKeys" -Name Flags -Value "506"; "agent settings done"' 2>&1 | q
ssh -o BatchMode=yes lintra-win-admin 'powercfg /change monitor-timeout-ac 0; powercfg /change monitor-timeout-dc 0; Get-ScheduledTask -TaskPath "\Microsoft\Windows\Windows Defender\" | ForEach-Object { Stop-ScheduledTask -InputObject $_ -ErrorAction SilentlyContinue; Disable-ScheduledTask -InputObject $_ -ErrorAction SilentlyContinue | Out-Null }; (Get-ScheduledTask -TaskPath "\Microsoft\Windows\Windows Defender\" | ForEach-Object { $_.TaskName + "=" + $_.State }) -join "; "; powershell -NoProfile -ExecutionPolicy Bypass -File "$HOME\autologon-set.ps1"; shutdown /r /t 5' 2>&1 | q
sleep 60; timeout 1200 bash -c 'until ssh -o ConnectTimeout=5 -o BatchMode=yes lintra-win "quser" 2>/dev/null | grep -qi "console"; do sleep 15; done'; echo logged-on
idle=0; for i in $(seq 1 20); do out=$(ssh -o BatchMode=yes lintra-win-admin 'powershell -NoProfile -ExecutionPolicy Bypass -File "$HOME\load.ps1"' 2>/dev/null | grep -E "TiWorker|MsMpEng|mscorsvw|TrustedInstaller|SearchIndexer|CompatTel" | awk '{s+=$2} END {print s+0}'); echo "$(date +%T) busy=$out"; if [ "${out:-0}" -lt 2 ]; then idle=$((idle+1)); else idle=0; fi; [ $idle -ge 2 ] && break; sleep 60; done
run_mode() {  # mode name
  ssh -o BatchMode=yes lintra-win-admin "schtasks /Create /TN LintraP708$1 /RU lintra-agent /IT /RL LIMITED /SC ONCE /ST 23:59 /F /TR \"powershell.exe -NoProfile -ExecutionPolicy Bypass -File C:\\Users\\lintra-agent\\LintraQualification\\P7-08\\launch.ps1 -Mode $1\"; schtasks /Run /TN LintraP708$1" 2>&1 | q
  timeout 3600 bash -c "until ssh -o ConnectTimeout=5 -o BatchMode=yes lintra-win 'Test-Path \"$R\\evidence\\$1-exit.txt\"' 2>/dev/null | grep -q True; do sleep 15; done"
  sleep 5; for f in $1 $1-exit.txt $1.log; do scp -q -r "lintra-win:LintraQualification/P7-08/evidence/$f" $W/ 2>&1 | q; done
  echo "$1-exit=[$(tr -d '\r\n' < $W/$1-exit.txt)]"
}
run_mode selftest
run_mode privacy
ssh -o BatchMode=yes lintra-win-admin 'powershell -NoProfile -ExecutionPolicy Bypass -File C:\Users\lintra-agent\LintraQualification\P7-08\presentmon.ps1 -Action start' 2>&1 | q
run_mode perf
ssh -o BatchMode=yes lintra-win-admin 'powershell -NoProfile -ExecutionPolicy Bypass -File C:\Users\lintra-agent\LintraQualification\P7-08\presentmon.ps1 -Action stop' 2>&1 | q
scp -q "lintra-win:LintraQualification/P7-08/evidence/presentmon.csv" $W/ 2>&1 | q; ls -la $W/presentmon.csv
for f in manifest.json exit-codes.txt bridge.log contract desktop-fmt.log desktop-clippy.log desktop-build.log core-cli-full-clippy.log; do scp -q -r "lintra-win:LintraQualification/P7-08/evidence/$f" $W/ 2>&1 | q; done
echo CHAIN_DONE

#!/usr/bin/env bash
# M-FLUSSI-07 on the Windows 11 VM, from snapshot LINTRA-M-FLUSSI-05-PRETEST-20261216:
# install the 0.2.1-rc.1 installer of the candidate, then check07.ps1 in the
# lintra-agent console session (budget with BOM, version shown). Revert after,
# whatever stopped the run. Exit 0 only if the check passed, its outputs were
# collected and the VM is verified clean and off (evidence-r07/outcome.out).
# Usage: run-07.sh INSTALLER_DIR SHA256_OF_RC1_INSTALLER
set -uo pipefail
A=/home/alberto/Desktop/LINTRA/m-flussi-evidence/mf07-win11/admin
B=/home/alberto/Desktop/LINTRA/m-flussi-evidence/mf07-win11
I=$1; SHA=$2
V=Windows11-Lintra-Test
SNAP=LINTRA-M-FLUSSI-05-PRETEST-20261216
export MF05_ROUND=r07
cd "$A" || { echo "bench folder $A not available" >&2; exit 1; }
v() { LC_ALL=C virsh -c qemu:///system "$@"; }
log() { echo "[$(date +%T)] $*"; }
up() { for i in $(seq 1 60); do ssh -o BatchMode=yes -o ConnectTimeout=5 lintra-win-admin "echo up" 2>/dev/null | grep -q up && return 0; sleep 10; done; log "VM not reachable"; exit 9; }
run() { python3 vmrun.py lintra-win-admin "$1" "$2" 2>&1 >/dev/null | grep -E "exit=" ; }
must() { out=$(run "$1" "$2"); echo "$out"; echo "$out" | grep -q "exit=0" || { log "STOP at $1"; exit 1; }; }

clean() { # nothing of the qualification is left, by the answers of restore-check.ps1
  out=$(run restore-check restore-check.ps1); echo "$out"; echo "$out" | grep -q "exit=0" && python3 - <<'PY'
import json, sys
left = json.loads(json.load(open("evidence-r07/restore-check.json", encoding="utf-8"))["stdout"])
sys.exit(not left or any(value not in (False, None, "0") for value in left.values()))
PY
}
status=1 collected=1 # 0 once proved
restore() {
  trap - EXIT
  log "revert and power off"
  restored=1 off=1
  v destroy $V >/dev/null 2>&1
  if v snapshot-revert $V $SNAP && v start $V >/dev/null && (up); then
    sleep 60; clean && restored=0
    ssh -o BatchMode=yes lintra-win-admin "shutdown /s /t 0" 2>/dev/null
    for i in $(seq 1 30); do [ "$(v domstate $V)" = "shut off" ] && off=0 && break; sleep 10; done
  fi
  v domstate $V
  log "DONE status=$status collected=$collected restored=$restored off=$off (0 = verified)" | tee evidence-r07/outcome.out
  exit $((status | collected | restored | off))
}

for d in installed out; do [ ! -e "$B/$d" ] || { log "STOP: $B/$d holds an earlier attempt, move it away"; exit 1; }; done
rm -rf evidence-r07 && mkdir evidence-r07 || exit 1
log "MemAvailable $(grep MemAvailable /proc/meminfo)"
v destroy $V >/dev/null 2>&1; v snapshot-revert $V $SNAP || exit 1
trap restore EXIT
v start $V >/dev/null; up; sleep 240
must 00-boot-check-1 boot-check.ps1
run 00-reboot reboot.ps1; sleep 60; up; sleep 180
must 00-boot-check-2 boot-check.ps1
must 00-prepare 00-prepare.ps1
ssh -o BatchMode=yes lintra-win-admin "powershell -NoProfile -Command \"New-Item -ItemType Directory -Force C:\LintraMF05\installers | Out-Null\"" 2>/dev/null
for f in "$B"/deploy/*; do scp -q -o BatchMode=yes "$f" lintra-win-admin:C:/LintraMF05/ 2>/dev/null || { log "copy $f failed"; exit 1; }; done
scp -q -o BatchMode=yes "$I/Lintra_0.2.1-rc.1_x64-setup.exe" lintra-win-admin:C:/LintraMF05/installers/ 2>/dev/null || exit 1
must 02-offline 02-offline.ps1
must 01-acl 01-acl.ps1
must 00-boot-check-3 boot-check.ps1

log "clean install of the candidate 0.2.1-rc.1"
python3 render.py install.template.ps1 r/install-rc1.ps1 SETUP=Lintra_0.2.1-rc.1_x64-setup.exe SHA256="$SHA"
must install-rc1 r/install-rc1.ps1
exe=$B/installed/lintra-desktop-0.2.1-rc.1.exe
mkdir "$B/installed" && scp -q -o BatchMode=yes "lintra-win-admin:C:/Program Files/Lintra/lintra-desktop.exe" "$exe" 2>/dev/null \
  && digest=$(sha256sum <"$exe" | cut -c1-64) && grep -q "installed_exe_sha256.*$digest" evidence-r07/install-rc1.json \
  || { log "STOP: installed executable not collected"; exit 1; }
sha256sum "$exe"

log "lintra-agent: check07"
python3 render.py logon07.template.ps1 r/logon-agent.ps1 USER=lintra-agent EXPECTED=0.2.1-rc.1
run logon-agent r/logon-agent.ps1; sleep 60; up
python3 render.py wait-result.template.ps1 r/wait-agent.ps1 USER=lintra-agent STAGE=check07
out=$(run check07-agent r/wait-agent.ps1); echo "$out"; echo "$out" | grep -q "exit=0" && status=0 || log "check07 failed or without a result"

log "collect the VM outputs"
mkdir "$B/out" && scp -q -r -o BatchMode=yes "lintra-win-admin:C:/LintraMF05/out/*" "$B/out/" 2>/dev/null \
  && [ -s "$B/out/lintra-agent-check07/result.json" ] && [ -s "$B/out/lintra-agent-check07/page.png" ] \
  && collected=0 || log "VM outputs not collected"
ls -R "$B/out" | head -20

#!/usr/bin/env bash
# M-FLUSSI-05 review R1-01: functional qualification of the daafd59 installers
# on the Windows 11 VM, from snapshot LINTRA-M-FLUSSI-05-PRETEST-20261216.
set -uo pipefail
A=/home/alberto/Desktop/LINTRA/m-flussi-evidence/mf05-win11/admin
B=/home/alberto/Desktop/LINTRA/m-flussi-evidence/mf05-win11
I=$B/installers/daafd59/lintra-desktop-installer-daafd59a5b86bb2581b8f7598fdb22d6fcf6d869
V=Windows11-Lintra-Test
export MF05_ROUND=r1
cd "$A" || { echo "bench folder $A not available" >&2; exit 1; }
v() { virsh -c qemu:///system "$@"; }
log() { echo "[$(date +%T)] $*"; }
up() { for i in $(seq 1 60); do ssh -o BatchMode=yes -o ConnectTimeout=5 lintra-win-admin "echo up" 2>/dev/null | grep -q up && return 0; sleep 10; done; log "VM not reachable"; exit 9; }
run() { python3 vmrun.py lintra-win-admin "$1" "$2" 2>&1 >/dev/null | grep -E "exit=" ; }
must() { out=$(run "$1" "$2"); echo "$out"; echo "$out" | grep -q "exit=0" || { log "STOP at $1"; exit 1; }; }
logon() { # user stage other func name
  python3 render.py logon.template.ps1 "r/logon-$5.ps1" USER="$1" STAGE="$2" OTHERARG="$3" FUNCARG="$4"
  run "logon-$5" "r/logon-$5.ps1"; sleep 60; up; }
want=() # files the final collection must bring back
wait_result() { # user folder name
  python3 render.py wait-result.template.ps1 "r/wait-$3.ps1" USER="$1" STAGE="$2"
  must "$3" "r/wait-$3.ps1"; want+=("$1-$2/result.json"); }
state() { python3 render.py state.template.ps1 "r/state-$1.ps1" LABEL="$1"; must "state-$1" "r/state-$1.ps1"; want+=("data-$1.json"); }
install() { # file sha name
  python3 render.py install.template.ps1 "r/install-$3.ps1" SETUP="$1" SHA256="$2"; must "install-$3" "r/install-$3.ps1"; }

for d in installed-r1 out-r1; do [ ! -e "$B/$d" ] || { log "STOP: $B/$d holds an earlier attempt, move it away"; exit 1; }; done
rm -rf evidence-r1 && mkdir evidence-r1 || exit 1
log "MemAvailable $(grep MemAvailable /proc/meminfo)"
v destroy $V >/dev/null 2>&1; v snapshot-revert $V LINTRA-M-FLUSSI-05-PRETEST-20261216 || exit 1
v start $V >/dev/null; up; sleep 240
must 00-boot-check-1 boot-check.ps1
run 00-reboot reboot.ps1; sleep 60; up; sleep 180
must 00-boot-check-2 boot-check.ps1
must 00-prepare 00-prepare.ps1
ssh -o BatchMode=yes lintra-win-admin "powershell -NoProfile -Command \"New-Item -ItemType Directory -Force C:\LintraMF05\installers | Out-Null\"" 2>/dev/null
for f in "$B"/deploy/*; do scp -q -o BatchMode=yes "$f" lintra-win-admin:C:/LintraMF05/ 2>/dev/null || { log "copy $f failed"; exit 1; }; done
scp -q -r -o BatchMode=yes "$B/bench/fixtures" lintra-win-admin:C:/LintraMF05/ 2>/dev/null || exit 1
scp -q -o BatchMode=yes "$I/Lintra_0.2.0_x64-setup.exe" lintra-win-admin:C:/LintraMF05/installers/Lintra_0.2.0_x64-setup-daafd59.exe 2>/dev/null || exit 1
scp -q -o BatchMode=yes "$I/Lintra_0.2.1-rc.1_x64-setup.exe" lintra-win-admin:C:/LintraMF05/installers/Lintra_0.2.1-rc.1_x64-setup-daafd59.exe 2>/dev/null || exit 1
must 02-offline 02-offline.ps1
must 01-acl 01-acl.ps1
must 00-boot-check-3 boot-check.ps1

log "clean install of the candidate 0.2.0"
install Lintra_0.2.0_x64-setup-daafd59.exe 73a28b8316795d3fcaabb694f30b9cf41f590fbfd9d3a2b9c7d60e2cc817bbe0 020-daafd59
exe="$B/installed-r1/lintra-desktop-0.2.0-daafd59.exe"
mkdir "$B/installed-r1" && scp -q -o BatchMode=yes "lintra-win-admin:C:/Program Files/Lintra/lintra-desktop.exe" "$exe" 2>/dev/null \
  && digest=$(sha256sum <"$exe" | cut -c1-64) && grep -q "installed_exe_sha256.*$digest" evidence-r1/install-020-daafd59.json \
  || { log "STOP: installed executable not collected"; exit 1; }
sha256sum "$exe"
must 00-boot-check-4 boot-check.ps1
state s0

log "agent: functional first"
logon lintra-agent none "" "-Func first" agent-first
wait_result lintra-agent func-first func-agent-first
log "test2: other-account catalog, then P804-15 install"
logon lintra-test2 install "" "-Func other" test2-install
wait_result lintra-test2 func-other func-test2-other
wait_result lintra-test2 install p804-test2-install
state s1

log "update to the candidate 0.2.1-rc.1"
install Lintra_0.2.1-rc.1_x64-setup-daafd59.exe 48322d252b600283725ecb9dfebe2a04c85660bec4b05de79cb508863712a14c 021rc1-daafd59
state s2
logon lintra-agent none "" "-Func reopen-update" agent-reopen-update
wait_result lintra-agent func-reopen-update func-agent-reopen-update
logon lintra-test2 update "" "" test2-update
wait_result lintra-test2 update p804-test2-update
state s3

log "uninstall, reinstall the candidate 0.2.0"
must uninstall-021 uninstall.ps1
state s4
install Lintra_0.2.0_x64-setup-daafd59.exe 73a28b8316795d3fcaabb694f30b9cf41f590fbfd9d3a2b9c7d60e2cc817bbe0 020-daafd59-reinstall
state s5
logon lintra-agent none "" "-Func reopen-reinstall" agent-reopen-reinstall
wait_result lintra-agent func-reopen-reinstall func-agent-reopen-reinstall
logon lintra-test2 reinstall "" "" test2-reinstall
wait_result lintra-test2 reinstall p804-test2-reinstall
state s6

log "collect the VM outputs"
mkdir "$B/out-r1" && scp -q -r -o BatchMode=yes "lintra-win-admin:C:/LintraMF05/out/*" "$B/out-r1/" 2>/dev/null || { log "STOP: VM outputs not copied"; exit 1; }
for f in "${want[@]}"; do [ -s "$B/out-r1/$f" ] || { log "STOP: $f not collected"; exit 1; }; done
ls "$B/out-r1" | head -40
log "DONE"

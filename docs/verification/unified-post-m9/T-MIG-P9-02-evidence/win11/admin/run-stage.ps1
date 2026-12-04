# Console-session entry of the scheduled task: the installer probe of -Stage,
# then, with -Legacy, the legacy rollback probe. The probes run no native
# command and end with `exit 1` only on failure, so on success $LASTEXITCODE
# stays $null: test its value, not `-ne 0`.
param([string]$Stage, [switch]$Legacy)
if ($Stage) {
  & 'C:\LintraP902\windows_installer_probe.ps1' -Stage $Stage
  if ($LASTEXITCODE) { exit $LASTEXITCODE }
}
if ($Legacy) {
  & 'C:\LintraP902\windows_legacy_probe.ps1' -Archive 'C:\LintraP902\lintra-ui-0.1.1-rc.1-x86_64-pc-windows-msvc.zip' -ArchiveSha256 'ac265cc3d84781e81054d1a8014238de7dfb03d8fed78c2285cd69ed285e6ebf'
  if ($LASTEXITCODE) { exit $LASTEXITCODE }
}

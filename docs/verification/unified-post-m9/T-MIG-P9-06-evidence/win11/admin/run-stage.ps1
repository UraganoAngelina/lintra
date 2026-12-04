# Console-session entry of the scheduled task: the installer probe of -Stage.
# The probe runs no native command and ends with `exit 1` only on failure, so
# on success $LASTEXITCODE stays $null: test its value, not `-ne 0`.
param([Parameter(Mandatory = $true)][string]$Stage)
& 'C:\LintraP906\windows_installer_probe.ps1' -Stage $Stage
if ($LASTEXITCODE) { exit $LASTEXITCODE }

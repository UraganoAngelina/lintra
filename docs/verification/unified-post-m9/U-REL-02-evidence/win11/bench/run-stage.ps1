# Console-session entry of the scheduled task: stage.ps1 with its transcript.
param([Parameter(Mandatory = $true)][string]$Stage)
$log = "C:\LintraUREL02\out\$env:USERNAME-$Stage.log"
& 'C:\LintraUREL02\stage.ps1' -Stage $Stage *> $log
exit $LASTEXITCODE

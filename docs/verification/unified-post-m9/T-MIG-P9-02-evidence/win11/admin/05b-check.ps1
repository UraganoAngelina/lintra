# Read only: wrapper, task arguments and state, legacy result if present.
$t = Get-ScheduledTask -TaskName 'Lintra-P9-02-lintra-agent'
$r = 'C:\Users\lintra-agent\AppData\Local\LintraQualification\P9-02\legacy-result.json'
[ordered]@{ wrapper_sha256 = (Get-FileHash C:\LintraP902\run-stage.ps1 -Algorithm SHA256).Hash.ToLowerInvariant(); arguments = $t.Actions[0].Arguments; state = "$($t.State)"
  last = (Get-ScheduledTaskInfo -TaskName $t.TaskName | Select-Object LastRunTime, LastTaskResult); legacy_result = Test-Path $r } | ConvertTo-Json

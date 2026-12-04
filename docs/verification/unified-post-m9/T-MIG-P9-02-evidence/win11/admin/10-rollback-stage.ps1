# Rollback stage in the logged-on console session of lintra-agent: the installer
# probe of stage rollback against the reinstalled older version.
$ErrorActionPreference = 'Stop'
$task = Get-ScheduledTask -TaskName 'Lintra-P9-02-lintra-agent'
$task.Actions[0].Arguments = '-NoProfile -ExecutionPolicy Bypass -File C:\LintraP902\run-stage.ps1 -Stage rollback'
Set-ScheduledTask -TaskName $task.TaskName -Action $task.Actions[0] | Out-Null
Start-ScheduledTask -TaskName $task.TaskName
[ordered]@{ arguments = (Get-ScheduledTask -TaskName $task.TaskName).Actions[0].Arguments; state = "$((Get-ScheduledTask -TaskName $task.TaskName).State)" } | ConvertTo-Json

# Runs stage __STAGE__ in the already logged-on console session of lintra-agent
# (Interactive, Limited) by changing and starting the existing AtLogOn task.
$ErrorActionPreference = 'Stop'
$task = Get-ScheduledTask -TaskName 'Lintra-P9-06-lintra-agent'
$task.Actions[0].Arguments = '-NoProfile -ExecutionPolicy Bypass -File C:\LintraP906\run-stage.ps1 -Stage __STAGE__'
Set-ScheduledTask -TaskName $task.TaskName -Action $task.Actions[0] | Out-Null
Start-ScheduledTask -TaskName $task.TaskName
[ordered]@{ arguments = (Get-ScheduledTask -TaskName $task.TaskName).Actions[0].Arguments; state = "$((Get-ScheduledTask -TaskName $task.TaskName).State)" } | ConvertTo-Json

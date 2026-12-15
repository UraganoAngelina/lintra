# Runs stage __STAGE__ in the console session __USER__ is already logged on to
# (Interactive, Limited) by changing and starting its AtLogOn task.
$ErrorActionPreference = 'Stop'
$task = Get-ScheduledTask -TaskName 'Lintra-UREL02-__USER__'
$task.Actions[0].Arguments = '-NoProfile -ExecutionPolicy Bypass -File C:\LintraUREL02\run-stage.ps1 -Stage __STAGE__'
Set-ScheduledTask -TaskName $task.TaskName -Action $task.Actions[0] | Out-Null
Start-ScheduledTask -TaskName $task.TaskName
[ordered]@{ arguments = (Get-ScheduledTask -TaskName $task.TaskName).Actions[0].Arguments; state = "$((Get-ScheduledTask -TaskName $task.TaskName).State)" } | ConvertTo-Json

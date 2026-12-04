# The install stage passed but run-stage.ps1 v1 skipped the legacy probe ($LASTEXITCODE
# was $null). Replace the wrapper, point the task at the legacy probe only and start it
# in the logged-on console session of lintra-agent.
$ErrorActionPreference = 'Stop'
icacls 'C:\LintraP902\run-stage.ps1' /reset /Q | Out-Null
$errors = $null; [System.Management.Automation.Language.Parser]::ParseFile('C:\LintraP902\run-stage.ps1', [ref]$null, [ref]$errors) | Out-Null
if ($errors.Count) { throw 'run-stage.ps1 parse errors' }
$task = Get-ScheduledTask -TaskName 'Lintra-P9-02-lintra-agent'
$task.Actions[0].Arguments = '-NoProfile -ExecutionPolicy Bypass -File C:\LintraP902\run-stage.ps1 -Legacy'
Set-ScheduledTask -TaskName $task.TaskName -Action $task.Actions[0] | Out-Null
Start-ScheduledTask -TaskName $task.TaskName
[ordered]@{ wrapper_sha256 = (Get-FileHash C:\LintraP902\run-stage.ps1 -Algorithm SHA256).Hash.ToLowerInvariant(); arguments = (Get-ScheduledTask -TaskName $task.TaskName).Actions[0].Arguments; console = (query user 2>&1 | Out-String).Trim() } | ConvertTo-Json

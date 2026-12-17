# Autologon of __USER__ (random password, never printed, kept by Autologon as an
# LSA secret) and an AtLogOn task, Interactive and Limited, running stage
# __STAGE__; then restart. Undone by the snapshot revert.
$ErrorActionPreference = 'Stop'; $ProgressPreference = 'SilentlyContinue'
Add-Type -AssemblyName System.Web
$user = '__USER__'
$password = [System.Web.Security.Membership]::GeneratePassword(32, 6)
Set-LocalUser -Name $user -Password (ConvertTo-SecureString $password -AsPlainText -Force)
& 'C:\LintraMF05Admin\Autologon64.exe' $user $env:COMPUTERNAME $password /accepteula | Out-Null
$password = $null
Get-ScheduledTask -TaskName 'Lintra-MF05-*' -ErrorAction SilentlyContinue | Unregister-ScheduledTask -Confirm:$false
$arguments = '-NoProfile -ExecutionPolicy Bypass -File C:\LintraMF05\run-stage.ps1 -Stage __STAGE__ __OTHERARG__ __FUNCARG__'
$action = New-ScheduledTaskAction -Execute 'powershell.exe' -Argument $arguments
$trigger = New-ScheduledTaskTrigger -AtLogOn -User "$env:COMPUTERNAME\$user"
$principal = New-ScheduledTaskPrincipal -UserId "$env:COMPUTERNAME\$user" -LogonType Interactive -RunLevel Limited
$settings = New-ScheduledTaskSettingsSet -ExecutionTimeLimit (New-TimeSpan -Minutes 60)
Register-ScheduledTask -TaskName "Lintra-MF05-$user" -Action $action -Trigger $trigger -Principal $principal -Settings $settings | Out-Null
$w = Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon'
[ordered]@{ autologon_user = $w.DefaultUserName; auto = $w.AutoAdminLogon; plaintext_password = [bool]$w.DefaultPassword; arguments = $arguments } | ConvertTo-Json
if ($w.DefaultPassword) { throw 'Plaintext Winlogon password present' }
Restart-Computer -Force

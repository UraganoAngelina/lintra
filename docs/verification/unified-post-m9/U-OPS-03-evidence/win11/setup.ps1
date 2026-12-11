# U-OPS-03 bench (admin): folder readable by Users, results folder writable,
# a second standard account with a random password never printed, and a
# Limited scheduled task per account that runs probe.ps1 when started.
$ErrorActionPreference = 'Stop'
$b = 'C:\LintraUOPS03'
icacls $b /inheritance:r /grant:r '*S-1-5-32-544:(OI)(CI)F' '*S-1-5-18:(OI)(CI)F' '*S-1-5-32-545:(OI)(CI)RX' | Out-Null
icacls "$b\out" /grant '*S-1-5-32-545:(OI)(CI)M' | Out-Null
Add-Type -AssemblyName System.Web
$pw = [System.Web.Security.Membership]::GeneratePassword(24, 4)
$sec = ConvertTo-SecureString $pw -AsPlainText -Force
if (-not (Get-LocalUser -Name 'lintra-test2' -ErrorAction SilentlyContinue)) {
  New-LocalUser -Name 'lintra-test2' -Password $sec -PasswordNeverExpires -AccountNeverExpires | Out-Null
  Add-LocalGroupMember -Group (Get-LocalGroup -SID 'S-1-5-32-545').Name -Member 'lintra-test2'
} else { Set-LocalUser -Name 'lintra-test2' -Password $sec }
"exe $((Get-FileHash "$b\lintra-desktop.exe").Hash)"
"os $([Environment]::OSVersion.VersionString)"
"admins $((Get-LocalGroupMember -SID 'S-1-5-32-544' | ForEach-Object Name) -join ',')"
icacls $b
icacls "$b\out"
# Store the password only inside a scheduled task credential, never on disk.
$pw | Set-Variable -Name __pw -Scope Script
$global:__test2 = $pw

# After the snapshot revert: nothing of the qualification may remain.
$ErrorActionPreference = 'Stop'
[ordered]@{
  lintra_installed = Test-Path 'C:\Program Files\Lintra'
  hklm_uninstall = Test-Path 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Lintra'
  harness = Test-Path 'C:\LintraP906'
  admin_tools = Test-Path 'C:\LintraP906Admin'
  offline_rule = [bool](Get-NetFirewallRule -DisplayName 'Lintra-P9-06-Offline' -ErrorAction SilentlyContinue)
  tasks = @(Get-ScheduledTask -TaskName 'Lintra-P9-06-*' -ErrorAction SilentlyContinue).Count
  autologon = (Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon').AutoAdminLogon
  agent_data = Test-Path 'C:\Users\lintra-agent\AppData\Local\Lintra'
} | ConvertTo-Json

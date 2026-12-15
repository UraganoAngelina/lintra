# After the snapshot revert: nothing of the qualification may remain.
$ErrorActionPreference = 'Stop'
[ordered]@{
  lintra_installed = Test-Path 'C:\Program Files\Lintra'
  hklm_uninstall = Test-Path 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Lintra'
  bench = Test-Path 'C:\LintraUREL02'
  admin_tools = Test-Path 'C:\LintraUREL02Admin'
  offline_rule = [bool](Get-NetFirewallRule -DisplayName 'Lintra-UREL02-Offline' -ErrorAction SilentlyContinue)
  tasks = @(Get-ScheduledTask -TaskName 'Lintra-UREL02-*' -ErrorAction SilentlyContinue).Count
  autologon = (Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon').AutoAdminLogon
  lintra_test2 = [bool](Get-LocalUser -Name 'lintra-test2' -ErrorAction SilentlyContinue)
  agent_data = Test-Path 'C:\Users\lintra-agent\AppData\Local\Lintra'
} | ConvertTo-Json

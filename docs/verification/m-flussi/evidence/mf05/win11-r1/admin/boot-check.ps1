# Boot time and pending-servicing flags: a servicing reboot in the middle of an
# install leaves a truncated executable (seen in the dry run, 17/12).
[ordered]@{
    last_boot = (Get-CimInstance Win32_OperatingSystem).LastBootUpTime.ToString('o')
    cbs_reboot_pending = Test-Path 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Component Based Servicing\RebootPending'
    wu_reboot_required = Test-Path 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\WindowsUpdate\Auto Update\RebootRequired'
    pending_file_renames = [bool](Get-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager' -Name PendingFileRenameOperations -ErrorAction SilentlyContinue)
    trustedinstaller = (Get-Service TrustedInstaller).Status.ToString()
} | ConvertTo-Json

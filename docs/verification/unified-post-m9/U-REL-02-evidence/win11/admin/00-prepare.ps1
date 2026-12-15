# U-REL-02 preparation (administrator, VM only; undone by the snapshot revert).
# Records that the machine is clean: no Lintra, no Lintra data in either account.
$ErrorActionPreference = 'Stop'
New-Item -ItemType Directory -Force 'C:\LintraUREL02', 'C:\LintraUREL02Admin' | Out-Null
$exe = 'C:\LintraUREL02Admin\Autologon64.exe'
if (-not (Test-Path $exe)) { Invoke-WebRequest -UseBasicParsing -Uri 'https://live.sysinternals.com/Autologon64.exe' -OutFile $exe }
$sig = Get-AuthenticodeSignature -LiteralPath $exe
if ($sig.Status -ne 'Valid' -or $sig.SignerCertificate.Subject -notmatch 'O=Microsoft Corporation') { throw "Autologon signature $($sig.Status)" }
powercfg /change monitor-timeout-ac 0
powercfg /change standby-timeout-ac 0
# Second standard account, only in Users (random password, never printed).
Add-Type -AssemblyName System.Web
if (-not (Get-LocalUser -Name 'lintra-test2' -ErrorAction SilentlyContinue)) {
    $password = ConvertTo-SecureString ([System.Web.Security.Membership]::GeneratePassword(32, 6)) -AsPlainText -Force
    New-LocalUser -Name 'lintra-test2' -Password $password -PasswordNeverExpires -AccountNeverExpires | Out-Null
    Add-LocalGroupMember -SID 'S-1-5-32-545' -Member 'lintra-test2'
}
# First-logon privacy page off, so the console shows the desktop (P8-04).
New-Item -Path 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\OOBE' -Force | Out-Null
Set-ItemProperty -Path 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\OOBE' -Name DisablePrivacyExperience -Value 1 -Type DWord
$admins = @(Get-LocalGroupMember -Group (Get-LocalGroup -SID 'S-1-5-32-544') | ForEach-Object { $_.Name })
[ordered]@{
  autologon = [ordered]@{ status = "$($sig.Status)"; signer = $sig.SignerCertificate.Subject; sha256 = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash.ToLowerInvariant() }
  standard_accounts = [ordered]@{ lintra_agent_admin = [bool]($admins -match '\\lintra-agent$'); lintra_test2_admin = [bool]($admins -match '\\lintra-test2$') }
  clean = [ordered]@{
    program_files = Test-Path 'C:\Program Files\Lintra'
    hklm_uninstall = Test-Path 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Lintra'
    agent_data = Test-Path 'C:\Users\lintra-agent\AppData\Local\Lintra'
    test2_profile = Test-Path 'C:\Users\lintra-test2'
  }
  os = (Get-CimInstance Win32_OperatingSystem | Select-Object Caption, BuildNumber)
} | ConvertTo-Json -Depth 4

# T-MIG-P9-06 preparation (administrator, VM only; undone by the snapshot revert).
$ErrorActionPreference = 'Stop'
New-Item -ItemType Directory -Force 'C:\LintraP906', 'C:\LintraP906Admin' | Out-Null
$exe = 'C:\LintraP906Admin\Autologon64.exe'
if (-not (Test-Path $exe)) { Invoke-WebRequest -UseBasicParsing -Uri 'https://live.sysinternals.com/Autologon64.exe' -OutFile $exe }
$sig = Get-AuthenticodeSignature -LiteralPath $exe
if ($sig.Status -ne 'Valid' -or $sig.SignerCertificate.Subject -notmatch 'O=Microsoft Corporation') { throw "Autologon signature $($sig.Status)" }
# The capture needs a lit display (P7-09).
powercfg /change monitor-timeout-ac 0
powercfg /change standby-timeout-ac 0
$admins = @(Get-LocalGroupMember -Group (Get-LocalGroup -SID 'S-1-5-32-544') | ForEach-Object { $_.Name })
[ordered]@{
  autologon = [ordered]@{ status = "$($sig.Status)"; signer = $sig.SignerCertificate.Subject; sha256 = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash.ToLowerInvariant() }
  lintra_agent_admin = [bool]($admins -match '\\lintra-agent$')
  lintra_installed = Test-Path 'C:\Program Files\Lintra'
  agent_data = Test-Path 'C:\Users\lintra-agent\AppData\Local\Lintra'
  os = (Get-CimInstance Win32_OperatingSystem | Select-Object Caption, BuildNumber)
} | ConvertTo-Json -Depth 4

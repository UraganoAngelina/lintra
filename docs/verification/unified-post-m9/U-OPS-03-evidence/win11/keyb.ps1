# U-OPS-03 (admin): if lintra-test2's profile exists, authorize the same
# public key as lintra-agent for it (owner, SYSTEM and Administrators only).
$ErrorActionPreference = 'Stop'
$sid = (Get-LocalUser lintra-test2).SID.Value
$prof = (Get-CimInstance Win32_UserProfile | Where-Object SID -eq $sid).LocalPath
"profile $prof"
if (-not $prof) { exit 2 }
$ssh = Join-Path $prof '.ssh'
New-Item -ItemType Directory -Force $ssh | Out-Null
Copy-Item 'C:\LintraUOPS03\b.pub' (Join-Path $ssh 'authorized_keys') -Force
icacls (Join-Path $ssh 'authorized_keys') /inheritance:r /grant:r "*${sid}:F" '*S-1-5-18:F' '*S-1-5-32-544:F' | Out-Null
icacls (Join-Path $ssh 'authorized_keys') /setowner "lintra-test2" | Out-Null
"ok"

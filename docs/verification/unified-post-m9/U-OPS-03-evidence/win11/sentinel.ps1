# U-OPS-03: sentinel in the account's archives (write) or its hash (check).
param([switch]$Write)
$d = Join-Path $env:LOCALAPPDATA 'Lintra\archives\sentinel'
$f = Join-Path $d 'synthetic.txt'
if ($Write) { New-Item -ItemType Directory -Force $d | Out-Null; Set-Content -NoNewline -Path $f -Value 'U-OPS-03-synthetic' }
"sentinel $((Get-FileHash $f).Hash)"
"stray C:\Lintra exists: $(Test-Path 'C:\Lintra')"
"running lintra-desktop: $(@(Get-Process lintra-desktop -ErrorAction SilentlyContinue).Count)"
$j = Get-Content 'C:\LintraUOPS03\out\lintra-agent-widened.json' -ErrorAction SilentlyContinue | ConvertFrom-Json
if ($j) { "widened launch $($j.launch | ConvertTo-Json -Compress)"; $j.spool.rules; "archives: $($j.archives.entries -join ',')" }

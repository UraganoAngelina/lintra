# Direct downgrade attempt: the rc.3 installer run silently over the installed rc.4.
# allowDowngrades is false, so the installed version and executable must not change.
# A hang (a dialog in silent mode) is killed after 5 minutes and recorded.
$ErrorActionPreference = 'Stop'; $ProgressPreference = 'SilentlyContinue'
$setup = 'C:\LintraP902\Lintra_0.1.1-rc.3_x64-setup.exe'
$expected = '7bcead8ba2c1477e892cd802b898fdb8667299970bb20ae0d2d92ea1b720ec63'
if ((Get-FileHash -LiteralPath $setup -Algorithm SHA256).Hash.ToLowerInvariant() -ne $expected) { throw 'rc.3 installer hash differs from the CI receipt' }
$key = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Lintra'
$exe = 'C:\Program Files\Lintra\lintra-desktop.exe'
function State { [ordered]@{ version = (Get-ItemProperty $key -ErrorAction SilentlyContinue).DisplayVersion; exe_sha256 = if (Test-Path $exe) { (Get-FileHash $exe -Algorithm SHA256).Hash.ToLowerInvariant() } else { $null } } }
$before = State
$process = Start-Process -FilePath $setup -ArgumentList '/S' -PassThru
$null = $process.Handle
$hung = -not $process.WaitForExit(300000)
if ($hung) { Stop-Process -Id $process.Id -Force; Get-Process | Where-Object { $_.Path -like '*Lintra*setup*' } | Stop-Process -Force -ErrorAction SilentlyContinue }
Start-Sleep -Seconds 5
$after = State
$result = [ordered]@{ installer = $setup; exit_code = if ($hung) { $null } else { $process.ExitCode }; hung = $hung; before = $before; after = $after
  unchanged = (($after | ConvertTo-Json) -ceq ($before | ConvertTo-Json)) }
$result | ConvertTo-Json -Depth 4
if ($before.version -ne '0.1.1-rc.4' -or $before.exe_sha256 -ne '4238b7776603be7dc78f4c0dea663bd9116d80b69b0d2930d31a591ab16faafc') { throw 'rc.4 was not the installed version' }
if (-not $result.unchanged) { throw 'The downgrade changed the installation' }

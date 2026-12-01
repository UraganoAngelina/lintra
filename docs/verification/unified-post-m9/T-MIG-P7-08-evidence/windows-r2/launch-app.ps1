# One-off: the product binary for 15 s in the console session, then closed.
$exe = 'C:\Users\lintra-agent\LintraQualification\P7-08\src\apps\lintra-desktop\src-tauri\target\x86_64-pc-windows-msvc\release\lintra-desktop.exe'
$p = Start-Process -FilePath $exe -PassThru; Start-Sleep -Seconds 15; $p.CloseMainWindow() | Out-Null; if (-not $p.WaitForExit(10000)) { Stop-Process -Id $p.Id -Force }

# Silent uninstall by the administrator; the launcher returns before the copy in
# TEMP finishes, so wait for the executable and the HKLM entry to go.
$ErrorActionPreference = 'Stop'
$key = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Lintra'
$uninstaller = 'C:\Program Files\Lintra\uninstall.exe'
$process = Start-Process -FilePath $uninstaller -ArgumentList '/S' -PassThru -Wait
$deadline = [DateTime]::UtcNow.AddMinutes(5)
while (((Test-Path -LiteralPath 'C:\Program Files\Lintra\lintra-desktop.exe') -or (Test-Path -LiteralPath $key)) -and [DateTime]::UtcNow -lt $deadline) { Start-Sleep -Seconds 1 }
[ordered]@{
    launcher_exit = $process.ExitCode
    exe_removed = -not (Test-Path -LiteralPath 'C:\Program Files\Lintra\lintra-desktop.exe')
    install_dir_exists = Test-Path -LiteralPath 'C:\Program Files\Lintra'
    hklm_removed = -not (Test-Path -LiteralPath $key)
    start_menu = @(Get-ChildItem 'C:\ProgramData\Microsoft\Windows\Start Menu\Programs' -Recurse -Filter 'Lintra*.lnk' -ErrorAction SilentlyContinue | Select-Object -ExpandProperty FullName)
    public_desktop = @(Get-ChildItem 'C:\Users\Public\Desktop' -Filter 'Lintra*.lnk' -ErrorAction SilentlyContinue | Select-Object -ExpandProperty FullName)
} | ConvertTo-Json
if ($process.ExitCode -ne 0 -or (Test-Path -LiteralPath $key) -or (Test-Path -LiteralPath 'C:\Program Files\Lintra\lintra-desktop.exe')) { throw 'Uninstall incomplete' }

# Silent perMachine install of __SETUP__ by the administrator, Internet blocked.
# The hash is the one of the CI receipt; samples the processes it starts.
$ErrorActionPreference = 'Stop'; $ProgressPreference = 'SilentlyContinue'
$setup = 'C:\LintraUREL02\installers\__SETUP__'
$expected = '__SHA256__'
$actual = (Get-FileHash -LiteralPath $setup -Algorithm SHA256).Hash.ToLowerInvariant()
if ($actual -ne $expected) { throw "Installer hash $actual differs from the CI receipt" }
$process = Start-Process -FilePath $setup -ArgumentList '/S' -PassThru
$null = $process.Handle
$seen = @{}
$deadline = [DateTime]::UtcNow.AddMinutes(20)
while (-not $process.HasExited -and [DateTime]::UtcNow -lt $deadline) {
    Get-CimInstance Win32_Process | Where-Object { $_.Name -match 'WebView2|EdgeUpdate|setup|Lintra' } | ForEach-Object {
        $seen["$($_.Name)|$($_.CommandLine)"] = [ordered]@{ name = $_.Name; command_line = $_.CommandLine }
    }
    Start-Sleep -Milliseconds 500
    $process.Refresh()
}
if (-not $process.HasExited) { throw 'Installer still running after 20 minutes' }
$exe = 'C:\Program Files\Lintra\lintra-desktop.exe'
[ordered]@{
    installer = '__SETUP__'; sha256 = $actual; exit_code = $process.ExitCode; processes = @($seen.Values)
    installed_exe_sha256 = if (Test-Path -LiteralPath $exe) { (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash.ToLowerInvariant() } else { $null }
    hklm_version = (Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Lintra' -ErrorAction SilentlyContinue).DisplayVersion
} | ConvertTo-Json -Depth 4
if ($process.ExitCode -ne 0) { throw "Installer exit $($process.ExitCode)" }

# Silent perMachine install of Lintra_0.1.1-rc.3_x64-setup.exe by the administrator, Internet blocked.
# Samples the processes it starts, to record how WebView2 is provisioned.
$ErrorActionPreference = 'Stop'; $ProgressPreference = 'SilentlyContinue'
$setup = 'C:\LintraP902\Lintra_0.1.1-rc.3_x64-setup.exe'
$expected = '7bcead8ba2c1477e892cd802b898fdb8667299970bb20ae0d2d92ea1b720ec63'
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
[ordered]@{ installer = $setup; sha256 = $actual; exit_code = $process.ExitCode; processes = @($seen.Values) } | ConvertTo-Json -Depth 4
if ($process.ExitCode -ne 0) { throw "Installer exit $($process.ExitCode)" }

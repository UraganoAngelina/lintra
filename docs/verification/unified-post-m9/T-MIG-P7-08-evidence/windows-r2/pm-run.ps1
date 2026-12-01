# Run by the SYSTEM task LintraP708PresentMon: PresentMon until its session is
# terminated (presentmon.ps1 stop). Outlives the ssh session that starts it.
$root = 'C:\Users\lintra-agent\LintraQualification\P7-08'
& "$root\PresentMon-2.6.0-x64.exe" --process_name msedgewebview2.exe --process_name lintra-desktop.exe --output_file "$root\evidence\presentmon.csv" --date_time --no_console_stats --session_name LintraP708 --stop_existing_session *> "$root\evidence\presentmon.log"
Set-Content -LiteralPath "$root\evidence\presentmon-exit.txt" -Value $LASTEXITCODE

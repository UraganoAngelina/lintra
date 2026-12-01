# One-off probe: every process that presents during 25 s (no filter).
$root = 'C:\Users\lintra-agent\LintraQualification\P7-08'
& "$root\PresentMon-2.6.0-x64.exe" --timed 25 --terminate_after_timed --output_file "$root\evidence\presentmon-probe.csv" --date_time --no_console_stats --session_name LintraP708Probe --stop_existing_session *> "$root\evidence\presentmon-probe.log"

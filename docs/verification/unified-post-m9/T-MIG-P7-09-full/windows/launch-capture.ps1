# Run by the interactive task in the console session of lintra-agent.
$root = 'C:\Users\lintra-agent\LintraQualification\P7-09'
$desk = "$root\src\apps\lintra-desktop"
$exe = "$desk\src-tauri\target\x86_64-pc-windows-msvc\release\lintra-desktop.exe"
Set-Location $desk
# windows_capture.ps1 calls exit only on failure (exit 1): start from 0 so success records 0, not an empty file.
$global:LASTEXITCODE = 0
& "$desk\tests\windows_capture.ps1" -Exe $exe -Output "$root\evidence\capture" -Flows "$root\fixtures" -Only 'full-,results-full-' *> "$root\evidence\capture.log"
Set-Content -LiteralPath "$root\evidence\capture-exit.txt" -Value $LASTEXITCODE

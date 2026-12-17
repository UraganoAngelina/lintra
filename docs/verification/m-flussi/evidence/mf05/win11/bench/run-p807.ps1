# P807-04 in the console session of a standard account (task /IT): the
# T-MIG-P8-07 smoke of the Actions zip, then its two rework negatives
# (a digest of all zeros refused before extraction; -InjectDialogFailure
# leaves no process or folder). Exit codes into out\p807-exit.json.
param([Parameter(Mandatory = $true)][string]$Digest)
$zip = Get-ChildItem 'C:\LintraMF05\installers' -Filter 'lintra-desktop-windows-*.zip' | Select-Object -First 1
$out = "C:\LintraMF05\out\$env:USERNAME-p807"
New-Item -ItemType Directory -Force $out | Out-Null
$smoke = 'C:\LintraMF05\extracted_smoke.ps1'
$codes = [ordered]@{}
& powershell -NoProfile -ExecutionPolicy Bypass -File $smoke -Zip $zip.FullName -ExpectedSha256 "sha256:$Digest" -Output "$out\windows11.json" *> "$out\windows11.log"
$codes.positive = $LASTEXITCODE
& powershell -NoProfile -ExecutionPolicy Bypass -File $smoke -Zip $zip.FullName -ExpectedSha256 ('sha256:' + ('0' * 64)) -Output "$out\wrong-digest.json" *> "$out\wrong-digest.log"
$codes.wrong_digest = $LASTEXITCODE
& powershell -NoProfile -ExecutionPolicy Bypass -File $smoke -Zip $zip.FullName -ExpectedSha256 "sha256:$Digest" -Output "$out\inject.json" -InjectDialogFailure *> "$out\inject.log"
$codes.inject_dialog_failure = $LASTEXITCODE
Start-Sleep -Seconds 3
$codes.lintra_processes_after = @(Get-Process -Name 'lintra-desktop' -ErrorAction SilentlyContinue).Count
$codes | ConvertTo-Json | Set-Content "$out\p807-exit.json" -Encoding utf8
'done' | Set-Content "$out\done.txt"

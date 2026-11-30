# T-MIG-P7-09: the Windows half of the Full scorecard, in the Windows 11 VM
# (standard account, MSVC toolchain pinned by rust-toolchain.toml).
# $root holds source.zip (`git archive --format=zip <sha>`), dist.zip (the
# frontend built on Linux from the same sources), fixtures.zip
# (windows_fixtures.py) and cases.ps1 (`full_scorecard.py --windows-cases`).
# Runs the MSVC gates of desktop.yml and the 18 Full contract cases (Windows
# counterparts where the ratified test is Unix-only); logs, exit codes and a
# manifest go to $root\evidence for `full_scorecard.py --windows`. The Full
# captures are windows_capture.ps1 -Only full-,results-full- in the console
# session. Nothing is installed or changed outside $root.
param([string] $root = "$HOME\LintraQualification\P7-09")
$ErrorActionPreference = 'Stop'
$ev = "$root\evidence"
New-Item -ItemType Directory -Force "$ev\contract" | Out-Null
$codes = "$ev\exit-codes.txt"
Set-Content -LiteralPath $codes -Value '' -Encoding ascii
$hash = (Get-FileHash -LiteralPath "$root\source.zip" -Algorithm SHA256).Hash.ToLowerInvariant()
if (-not (Test-Path "$root\src")) {
    Expand-Archive -LiteralPath "$root\source.zip" -DestinationPath "$root\src"
    Expand-Archive -LiteralPath "$root\dist.zip" -DestinationPath "$root\src\apps\lintra-desktop\dist"
    Expand-Archive -LiteralPath "$root\fixtures.zip" -DestinationPath "$root"
}
function Step($name, $dir, [string[]] $arguments) {
    Add-Content -LiteralPath $codes -Value ("== $name " + (Get-Date -Format 'HH:mm:ss'))
    Push-Location $dir
    try {
        $ErrorActionPreference = 'Continue'
        & cargo @arguments *> "$ev\$name.log"
        $code = $LASTEXITCODE
    } finally { Pop-Location; $ErrorActionPreference = 'Stop' }
    Add-Content -LiteralPath $codes -Value "$name=$code"
}
$T = 'x86_64-pc-windows-msvc'
$desk = "$root\src\apps\lintra-desktop"
$common = @('--manifest-path', 'src-tauri\Cargo.toml', '--locked', '--release', '--target', $T, '--features', 'tauri/custom-protocol', '-j', '2')
Step 'desktop-fmt' $desk @('fmt', '--manifest-path', 'src-tauri\Cargo.toml', '--', '--check')
Step 'bridge' $desk (@('test') + $common)
Step 'desktop-clippy' $desk (@('clippy') + $common + @('--all-targets', '--', '-D', 'warnings'))
Step 'desktop-build' $desk (@('build') + $common)
# The Windows-only contract counterpart lives in tests/cli_full.rs: lint it with MSVC.
Step 'core-cli-full-clippy' "$root\src" @('clippy', '--locked', '--target', $T, '-j', '2', '--test', 'cli_full', '--', '-D', 'warnings')
. "$root\cases.ps1"
foreach ($case in $cases) {
    Step "contract\$($case[0])" "$root\src" @('test', '--locked', '--target', $T, '-j', '2', '--test', $case[1], '--', '--exact', $case[2])
}
$exe = "$desk\src-tauri\target\$T\release\lintra-desktop.exe"
[ordered]@{ archive_sha256 = $hash; dist_sha256 = (Get-FileHash -LiteralPath "$root\dist.zip" -Algorithm SHA256).Hash.ToLowerInvariant();
    fixtures_sha256 = (Get-FileHash -LiteralPath "$root\fixtures.zip" -Algorithm SHA256).Hash.ToLowerInvariant();
    exe_sha256 = $(if (Test-Path $exe) { (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash.ToLowerInvariant() } else { $null });
    rustc = $(Push-Location "$root\src"; try { & rustc --version } finally { Pop-Location }); os_version = [Environment]::OSVersion.Version.ToString(); account = [Environment]::UserName } |
    ConvertTo-Json | Set-Content -LiteralPath "$ev\manifest.json" -Encoding utf8
Add-Content -LiteralPath $codes -Value 'BUILD_DONE'

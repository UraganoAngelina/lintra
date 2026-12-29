# U-CAD-08 R1-01: steps of the `windows` job of desktop.yml and the touched core
# test of ci.yml, target x86_64-pc-windows-msvc, on the git archive of 7f29812.
# Exit code of every step in evidence\exit-codes.txt, log per step.
$ErrorActionPreference = 'Continue'
$root = Join-Path $HOME 'LintraQualification\U-CAD-08'
$src = Join-Path $root 'src'
$ev = Join-Path $root 'evidence'
New-Item -ItemType Directory -Force -Path $ev | Out-Null
$codes = Join-Path $ev 'exit-codes.txt'
Set-Content -Path $codes -Value ''
function Step([string]$name, [string]$dir, [scriptblock]$body) {
  Push-Location $dir
  $log = Join-Path $ev "$name.log"
  $start = Get-Date
  # Each statement of the body answers for itself, the next ones still run and the
  # first failure is the step's: an exit code, or 1 for a PowerShell error. The
  # stderr of a native command is no error (5.1 records it as NativeCommandError).
  $script:rc = 0
  & {
    foreach ($statement in $body.Ast.EndBlock.Statements) {
      $global:LASTEXITCODE = 0; $Error.Clear()
      try { & ([scriptblock]::Create($statement.Extent.Text)) } catch { $_ | Out-String }
      $failed = if ($LASTEXITCODE) { $LASTEXITCODE } elseif ($Error | Where-Object { $_.FullyQualifiedErrorId -notlike 'NativeCommandError*' }) { 1 } else { 0 }
      if (-not $script:rc) { $script:rc = $failed }
    }
  } *> $log
  Pop-Location
  Add-Content -Path $codes -Value ("{0} {1} {2:N0}s" -f $name, $script:rc, ((Get-Date) - $start).TotalSeconds)
}
$env:PATH = (Join-Path $root 'node-v26.13.0-win-x64') + ';' + $env:PATH
$app = Join-Path $src 'apps\lintra-desktop'
Step 'node-version' $app { node --version; npm --version }
Step 'npm-ci' $app { npm ci --ignore-scripts --no-audit --no-fund }
Step 'npm-lint' $app { npm run lint }
Step 'npm-test' $app { npm test }
Step 'npm-build' $app { npm run build }
# desktop.yml: remapped paths, static CRT and /Brepro for test, Clippy and build.
$target = Join-Path $app 'src-tauri\target'
$env:RUSTFLAGS = "--remap-path-prefix=$src=/lintra --remap-path-prefix=$HOME\.cargo=/cargo --remap-path-prefix=$HOME\.rustup=/rustup --remap-path-prefix=$target=/lintra-build -C target-feature=+crt-static -C link-arg=/Brepro"
$D = @('--manifest-path', 'src-tauri/Cargo.toml', '--locked', '--release', '--target', 'x86_64-pc-windows-msvc', '--features', 'tauri/custom-protocol', '-j', '2')
Step 'rust-version' $app { rustc --version; cargo --version }
Step 'desktop-fmt' $app { cargo fmt --manifest-path src-tauri/Cargo.toml -- --check }
Step 'desktop-test' $app { cargo test @D }
Step 'desktop-cad-e2e' $app { cargo test @D cad_e2e -- --nocapture }
Step 'desktop-clippy' $app { cargo clippy @D --all-targets -- -D warnings }
Step 'desktop-build' $app { cargo build @D }
# ci.yml (Verify, windows-2025): core test of the moved CAD83 fixture.
Remove-Item Env:RUSTFLAGS
$env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS = '-C target-feature=+crt-static'
Step 'core-cad-history-runtime' $src { cargo test --target x86_64-pc-windows-msvc --locked --test cad_history_runtime }
Add-Content -Path $codes -Value 'done'

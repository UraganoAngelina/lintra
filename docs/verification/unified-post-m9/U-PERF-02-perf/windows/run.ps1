# U-PERF-02 round 3, R2: the CAD83 measurement on Windows 11 (VM), target
# x86_64-pc-windows-msvc with the RUSTFLAGS of the `windows` job of
# desktop.yml, on the git archive of the measured commit. One scenario per
# process, n=1; the process memory is sampled from outside every 500 ms
# (the bench reads /proc only on Linux). Exit codes in exit-codes.txt.
$ErrorActionPreference = 'Continue'
$root = Join-Path $HOME 'LintraQualification\U-PERF-02'
$src = Join-Path $root 'src'
$ev = Join-Path $root 'evidence'
$in = Join-Path $root 'inputs\cad83'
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
$env:PATH = (Join-Path $HOME 'LintraQualification\U-CAD-08\node-v26.13.0-win-x64') + ';' + $env:PATH
$app = Join-Path $src 'apps\lintra-desktop'
$old = Join-Path $HOME 'LintraQualification\U-CAD-08\src-r2\apps\lintra-desktop\src-tauri\target'
if ((Test-Path $old) -and -not (Test-Path (Join-Path $app 'src-tauri\target'))) { Move-Item $old (Join-Path $app 'src-tauri\target') }
$target = Join-Path $app 'src-tauri\target'
$env:RUSTFLAGS = "--remap-path-prefix=$src=/lintra --remap-path-prefix=$HOME\.cargo=/cargo --remap-path-prefix=$HOME\.rustup=/rustup --remap-path-prefix=$target=/lintra-build -C target-feature=+crt-static -C link-arg=/Brepro"
$D = @('--manifest-path', 'src-tauri/Cargo.toml', '--locked', '--release', '--target', 'x86_64-pc-windows-msvc', '--features', 'tauri/custom-protocol', '-j', '2')
# CIM is denied to the standard account: .NET and systeminfo instead.
Step 'system' $app { [Environment]::OSVersion.VersionString; 'logical_processors ' + [Environment]::ProcessorCount; 'c_free_bytes ' + [System.IO.DriveInfo]::new('C').AvailableFreeSpace; systeminfo }
Step 'versions' $app { node --version; rustc --version; cargo --version }
Step 'npm-ci' $app { npm ci --ignore-scripts --no-audit --no-fund }
Step 'npm-build' $app { npm run build }
Step 'build-tests' $app { cargo test @D --no-run }
$bin = Get-ChildItem (Join-Path $target 'x86_64-pc-windows-msvc\release\deps\lintra_desktop-*.exe') | Sort-Object LastWriteTime | Select-Object -Last 1
Add-Content -Path $codes -Value ("binary {0} {1}" -f $bin.Name, (Get-FileHash $bin.FullName -Algorithm SHA256).Hash)
Step 'generator-test' $app { & $bin.FullName 'state::cad_e2e::perf::cad83_shape_generator_matches_the_counts_and_the_profile_accepts_it' --exact }
$env:LINTRA_PERF_INPUTS_DIR = $in
Step 'write-inputs' $app { & $bin.FullName 'state::cad_e2e::perf::perf_write_cad83_inputs' --ignored --exact }
Step 'input-hashes' $app { Get-ChildItem -Recurse -File $in | ForEach-Object { '{0} {1} {2}' -f (Get-FileHash $_.FullName -Algorithm SHA256).Hash.ToLower(), $_.Length, $_.FullName.Substring($in.Length + 1).Replace('\', '/') } }
$env:LINTRA_PERF_REPEATS = '1'
foreach ($sc in 'cad83-canonical-t1-direct', 'cad83-canonical-t1-bridge', 'cad83-t1-direct', 'cad83-t1-bridge', 'cad83-t2-direct', 'cad83-t2-bridge') {
  $env:LINTRA_PERF_SCENARIO = $sc
  $env:LINTRA_PERF_OUT = Join-Path $ev "perf-$sc.json"
  $log = Join-Path $ev "perf-$sc.log"
  $start = Get-Date
  $p = Start-Process -FilePath $bin.FullName -ArgumentList 'state::cad_e2e::perf::perf_cad83', '--ignored', '--exact', '--nocapture', '--test-threads=1' -RedirectStandardOutput $log -RedirectStandardError "$log.err" -NoNewWindow -PassThru
  $h = $p.Handle  # keeps ExitCode readable after the exit
  $samples = New-Object System.Collections.Generic.List[string]
  $peakWs = 0; $peakPriv = 0
  while (-not $p.HasExited) {
    try {
      $p.Refresh()
      $peakWs = [Math]::Max($peakWs, $p.PeakWorkingSet64)
      $peakPriv = [Math]::Max($peakPriv, $p.PeakPagedMemorySize64)
      $samples.Add(('{0:N1} {1} {2} {3}' -f ((Get-Date) - $start).TotalSeconds, $p.WorkingSet64, $p.PrivateMemorySize64, $p.PeakWorkingSet64))
    } catch {}
    Start-Sleep -Milliseconds 500
  }
  $p.WaitForExit()
  Set-Content -Path (Join-Path $ev "memory-$sc.txt") -Value (@('seconds working_set private peak_working_set') + $samples)
  Add-Content -Path $codes -Value ("{0} {1} {2:N0}s peak_working_set_kib={3} peak_paged_kib={4}" -f $sc, $p.ExitCode, ((Get-Date) - $start).TotalSeconds, [int64]($peakWs / 1024), [int64]($peakPriv / 1024))
}
Add-Content -Path $codes -Value 'done'

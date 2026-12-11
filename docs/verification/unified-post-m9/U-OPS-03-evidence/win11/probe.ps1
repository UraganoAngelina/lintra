# U-OPS-03: per-account data root of the installed app, for the account that
# runs this script. Starts the app once (--smoke-test, 90 s), reads the DACL
# of %LOCALAPPDATA%\Lintra, spool and archives, tries to list the other
# account's folders, optionally widens spool and starts again to show the
# app does not repair it. Writes <out>\<account>-<stage>.json; no secrets.
param([string]$Exe, [string]$Out, [string]$Stage, [string]$OtherRoot, [switch]$Widen)
$ErrorActionPreference = 'Continue'
$me = $env:USERNAME
$root = Join-Path $env:LOCALAPPDATA 'Lintra'
function Launch() {
  $log = Join-Path $Out "$me-$Stage-stdout.txt"
  $p = Start-Process -FilePath $Exe -ArgumentList '--smoke-test' -PassThru -RedirectStandardOutput $log -WindowStyle Hidden
  $exited = $p.WaitForExit(90000)
  if (-not $exited) { Stop-Process -Id $p.Id -Force; $p.WaitForExit() }
  [ordered]@{ exited = $exited; exit_code = $(if ($exited) { $p.ExitCode } else { $null });
    ready = [bool](Select-String -Path $log -Pattern 'LINTRA_DESKTOP_READY' -Quiet) }
}
function Acl([string]$path) {
  if (-not (Test-Path -LiteralPath $path)) { return [ordered]@{ exists = $false } }
  $a = Get-Acl -LiteralPath $path
  [ordered]@{ exists = $true; owner = $a.Owner; protected = $a.AreAccessRulesProtected;
    rules = @($a.Access | ForEach-Object { '{0}|{1}|{2}|{3}|inherited={4}' -f $_.IdentityReference, $_.FileSystemRights, $_.AccessControlType, $_.InheritanceFlags, $_.IsInherited });
    entries = @(Get-ChildItem -LiteralPath $path -Force -ErrorAction SilentlyContinue | ForEach-Object Name) }
}
function Probe([string]$path) {
  try { Get-ChildItem -LiteralPath $path -Force -ErrorAction Stop | Out-Null; 'listed' }
  catch { $_.Exception.GetType().Name }
}
$result = [ordered]@{ account = $me; stage = $Stage; local_app_data_is_under_profile = $env:LOCALAPPDATA.StartsWith($env:USERPROFILE) }
if ($Widen) {
  # Everyone gets full control: the app must refuse the folder, not repair it.
  icacls (Join-Path $root 'spool') /grant '*S-1-1-0:(OI)(CI)F' | Out-Null
  $result.widened = $true
}
$result.launch = Launch
$result.root = Acl $root
$result.spool = Acl (Join-Path $root 'spool')
$result.archives = Acl (Join-Path $root 'archives')
if ($OtherRoot) {
  $result.other = [ordered]@{ root = Probe $OtherRoot; spool = Probe (Join-Path $OtherRoot 'spool'); archives = Probe (Join-Path $OtherRoot 'archives') }
}
$result | ConvertTo-Json -Depth 5 | Set-Content -Encoding utf8 (Join-Path $Out "$me-$Stage.json")

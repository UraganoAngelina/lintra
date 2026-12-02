# CI only, Windows runners. Since 2 December 2026 some GitHub windows-2025 VMs
# give D: (workspace and RUNNER_TEMP) as ReFS. The durable SQLite backend
# accepts only a fixed NTFS volume (check_filesystem, never relaxed for CI), and
# the tests keep their storage roots under <workspace>\target and TEMP. This
# script mounts a dedicated NTFS virtual disk on the given empty folder, so
# those roots are on NTFS whatever the runner's D: is; the product and its
# checks are unchanged. Decision of the author, 2 December 2026.
#
# The disk is an expandable VHDX in RUNNER_TEMP (it only takes what is
# written) and lives as long as the disposable runner. The mounted root gets
# the same protected ACL the job gives its owned roots: the runner user,
# SYSTEM and Administrators, inherited by everything below. The job stops
# here unless the folder is then seen as a fixed NTFS volume.
param(
    [Parameter(Mandatory = $true)][string]$Mount,
    [int]$MaximumMB = 122880
)
$ErrorActionPreference = 'Stop'
New-Item -ItemType Directory -Path $Mount -Force | Out-Null
if (Get-ChildItem -LiteralPath $Mount -Force | Select-Object -First 1) {
    throw "$Mount must be empty before the NTFS test volume is mounted on it"
}
$disk = Join-Path $env:RUNNER_TEMP 'lintra-ntfs-tests.vhdx'
$script = Join-Path $env:RUNNER_TEMP 'lintra-ntfs-tests.diskpart'
@"
create vdisk file="$disk" maximum=$MaximumMB type=expandable
select vdisk file="$disk"
attach vdisk
create partition primary
format fs=ntfs quick label=LintraTests
assign mount="$Mount"
"@ | Set-Content -LiteralPath $script -Encoding ascii
diskpart /s $script
if ($LASTEXITCODE -ne 0) { throw "diskpart could not create or mount the NTFS test volume ($LASTEXITCODE)" }

$security = [Security.AccessControl.DirectorySecurity]::new()
$security.SetAccessRuleProtection($true, $false)
$inherit = [Security.AccessControl.InheritanceFlags]::ContainerInherit -bor [Security.AccessControl.InheritanceFlags]::ObjectInherit
foreach ($sid in @([Security.Principal.WindowsIdentity]::GetCurrent().User.Value, 'S-1-5-18', 'S-1-5-32-544')) {
    $rule = [Security.AccessControl.FileSystemAccessRule]::new([Security.Principal.SecurityIdentifier]::new($sid),
        [Security.AccessControl.FileSystemRights]::FullControl, $inherit,
        [Security.AccessControl.PropagationFlags]::None, [Security.AccessControl.AccessControlType]::Allow)
    $security.AddAccessRule($rule)
}
Set-Acl -LiteralPath $Mount -AclObject $security

& (Join-Path $PSScriptRoot 'describe_volumes.ps1') -Paths (Join-Path $Mount 'sqlite-tests') -Require

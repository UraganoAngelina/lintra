# CI only, Windows runners. From 30 November 2026 GitHub moves D: (workspace
# and RUNNER_TEMP) of its Windows images from NTFS to ReFS
# (actions/runner-images#15315). The durable SQLite backend accepts only a
# fixed NTFS volume and rejects any reparse point on the path of its storage
# root, so a volume mounted inside the workspace is refused too. The tests
# place their roots under CARGO_MANIFEST_DIR\target. This script therefore
# gives the job a dedicated NTFS virtual disk with its own drive letter and a
# copy of the checkout on it, where the Windows steps then run. The product
# and its checks are unchanged. Decision of the author, 2 December 2026.
#
# The disk is an expandable VHDX in RUNNER_TEMP (it takes only what is
# written) and lives as long as the disposable runner. The copy gets the
# protected ACL the job gives the roots it owns (runner user, SYSTEM,
# Administrators, inherited below). The job stops here unless the copy is seen
# as a fixed NTFS volume through the same Win32 calls as check_filesystem.
param(
    [Parameter(Mandatory = $true)][string]$Source,
    [Parameter(Mandatory = $true)][string]$Destination,
    [int]$MaximumMB = 122880
)
$ErrorActionPreference = 'Stop'
$letter = (Split-Path -Qualifier $Destination).TrimEnd(':')
if (Test-Path -LiteralPath "${letter}:\") { throw "Drive ${letter}: is already in use" }
$disk = Join-Path $env:RUNNER_TEMP 'lintra-ntfs-tests.vhdx'
$script = Join-Path $env:RUNNER_TEMP 'lintra-ntfs-tests.diskpart'
@"
create vdisk file="$disk" maximum=$MaximumMB type=expandable
select vdisk file="$disk"
attach vdisk
create partition primary
format fs=ntfs quick label=LintraTests
assign letter=$letter
"@ | Set-Content -LiteralPath $script -Encoding ascii
diskpart /s $script
if ($LASTEXITCODE -ne 0) { throw "diskpart could not create the NTFS test volume ($LASTEXITCODE)" }

# The whole checkout, .git included: tooling and release checks read it.
robocopy $Source $Destination /E /COPY:DAT /DCOPY:DAT /XJ /R:0 /W:0 /NFL /NDL /NP /NJH
if ($LASTEXITCODE -ge 8) { throw "Copying the checkout to $Destination failed ($LASTEXITCODE)" }
$global:LASTEXITCODE = 0

$security = [Security.AccessControl.DirectorySecurity]::new()
$security.SetAccessRuleProtection($true, $false)
$inherit = [Security.AccessControl.InheritanceFlags]::ContainerInherit -bor [Security.AccessControl.InheritanceFlags]::ObjectInherit
foreach ($sid in @([Security.Principal.WindowsIdentity]::GetCurrent().User.Value, 'S-1-5-18', 'S-1-5-32-544')) {
    $rule = [Security.AccessControl.FileSystemAccessRule]::new([Security.Principal.SecurityIdentifier]::new($sid),
        [Security.AccessControl.FileSystemRights]::FullControl, $inherit,
        [Security.AccessControl.PropagationFlags]::None, [Security.AccessControl.AccessControlType]::Allow)
    $security.AddAccessRule($rule)
}
Set-Acl -LiteralPath $Destination -AclObject $security
icacls (Join-Path $Destination '*') /reset /T /Q
if ($LASTEXITCODE -ne 0) { throw 'Cannot restore inheritance below the copied checkout' }

& (Join-Path $PSScriptRoot 'describe_volumes.ps1') -Paths (Join-Path $Destination 'target\sqlite-tests') -Require

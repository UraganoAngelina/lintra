# CI diagnostic (read-only): the volume behind each given path, through the
# same Win32 calls as check_filesystem in src/persistence/file_security/windows.rs
# (GetVolumePathNameW, GetDriveTypeW, GetVolumeInformationW). The durable SQLite
# backend accepts only a fixed NTFS volume. Added on 2 December 2026 after the
# Windows reopen job started to fail with UnsupportedStorageFilesystem on an
# unchanged commit (runner D: became ReFS). It only prints, unless -Require:
# then any path not on a fixed NTFS volume stops the job before the tests.
param([Parameter(Mandatory = $true)][string[]]$Paths, [switch]$Require)
$ErrorActionPreference = 'Continue'
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
using System.Text;
public static class LintraVolume {
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern bool GetVolumePathNameW(string path, StringBuilder volume, int length);
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode)]
    static extern uint GetDriveTypeW(string root);
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern bool GetVolumeInformationW(string root, StringBuilder name, int nameLength, IntPtr serial,
        IntPtr maxComponent, IntPtr flags, StringBuilder filesystem, int filesystemLength);
    public static string Describe(string path) {
        var volume = new StringBuilder(32768);
        if (!GetVolumePathNameW(path, volume, volume.Capacity))
            return "GetVolumePathNameW error " + Marshal.GetLastWin32Error();
        var root = volume.ToString();
        var filesystem = new StringBuilder(64);
        var known = GetVolumeInformationW(root, null, 0, IntPtr.Zero, IntPtr.Zero, IntPtr.Zero, filesystem, filesystem.Capacity);
        // DRIVE_FIXED is 3; check_filesystem also requires the name "NTFS".
        return "volume=" + root + " drive_type=" + GetDriveTypeW(root) + " filesystem=" +
            (known ? filesystem.ToString() : "error " + Marshal.GetLastWin32Error());
    }
}
'@
$unsupported = @()
foreach ($path in $Paths) {
    try {
        New-Item -ItemType Directory -Path $path -Force | Out-Null
        $volume = [LintraVolume]::Describe((Resolve-Path -LiteralPath $path).ProviderPath)
    } catch {
        $volume = "diagnostic error " + $_.Exception.Message
    }
    Write-Output ("VOLUME {0}: {1}" -f $path, $volume)
    if ($volume -notmatch ' drive_type=3 filesystem=NTFS$') { $unsupported += $path }
}
Get-Volume | Format-Table -AutoSize DriveLetter, FileSystemLabel, FileSystem, DriveType, Size | Out-String -Width 200 | Write-Output
if ($Require -and $unsupported.Count -gt 0) {
    throw ("Not on a fixed NTFS volume, the SQLite tests would fail: " + ($unsupported -join ', '))
}

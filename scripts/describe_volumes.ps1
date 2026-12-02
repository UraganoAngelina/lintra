# CI diagnostic (read-only): the volume behind each given path, through the
# same Win32 calls as check_filesystem in src/persistence/file_security/windows.rs
# (GetVolumePathNameW, GetDriveTypeW, GetVolumeInformationW). The durable SQLite
# backend accepts only a fixed NTFS volume. Added on 2 December 2026 after the
# Windows reopen job started to fail with UnsupportedStorageFilesystem on an
# unchanged commit; it never fails the job, it only prints.
param([Parameter(Mandatory = $true)][string[]]$Paths)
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
foreach ($path in $Paths) {
    try {
        New-Item -ItemType Directory -Path $path -Force | Out-Null
        Write-Output ("VOLUME {0}: {1}" -f $path, [LintraVolume]::Describe((Resolve-Path -LiteralPath $path).ProviderPath))
    } catch {
        Write-Output ("VOLUME {0}: diagnostic error {1}" -f $path, $_.Exception.Message)
    }
}
Get-Volume | Format-Table -AutoSize DriveLetter, FileSystemLabel, FileSystem, DriveType, Size | Out-String -Width 200 | Write-Output

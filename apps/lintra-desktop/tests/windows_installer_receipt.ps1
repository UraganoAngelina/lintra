# T-MIG-P8-04, CI only (desktop-installer.yml): identity of the NSIS installers
# and of what each one embeds. offlineInstaller makes the Tauri CLI download the
# current WebView2 redistributable from Microsoft at build time, so its version
# is not pinned; ADR-MIG-002 asks for payload, version, provenance and hash to
# be verified (author's decision, 2 December 2026: verify at every build).
# Each installer is unpacked with 7-Zip, never run. The script fails unless it
# finds exactly one lintra-desktop.exe and exactly one WebView2 redistributable
# with a Valid Authenticode signature by Microsoft Corporation.
param(
    [Parameter(Mandatory = $true)][string[]]$Installers,
    [Parameter(Mandatory = $true)][string]$Output
)
$ErrorActionPreference = 'Stop'
$sevenZip = Join-Path $env:ProgramFiles '7-Zip\7z.exe'
if (-not (Test-Path -LiteralPath $sevenZip)) { throw "7-Zip not found at $sevenZip" }
function Get-Sha256([string]$path) { (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash.ToLowerInvariant() }

$records = foreach ($installer in $Installers) {
    $file = Get-Item -LiteralPath $installer
    $unpacked = Join-Path $env:RUNNER_TEMP ('nsis-' + [guid]::NewGuid())
    & $sevenZip x -y "-o$unpacked" $file.FullName | Out-Null
    if ($LASTEXITCODE -ne 0) { throw "7-Zip cannot unpack $($file.Name) ($LASTEXITCODE)" }
    $runtimes = @(Get-ChildItem -LiteralPath $unpacked -Recurse -File -Filter 'MicrosoftEdgeWebView2RuntimeInstaller*.exe')
    if ($runtimes.Count -ne 1) { throw "$($file.Name): expected one WebView2 redistributable, found $($runtimes.Count)" }
    $apps = @(Get-ChildItem -LiteralPath $unpacked -Recurse -File -Filter 'lintra-desktop.exe')
    if ($apps.Count -ne 1) { throw "$($file.Name): expected one lintra-desktop.exe, found $($apps.Count)" }
    $runtime = $runtimes[0]
    $signature = Get-AuthenticodeSignature -LiteralPath $runtime.FullName
    $signer = if ($signature.SignerCertificate) { $signature.SignerCertificate.Subject } else { '' }
    if ($signature.Status -ne 'Valid' -or $signer -notmatch '(^|, )O=Microsoft Corporation(,|$)') {
        throw "$($file.Name): WebView2 redistributable signature $($signature.Status), signer '$signer'"
    }
    [ordered]@{
        installer = $file.Name
        bytes = $file.Length
        sha256 = Get-Sha256 $file.FullName
        # The installed executable differs from the cargo build only in the
        # bundle-type marker Tauri patches in (T-MIG-P1-02): both are recorded.
        installed_exe = [ordered]@{ bytes = $apps[0].Length; sha256 = Get-Sha256 $apps[0].FullName }
        webview2 = [ordered]@{
            file = $runtime.Name
            file_version = $runtime.VersionInfo.FileVersion
            product_version = $runtime.VersionInfo.ProductVersion
            bytes = $runtime.Length
            sha256 = Get-Sha256 $runtime.FullName
            signature = "$($signature.Status)"
            signer = $signer
            signer_thumbprint = $signature.SignerCertificate.Thumbprint
        }
    }
    Remove-Item -LiteralPath $unpacked -Recurse -Force
}
[ordered]@{
    task = 'T-MIG-P8-04'
    source_sha = $env:GITHUB_SHA
    ci_run = $env:GITHUB_RUN_ID
    build_host = 'windows-2025 / Windows Server; not Windows 11 qualification'
    configured = [ordered]@{ nsis = 'perMachine'; webview = 'offlineInstaller'; allow_downgrades = $false }
    installers = @($records)
} | ConvertTo-Json -Depth 6 | Set-Content -LiteralPath $Output -Encoding utf8
Get-Content -LiteralPath $Output

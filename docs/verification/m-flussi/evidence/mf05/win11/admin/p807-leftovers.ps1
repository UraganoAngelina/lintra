# P807-04: no extraction folder left in lintra-agent's TEMP, no Lintra process.
$ErrorActionPreference = 'Stop'
[ordered]@{
  extraction_folders = @(Get-ChildItem 'C:\Users\lintra-agent\AppData\Local\Temp' -Directory -Filter 'Lintra prova*' -Force | Select-Object -ExpandProperty Name)
  lintra_processes = @(Get-Process -Name 'lintra-desktop' -ErrorAction SilentlyContinue).Count
} | ConvertTo-Json

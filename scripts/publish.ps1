# Régénère dist\MazeArrow.exe (version .NET) : un seul exécutable autonome, sans .NET à installer.
# dist\MazeArrowRust.exe (version Rust, scripts\publish-rust.ps1) n'est pas touché.
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
$dist = Join-Path $root 'dist'

$running = Get-Process MazeArrow -ErrorAction SilentlyContinue
if ($running) {
    $running | Stop-Process -Force
    $running | Wait-Process -Timeout 10 -ErrorAction SilentlyContinue
    Start-Sleep -Milliseconds 500
}
New-Item -ItemType Directory -Force $dist | Out-Null
Remove-Item (Join-Path $dist 'MazeArrow.exe') -Force -ErrorAction SilentlyContinue

dotnet publish (Join-Path $root 'MazeArrow\MazeArrow.csproj') -c Release -o $dist --nologo
if ($LASTEXITCODE -ne 0) { throw "dotnet publish a échoué (code $LASTEXITCODE)" }

Get-ChildItem $dist | Select-Object Name, @{ n = 'Mo'; e = { [math]::Round($_.Length / 1MB, 1) } }

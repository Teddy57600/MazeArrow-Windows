# Régénère dist\MazeArrowRust.exe (version Rust, egui) : un seul exécutable, sans rien à installer.
# dist\MazeArrow.exe (version .NET, scripts\publish.ps1) n'est pas touché.
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
$dist = Join-Path $root 'dist'
$project = Join-Path $root 'MazeArrowRust'

# Ferme proprement le jeu s'il tourne (il enregistre alors la partie), et ne le tue qu'en dernier recours.
$running = Get-Process MazeArrowRust -ErrorAction SilentlyContinue
if ($running) {
    $running | ForEach-Object { $_.CloseMainWindow() | Out-Null }
    $running | Wait-Process -Timeout 5 -ErrorAction SilentlyContinue
    Get-Process MazeArrowRust -ErrorAction SilentlyContinue | Stop-Process -Force
    Start-Sleep -Milliseconds 500
}

cargo build --release --manifest-path (Join-Path $project 'Cargo.toml')
if ($LASTEXITCODE -ne 0) { throw "cargo build a échoué (code $LASTEXITCODE)" }

New-Item -ItemType Directory -Force $dist | Out-Null
Copy-Item (Join-Path $project 'target\release\MazeArrowRust.exe') (Join-Path $dist 'MazeArrowRust.exe') -Force

Get-ChildItem $dist | Select-Object Name, @{ n = 'Mo'; e = { [math]::Round($_.Length / 1MB, 1) } }

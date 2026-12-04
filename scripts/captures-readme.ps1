# Régénère les images du README (docs\screenshot-*.png) :
#   - 5 captures de l'interface, prises par le parcours --autotest ;
#   - 1 capture de la vraie fenêtre, barre de titre comprise, avec l'indice affiché (touche H).
# La capture de fenêtre utilise un fichier de progression provisoire : celui du joueur est
# sauvegardé puis restauré. Le jeu doit être fermé.
#   .\captures-readme.ps1 [-Exe chemin]     par défaut dist\MazeArrow.exe
param([string]$Exe = '')
$root = Split-Path $PSScriptRoot -Parent
if (-not $Exe) { $Exe = Join-Path $root 'dist\MazeArrow.exe' }
$name = [IO.Path]::GetFileNameWithoutExtension($Exe)
$docs = Join-Path $root 'docs'
$tour = Join-Path $root 'resultats\autotest'
if (Get-Process $name -ErrorAction SilentlyContinue) { throw "$name tourne déjà : fermez-le avant ces captures." }
. (Join-Path $PSScriptRoot 'fenetres.ps1')

# 1. Interface : captures du parcours automatique
New-Item -ItemType Directory -Force $tour | Out-Null
Start-Process $Exe -ArgumentList '--autotest', "`"$tour`"" -Wait
$images = [ordered]@{
    '0-tutoriel-etape1'   = 'screenshot-tutorial'
    '4-options-sombre'    = 'screenshot-options-dark'
    '6-niveaux-sombre'    = 'screenshot-levels-dark'
    '7-silhouette-sombre' = 'screenshot-heart-dark'
    '8-expert-clair'      = 'screenshot-expert-light'
}
foreach ($k in $images.Keys) {
    Copy-Item (Join-Path $tour "$k.png") (Join-Path $docs "$($images[$k]).png") -Force
    "docs\$($images[$k]).png  <-  $k.png"
}

# 2. Fenêtre réelle : niveau 5, thème clair, fenêtre de taille normale
$settings = Join-Path $env:APPDATA 'MazeArrow\settings.json'
$backup = Join-Path $env:TEMP 'mazearrow-settings-backup-captures.json'
$hadSettings = Test-Path $settings
if ($hadSettings) { Copy-Item $settings $backup -Force }
try {
    New-Item -ItemType Directory -Force (Split-Path $settings) | Out-Null
    # La fenêtre s'ouvre dans la moitié d'écran où la souris n'est pas : une flèche survolée brillerait.
    Add-Type -AssemblyName System.Windows.Forms
    $screen = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
    $x = if ([System.Windows.Forms.Cursor]::Position.X -gt $screen.Width / 2) { 40 } else { [Math]::Max(40, $screen.Width - 1180 - 60) }
    Set-Content $settings -Encoding utf8 -Value (@{
        Dark = $false; Zen = $false; Sound = $false; Colored = $true; Difficulty = 0
        Levels = @(5, 1, 1, 1, 1); Unlocked = @(5, 1, 1, 1, 1); TotalStars = 10
        TutorialDone = $true; Records = @{}
        Window = @{ X = $x; Y = 60; W = 1164; H = 801; Maximized = $false; Fullscreen = $false }
    } | ConvertTo-Json -Depth 4)
    Start-Process $Exe
    $h = [IntPtr]::Zero
    for ($i = 0; $i -lt 40 -and $h -eq [IntPtr]::Zero; $i++) {
        Start-Sleep -Milliseconds 250
        $p = Get-Process $name -ErrorAction SilentlyContinue | Select-Object -First 1
        if ($p) { $h = [Fen]::MainWindow($p.Id) }
    }
    if ($h -eq [IntPtr]::Zero) { throw "La fenêtre de $name n'est pas apparue." }
    Start-Sleep -Milliseconds 1500
    [Fen]::PostMessage($h, 0x0100, [IntPtr]0x48, [IntPtr]0x00230001) | Out-Null   # touche H : indice
    [Fen]::PostMessage($h, 0x0101, [IntPtr]0x48, [IntPtr]0xC0230001) | Out-Null
    Start-Sleep -Milliseconds 700
    & (Join-Path $PSScriptRoot 'capture.ps1') -Processus $name -Sortie (Join-Path $docs 'screenshot-window.png')
    [Fen]::PostMessage($h, 0x0010, [IntPtr]0, [IntPtr]0) | Out-Null               # WM_CLOSE
    if (-not $p.WaitForExit(6000)) { $p.Kill() }
}
finally {
    Get-Process $name -ErrorAction SilentlyContinue | Stop-Process -Force
    Start-Sleep -Milliseconds 300
    if ($hadSettings) { Copy-Item $backup $settings -Force } else { Remove-Item $settings -ErrorAction SilentlyContinue }
    'Fichier de progression restauré.'
}

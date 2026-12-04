# Capture la fenêtre du jeu (déjà lancé), barre de titre comprise, dans resultats\<Nom>.png
# ou dans le fichier donné par -Sortie. Le cadre invisible de Windows est rogné.
param([string]$Nom = 'capture', [string]$Processus = 'MazeArrow', [string]$Sortie = '')
Add-Type -AssemblyName System.Drawing
. (Join-Path $PSScriptRoot 'fenetres.ps1')

$p = Get-Process $Processus -ErrorAction Stop | Select-Object -First 1
$h = [Fen]::MainWindow($p.Id)
$r = New-Object Fen+RECT
[Fen]::GetWindowRect($h, [ref]$r) | Out-Null
$bmp = New-Object System.Drawing.Bitmap ($r.R - $r.L), ($r.B - $r.T)
$g = [System.Drawing.Graphics]::FromImage($bmp)
$hdc = $g.GetHdc()
[Fen]::PrintWindow($h, $hdc, 2) | Out-Null
$g.ReleaseHdc($hdc); $g.Dispose()

# Le rectangle de la fenêtre inclut un cadre invisible (poignées de redimensionnement) : on garde la partie visible.
$f = New-Object Fen+RECT
if ([Fen]::DwmGetWindowAttribute($h, 9, [ref]$f, 16) -eq 0 -and $f.R -gt $f.L) {
    $zone = New-Object System.Drawing.Rectangle ($f.L - $r.L), ($f.T - $r.T), ($f.R - $f.L), ($f.B - $f.T)
    $visible = $bmp.Clone($zone, $bmp.PixelFormat)
    $bmp.Dispose(); $bmp = $visible
}
$out = if ($Sortie) { $Sortie } else { Join-Path (Split-Path $PSScriptRoot -Parent) "resultats\$Nom.png" }
$bmp.Save($out, [System.Drawing.Imaging.ImageFormat]::Png)
Write-Host "$out  ($($bmp.Width)x$($bmp.Height))"
$bmp.Dispose()

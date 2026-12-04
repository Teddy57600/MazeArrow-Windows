# Génère l'icône multi-tailles de MazeArrow (16 à 256 px) dans MazeArrow\Assets\MazeArrow.ico
# un aperçu PNG 256 px dans resultats\icone-256.png, et l'icône de fenêtre de la version Rust
# dans MazeArrowRust\assets\icon-256.png.
Add-Type -AssemblyName System.Drawing

$root = Split-Path $PSScriptRoot -Parent
$assets = Join-Path $root 'MazeArrow\Assets'
$results = Join-Path $root 'resultats'
New-Item -ItemType Directory -Force $assets, $results | Out-Null

function New-IconPng([int]$size) {
    $bmp = New-Object System.Drawing.Bitmap $size, $size, ([System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode = 'AntiAlias'
    $g.PixelOffsetMode = 'HighQuality'
    $g.Clear([System.Drawing.Color]::Transparent)

    # Fond : carré arrondi en dégradé indigo -> turquoise
    $r = [single]($size * 0.23)
    $d = 2 * $r
    $m = [single]($size * 0.03)
    $s = [single]($size - 2 * $m)
    $path = New-Object System.Drawing.Drawing2D.GraphicsPath
    $path.AddArc($m, $m, $d, $d, 180, 90)
    $path.AddArc($m + $s - $d, $m, $d, $d, 270, 90)
    $path.AddArc($m + $s - $d, $m + $s - $d, $d, $d, 0, 90)
    $path.AddArc($m, $m + $s - $d, $d, $d, 90, 90)
    $path.CloseFigure()
    $rect = New-Object System.Drawing.RectangleF 0, 0, $size, $size
    $grad = New-Object System.Drawing.Drawing2D.LinearGradientBrush $rect,
        ([System.Drawing.Color]::FromArgb(255, 92, 100, 245)),
        ([System.Drawing.Color]::FromArgb(255, 34, 196, 180)), 45
    $g.FillPath($grad, $path)

    # Flèche sinueuse blanche qui s'échappe vers le haut
    $pts = @(
        @(0.25, 0.76), @(0.25, 0.47), @(0.50, 0.47), @(0.50, 0.70), @(0.74, 0.70), @(0.74, 0.36)
    ) | ForEach-Object { New-Object System.Drawing.PointF ([single]($_[0] * $size)), ([single]($_[1] * $size)) }
    $pen = New-Object System.Drawing.Pen ([System.Drawing.Color]::White), ([single]($size * 0.105))
    $pen.StartCap = 'Round'; $pen.EndCap = 'Round'; $pen.LineJoin = 'Round'
    $g.DrawLines($pen, [System.Drawing.PointF[]]$pts)

    $head = @(
        @(0.74, 0.15), @(0.90, 0.38), @(0.58, 0.38)
    ) | ForEach-Object { New-Object System.Drawing.PointF ([single]($_[0] * $size)), ([single]($_[1] * $size)) }
    $white = New-Object System.Drawing.SolidBrush ([System.Drawing.Color]::White)
    $g.FillPolygon($white, [System.Drawing.PointF[]]$head)
    $hp = New-Object System.Drawing.Pen ([System.Drawing.Color]::White), ([single]($size * 0.04))
    $hp.LineJoin = 'Round'
    $g.DrawPolygon($hp, [System.Drawing.PointF[]]$head)

    $g.Dispose()
    $ms = New-Object System.IO.MemoryStream
    $bmp.Save($ms, [System.Drawing.Imaging.ImageFormat]::Png)
    $bmp.Dispose()
    return ,$ms.ToArray()
}

$sizes = 16, 24, 32, 48, 64, 128, 256
$images = foreach ($s in $sizes) { ,(New-IconPng $s) }

$out = New-Object System.IO.MemoryStream
$w = New-Object System.IO.BinaryWriter $out
$w.Write([uint16]0); $w.Write([uint16]1); $w.Write([uint16]$sizes.Count)
$offset = 6 + 16 * $sizes.Count
for ($i = 0; $i -lt $sizes.Count; $i++) {
    $dim = if ($sizes[$i] -ge 256) { 0 } else { $sizes[$i] }
    $w.Write([byte]$dim); $w.Write([byte]$dim); $w.Write([byte]0); $w.Write([byte]0)
    $w.Write([uint16]1); $w.Write([uint16]32)
    $w.Write([uint32]$images[$i].Length); $w.Write([uint32]$offset)
    $offset += $images[$i].Length
}
foreach ($img in $images) { $w.Write([byte[]]$img) }
$w.Flush()

[System.IO.File]::WriteAllBytes((Join-Path $assets 'MazeArrow.ico'), $out.ToArray())
[System.IO.File]::WriteAllBytes((Join-Path $results 'icone-256.png'), $images[-1])
$rustAssets = Join-Path $root 'MazeArrowRust\assets'
New-Item -ItemType Directory -Force $rustAssets | Out-Null
[System.IO.File]::WriteAllBytes((Join-Path $rustAssets 'icon-256.png'), $images[-1])
Write-Host "Icône écrite : $(Join-Path $assets 'MazeArrow.ico') ($($out.Length) octets)"

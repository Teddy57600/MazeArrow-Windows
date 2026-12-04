# Génère docs\banner.png, le bandeau d'accroche du README : la phrase en grand sur le fond sombre
# du jeu, entre deux petits plateaux de flèches. Image 1640 × 400, affichée à 820 px de large.
#   .\make-banner.ps1
# Pour changer l'accroche : modifier $line1, $gold et $rest ci-dessous, relancer, et reporter la
# phrase dans l'attribut alt de l'image du README.
Add-Type -AssemblyName System.Drawing

$line1 = 'Every arrow wants out.'
$gold  = 'Only one order'                 # début de la seconde ligne, en doré
$rest  = ' sets them all free.'

$root = Split-Path $PSScriptRoot -Parent
$file = Join-Path $root 'docs\banner.png'
$W = 1640; $H = 400
function Get-Rgb([int]$v) { [System.Drawing.Color]::FromArgb(255, ($v -shr 16) -band 255, ($v -shr 8) -band 255, $v -band 255) }

# Couleurs du thème sombre (MazeArrowRust\src\theme.rs)
$bg = Get-Rgb 0x0F1426; $dot = Get-Rgb 0x283152; $text = Get-Rgb 0xE8ECF8; $accent = Get-Rgb 0xF5C451
$palette = @(0x8C9BFF, 0x3DD6C6, 0xF5C451, 0xC792FF, 0xE4E9F7) | ForEach-Object { Get-Rgb $_ }

$bmp = New-Object System.Drawing.Bitmap $W, $H, ([System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
$g = [System.Drawing.Graphics]::FromImage($bmp)
$g.SmoothingMode = 'AntiAlias'
$g.PixelOffsetMode = 'HighQuality'
$g.Clear([System.Drawing.Color]::Transparent)

# Fond : rectangle aux coins arrondis, coins transparents
$d = 72
$back = New-Object System.Drawing.Drawing2D.GraphicsPath
$back.AddArc(0, 0, $d, $d, 180, 90)
$back.AddArc($W - $d, 0, $d, $d, 270, 90)
$back.AddArc($W - $d, $H - $d, $d, $d, 0, 90)
$back.AddArc(0, $H - $d, $d, $d, 90, 90)
$back.CloseFigure()
$g.FillPath((New-Object System.Drawing.SolidBrush $bg), $back)

# Deux petits plateaux de 4 × 6 cases, à gauche et à droite du texte
$cell = 56; $top = 32
function Get-Center([single]$x0, [int]$col, [int]$row) {
    New-Object System.Drawing.PointF ([single]($x0 + ($col + 0.5) * $cell)), ([single]($top + ($row + 0.5) * $cell))
}
function Add-Board([single]$x0, [bool]$mirror, [int]$shift) {
    $dotBrush = New-Object System.Drawing.SolidBrush $dot
    foreach ($row in 0..5) {
        foreach ($col in 0..3) {
            $c = Get-Center $x0 $col $row
            $g.FillEllipse($dotBrush, $c.X - 4, $c.Y - 4, 8, 8)
        }
    }
    # Chaque flèche : cases (colonne, ligne) de la queue à la tête
    $arrows = @(
        , @(@(0, 5), @(0, 3), @(1, 3), @(1, 1))
        , @(@(0, 1), @(0, 0), @(2, 0))
        , @(@(3, 3), @(3, 1), @(2, 1))
        , @(@(1, 5), @(3, 5), @(3, 4))
        , @(@(2, 4), @(2, 2))
    )
    for ($i = 0; $i -lt $arrows.Count; $i++) {
        $color = $palette[($i + $shift) % $palette.Count]
        $pts = @($arrows[$i] | ForEach-Object { Get-Center $x0 $(if ($mirror) { 3 - $_[0] } else { $_[0] }) $_[1] })
        $tip = $pts[-1]; $prev = $pts[-2]
        $len = [math]::Sqrt(($tip.X - $prev.X) * ($tip.X - $prev.X) + ($tip.Y - $prev.Y) * ($tip.Y - $prev.Y))
        $ux = ($tip.X - $prev.X) / $len; $uy = ($tip.Y - $prev.Y) / $len
        # Le trait s'arrête à la base de la tête
        $pts[-1] = New-Object System.Drawing.PointF ([single]($tip.X - $ux * 4)), ([single]($tip.Y - $uy * 4))
        $pen = New-Object System.Drawing.Pen $color, ([single]($cell * 0.26))
        $pen.StartCap = 'Round'; $pen.EndCap = 'Round'; $pen.LineJoin = 'Round'
        $g.DrawLines($pen, [System.Drawing.PointF[]]$pts)
        $a = $cell * 0.44; $b = $cell * 0.10; $h = $cell * 0.33
        $head = @(
            (New-Object System.Drawing.PointF ([single]($tip.X + $ux * $a)), ([single]($tip.Y + $uy * $a)))
            (New-Object System.Drawing.PointF ([single]($tip.X - $ux * $b - $uy * $h)), ([single]($tip.Y - $uy * $b + $ux * $h)))
            (New-Object System.Drawing.PointF ([single]($tip.X - $ux * $b + $uy * $h)), ([single]($tip.Y - $uy * $b - $ux * $h)))
        )
        $g.FillPolygon((New-Object System.Drawing.SolidBrush $color), [System.Drawing.PointF[]]$head)
    }
}
Add-Board 40 $false 0
Add-Board ($W - 40 - 4 * $cell) $true 2

# Texte : deux lignes centrées, en tracés pour un lissage net
$family = try { New-Object System.Drawing.FontFamily 'Segoe UI Semibold' } catch { New-Object System.Drawing.FontFamily 'Segoe UI' }
$format = [System.Drawing.StringFormat]::GenericTypographic
$size = 66
function Get-TextPath([string]$s, [single]$x, [single]$y) {
    $p = New-Object System.Drawing.Drawing2D.GraphicsPath
    $p.AddString($s, $family, 0, $size, (New-Object System.Drawing.PointF $x, $y), $format)
    $p
}
function Add-Line([string]$first, [string]$second, [single]$y) {
    $full = $first + $second
    $b = (Get-TextPath $full 0 0).GetBounds()
    $x = [single](($W - $b.Width) / 2 - $b.X)
    $path = Get-TextPath $full $x $y
    if ($first -and $second) {
        # Début de ligne en doré : même tracé, coupé juste après le dernier mot doré
        $split = (Get-TextPath $first $x $y).GetBounds().Right + 6
        $g.SetClip((New-Object System.Drawing.RectangleF 0, 0, $split, $H))
        $g.FillPath((New-Object System.Drawing.SolidBrush $accent), $path)
        $g.SetClip((New-Object System.Drawing.RectangleF $split, 0, ($W - $split), $H))
        $g.FillPath((New-Object System.Drawing.SolidBrush $text), $path)
        $g.ResetClip()
    } else {
        $g.FillPath((New-Object System.Drawing.SolidBrush $text), $path)
    }
}
Add-Line $line1 '' 104
Add-Line $gold $rest 196

$g.Dispose()
$bmp.Save($file, [System.Drawing.Imaging.ImageFormat]::Png)
$bmp.Dispose()
"docs\banner.png  ($W x $H, $([math]::Round((Get-Item $file).Length / 1KB)) Ko)"

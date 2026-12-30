# Draws the MusiQ icon: musiq.png (256), musiq-1024.png and musiq.ico.
# Run: pwsh packaging/icons/make-icons.ps1
Add-Type -AssemblyName System.Drawing
$here = $PSScriptRoot

function New-Icon([int]$size) {
    $bmp = New-Object System.Drawing.Bitmap $size, $size
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
    $s = $size / 256.0
    $g.ScaleTransform($s, $s)

    # Rounded background with the accent gradient (DESIGN.md).
    $path = New-Object System.Drawing.Drawing2D.GraphicsPath
    $r = 56
    $path.AddArc(8, 8, 2 * $r, 2 * $r, 180, 90)
    $path.AddArc(248 - 2 * $r, 8, 2 * $r, 2 * $r, 270, 90)
    $path.AddArc(248 - 2 * $r, 248 - 2 * $r, 2 * $r, 2 * $r, 0, 90)
    $path.AddArc(8, 248 - 2 * $r, 2 * $r, 2 * $r, 90, 90)
    $path.CloseFigure()
    $from = New-Object System.Drawing.Point 0, 0
    $to = New-Object System.Drawing.Point 256, 256
    $fill = New-Object System.Drawing.Drawing2D.LinearGradientBrush $from, $to,
        ([System.Drawing.Color]::FromArgb(240, 138, 85)), ([System.Drawing.Color]::FromArgb(194, 65, 12))
    $g.FillPath($fill, $path)

    # Two-note mark.
    $white = [System.Drawing.Brushes]::White
    $g.FillEllipse($white, 56, 160, 56, 44)
    $g.FillEllipse($white, 140, 140, 56, 44)
    $g.FillRectangle($white, 96, 76, 16, 108)
    $g.FillRectangle($white, 180, 56, 16, 108)
    $beam = [System.Drawing.Point[]]@(
        (New-Object System.Drawing.Point 96, 76),
        (New-Object System.Drawing.Point 196, 52),
        (New-Object System.Drawing.Point 196, 84),
        (New-Object System.Drawing.Point 96, 108))
    $g.FillPolygon($white, $beam)
    $g.Dispose()
    $bmp
}

function Get-Png($bmp) {
    $stream = New-Object System.IO.MemoryStream
    $bmp.Save($stream, [System.Drawing.Imaging.ImageFormat]::Png)
    , $stream.ToArray()
}

(New-Icon 256).Save("$here\musiq.png", [System.Drawing.Imaging.ImageFormat]::Png)
(New-Icon 1024).Save("$here\musiq-1024.png", [System.Drawing.Imaging.ImageFormat]::Png)

# ICO: every size is stored as PNG (Vista+).
$sizes = 16, 24, 32, 48, 64, 128, 256
$images = foreach ($size in $sizes) { , (Get-Png (New-Icon $size)) }
$out = New-Object System.IO.MemoryStream
$w = New-Object System.IO.BinaryWriter $out
$w.Write([uint16]0); $w.Write([uint16]1); $w.Write([uint16]$sizes.Count)
$offset = 6 + 16 * $sizes.Count
for ($i = 0; $i -lt $sizes.Count; $i++) {
    $side = if ($sizes[$i] -eq 256) { 0 } else { $sizes[$i] }
    $w.Write([byte]$side); $w.Write([byte]$side); $w.Write([byte]0); $w.Write([byte]0)
    $w.Write([uint16]1); $w.Write([uint16]32)
    $w.Write([uint32]$images[$i].Length); $w.Write([uint32]$offset)
    $offset += $images[$i].Length
}
foreach ($image in $images) { $w.Write([byte[]]$image) }
[IO.File]::WriteAllBytes("$here\musiq.ico", $out.ToArray())

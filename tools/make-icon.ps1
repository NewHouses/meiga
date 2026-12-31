<#
.SYNOPSIS
Makes assets\icon\meiga.ico from its two drawings (maintenance M9).

.DESCRIPTION
Draws assets\icon\meiga-small.svg at the sizes of up to 28 pixels, and
meiga.svg at the others, and puts them all in assets\icon\meiga.ico, which
build.rs embeds in meiga.exe. .NET draws them (WPF), without a browser: this
script knows the few elements of SVG that the two drawings have, and stops at
any other.

The sizes that the window of meiga loads, up to a scale of 200 %, are not
compressed: to read a PNG, Windows loads two more libraries in the program.
The others, which only the Explorer reads, are.

Run it after changing a drawing, and commit the three files together.

.PARAMETER OutFile
The icon. Defaults to assets\icon\meiga.ico.

.EXAMPLE
pwsh -File .\tools\make-icon.ps1
#>
[CmdletBinding()]
param(
    [string]$OutFile
)

# Windows PowerShell 5.1 can read this file but not run it: tell how to run
# it with PowerShell 7. tools/check-powershell.ps1 checks that this works.
if ($PSVersionTable.PSVersion.Major -lt 7) {
    $command = "pwsh -File $(Resolve-Path -Relative $PSCommandPath)"
    if ($PSBoundParameters.Count -gt 0) { $command += ' <the same parameters>' }
    Write-Host "This script needs PowerShell 7. Run it with: $command" -ForegroundColor Yellow
    exit 1
}

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

$folder = (Resolve-Path (Join-Path $PSScriptRoot '..\assets\icon')).Path
if (-not $OutFile) { $OutFile = Join-Path $folder 'meiga.ico' }
$OutFile = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutFile)
Add-Type -AssemblyName PresentationCore, WindowsBase

# The small and the large icon of a window at each scale of Windows, the one
# of the taskbar, which is of 24 pixels at 100 %, and the ones of the views of
# the Explorer.
$sizes = 16, 20, 24, 28, 30, 32, 36, 40, 42, 48, 56, 60, 64, 72, 80, 96, 128, 256
$largestSmall = 28
$largestRaw = 64
$onlyExplorer = 30, 42, 60

function Read-Number([Xml.XmlElement]$Element, [string]$Name, [double]$Default = 0) {
    $value = $Element.GetAttribute($Name)
    if ($value) { [double]::Parse($value, [cultureinfo]::InvariantCulture) } else { $Default }
}

function Read-Color([string]$Value) { [Windows.Media.ColorConverter]::ConvertFromString($Value) }

# A colour, `none`, or the gradient of the drawing, from top to bottom.
function Read-Brush([Xml.XmlElement]$Element, [string]$Name) {
    $value = $Element.GetAttribute($Name)
    if ($value -in '', 'none') { return $null }
    if ($value -match '^url\(#(.+)\)$') {
        $gradient = $Element.OwnerDocument.SelectSingleNode("//*[local-name()='linearGradient' and @id='$($Matches[1])']")
        $brush = [Windows.Media.LinearGradientBrush]::new()
        $brush.StartPoint = [Windows.Point]::new((Read-Number $gradient x1), (Read-Number $gradient y1))
        $brush.EndPoint = [Windows.Point]::new((Read-Number $gradient x2), (Read-Number $gradient y2))
        foreach ($stop in $gradient.SelectNodes('*')) {
            $brush.GradientStops.Add([Windows.Media.GradientStop]::new((Read-Color $stop.GetAttribute('stop-color')), (Read-Number $stop offset)))
        }
        return $brush
    }
    $brush = [Windows.Media.SolidColorBrush]::new((Read-Color $value))
    $brush.Opacity = Read-Number $Element "$Name-opacity" 1
    $brush
}

# What is inside an element of the drawing, as a drawing of WPF.
function Read-Drawing([Xml.XmlElement]$Parent) {
    $group = [Windows.Media.DrawingGroup]::new()
    foreach ($element in $Parent.SelectNodes('*')) {
        switch ($element.LocalName) {
            'defs' { continue }
            'g' {
                $child = Read-Drawing $element
                $transform = $element.GetAttribute('transform')
                if ($transform -notmatch '^translate\((\S+) (\S+)\)(?: scale\((\S+)\))?$') { throw "make-icon.ps1 does not know the transform '$transform'." }
                $scale = if ($Matches[3]) { $Matches[3] } else { '1' }
                $x, $y, $scale = $Matches[1], $Matches[2], $scale | ForEach-Object { [double]::Parse($_, [cultureinfo]::InvariantCulture) }
                $child.Transform = [Windows.Media.MatrixTransform]::new($scale, 0, 0, $scale, $x, $y)
                $group.Children.Add($child)
            }
            { $_ -in 'rect', 'path' } {
                $shape = if ($_ -eq 'path') { [Windows.Media.Geometry]::Parse($element.GetAttribute('d')) }
                else {
                    $radius = Read-Number $element rx
                    $rectangle = [Windows.Rect]::new((Read-Number $element x), (Read-Number $element y), (Read-Number $element width), (Read-Number $element height))
                    [Windows.Media.RectangleGeometry]::new($rectangle, $radius, $radius)
                }
                $pen = $null
                if ($stroke = Read-Brush $element stroke) {
                    $pen = [Windows.Media.Pen]::new($stroke, (Read-Number $element stroke-width 1))
                    $cap = $element.GetAttribute('stroke-linecap')
                    if ($cap) { $pen.StartLineCap = $pen.EndLineCap = $cap }
                    $join = $element.GetAttribute('stroke-linejoin')
                    if ($join) { $pen.LineJoin = $join }
                }
                $group.Children.Add([Windows.Media.GeometryDrawing]::new((Read-Brush $element fill), $pen, $shape))
            }
            default { throw "make-icon.ps1 does not know the element <$_>." }
        }
    }
    , $group
}

$drawings = @{}
foreach ($name in 'meiga-small.svg', 'meiga.svg') {
    $svg = [xml](Get-Content -LiteralPath (Join-Path $folder $name) -Raw)
    if ($svg.DocumentElement.GetAttribute('viewBox') -ne '0 0 256 256') { throw "$name is not of 256 x 256." }
    $drawings[$name] = Read-Drawing $svg.DocumentElement
}

$entries = foreach ($size in $sizes) {
    $visual = [Windows.Media.DrawingVisual]::new()
    $context = $visual.RenderOpen()
    $context.PushTransform([Windows.Media.ScaleTransform]::new($size / 256, $size / 256))
    $context.DrawDrawing($drawings[$(if ($size -le $largestSmall) { 'meiga-small.svg' } else { 'meiga.svg' })])
    $context.Close()
    $target = [Windows.Media.Imaging.RenderTargetBitmap]::new($size, $size, 96, 96, [Windows.Media.PixelFormats]::Pbgra32)
    $target.Render($visual)
    $icon = [Windows.Media.Imaging.FormatConvertedBitmap]::new($target, [Windows.Media.PixelFormats]::Bgra32, $null, 0)

    $data = [IO.MemoryStream]::new()
    if ($size -gt $largestRaw -or $size -in $onlyExplorer) {
        $png = [Windows.Media.Imaging.PngBitmapEncoder]::new()
        $png.Frames.Add([Windows.Media.Imaging.BitmapFrame]::Create($icon))
        $png.Save($data)
    }
    else {
        # A BITMAPINFOHEADER, whose height is twice the one of the icon; its
        # pixels, from the bottom row; and its mask, of a bit for each pixel,
        # in rows of 32 bits: the transparent ones, for what does not know
        # the alpha.
        $pixels = [byte[]]::new(4 * $size * $size)
        $icon.CopyPixels($pixels, 4 * $size, 0)
        $writer = [IO.BinaryWriter]::new($data)
        foreach ($value in 40, $size, ($size * 2)) { $writer.Write([int]$value) }
        foreach ($value in 1, 32) { $writer.Write([int16]$value) }
        foreach ($value in 0, 0, 0, 0, 0, 0) { $writer.Write([int]$value) }
        for ($y = $size - 1; $y -ge 0; $y--) { $writer.Write($pixels, 4 * $size * $y, 4 * $size) }
        for ($y = $size - 1; $y -ge 0; $y--) {
            $row = [byte[]]::new([math]::Ceiling($size / 32) * 4)
            for ($x = 0; $x -lt $size; $x++) {
                if ($pixels[4 * ($size * $y + $x) + 3] -eq 0) { $row[$x -shr 3] = $row[$x -shr 3] -bor (0x80 -shr ($x -band 7)) }
            }
            $writer.Write($row)
        }
    }
    [pscustomobject]@{ Size = $size; Data = $data.ToArray() }
}

# ICONDIR, an ICONDIRENTRY for each size, and their data. A side of 256 pixels
# is 0.
$file = [IO.MemoryStream]::new()
$writer = [IO.BinaryWriter]::new($file)
foreach ($value in 0, 1, $entries.Count) { $writer.Write([uint16]$value) }
$offset = 6 + 16 * $entries.Count
foreach ($entry in $entries) {
    $side = $entry.Size % 256
    foreach ($value in $side, $side, 0, 0) { $writer.Write([byte]$value) }
    foreach ($value in 1, 32) { $writer.Write([uint16]$value) }
    foreach ($value in $entry.Data.Length, $offset) { $writer.Write([uint32]$value) }
    $offset += $entry.Data.Length
}
foreach ($entry in $entries) { $writer.Write($entry.Data) }
[IO.File]::WriteAllBytes($OutFile, $file.ToArray())
Write-Host "Wrote $OutFile, $($file.Length) bytes: $($sizes -join ', ')."

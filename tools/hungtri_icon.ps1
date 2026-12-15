# SPDX-License-Identifier: AGPL-3.0-only
# SPDX-FileCopyrightText: 2026 OpenConstructionDesign Contributors
param(
    [string]$Output = (Join-Path $PSScriptRoot '..\crates\app\data\brand\hungtri.ico')
)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$logo = [System.Drawing.Image]::FromFile((Resolve-Path (Join-Path $PSScriptRoot '..\crates\app\data\brand\hungtri-logo.png')))
$images = @()
try {
    foreach ($size in @(16, 24, 32, 48, 64, 128, 256)) {
        $bitmap = [System.Drawing.Bitmap]::new($size, $size, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
        $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
        try {
            $graphics.Clear([System.Drawing.Color]::White)
            $graphics.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
            $width = [int][Math]::Round($size * 240 / 256)
            $height = [int][Math]::Max(1, [Math]::Round($width * $logo.Height / $logo.Width))
            $graphics.DrawImage($logo, [int](($size - $width) / 2), [int](($size - $height) / 2), $width, $height)
            $stream = [System.IO.MemoryStream]::new()
            try {
                $bitmap.Save($stream, [System.Drawing.Imaging.ImageFormat]::Png)
                $images += ,@{ Size = $size; Bytes = $stream.ToArray() }
            } finally { $stream.Dispose() }
        } finally {
            $graphics.Dispose()
            $bitmap.Dispose()
        }
    }
} finally { $logo.Dispose() }

$file = [System.IO.File]::Create($Output)
$writer = [System.IO.BinaryWriter]::new($file)
try {
    $writer.Write([uint16]0)
    $writer.Write([uint16]1)
    $writer.Write([uint16]$images.Count)
    $offset = 6 + 16 * $images.Count
    foreach ($image in $images) {
        $writer.Write([byte]($image.Size % 256))
        $writer.Write([byte]($image.Size % 256))
        $writer.Write([byte]0)
        $writer.Write([byte]0)
        $writer.Write([uint16]1)
        $writer.Write([uint16]32)
        $writer.Write([uint32]$image.Bytes.Length)
        $writer.Write([uint32]$offset)
        $offset += $image.Bytes.Length
    }
    foreach ($image in $images) { $writer.Write([byte[]]$image.Bytes) }
} finally { $writer.Dispose() }

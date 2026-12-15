# SPDX-License-Identifier: AGPL-3.0-only
# SPDX-FileCopyrightText: 2026 OpenConstructionDesign Contributors
param([Parameter(Mandatory = $true)][string]$Executable)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$expectedPath = (Resolve-Path (Join-Path $PSScriptRoot '..\..\crates\app\data\brand\hungtri.ico')).Path
$actual = [System.Drawing.Icon]::ExtractAssociatedIcon((Resolve-Path $Executable).Path)
if ($null -eq $actual) { throw "No icon in $Executable" }
$bytes = [System.IO.File]::ReadAllBytes($expectedPath)
$count = [BitConverter]::ToUInt16($bytes, 4)
$entry = $null
for ($i = 0; $i -lt $count; $i++) {
    $pos = 6 + 16 * $i
    $width = if ($bytes[$pos] -eq 0) { 256 } else { [int]$bytes[$pos] }
    if ($width -eq $actual.Width) { $entry = $pos; break }
}
if ($null -eq $entry) { throw "No $($actual.Width)-pixel reference icon" }
$length = [BitConverter]::ToUInt32($bytes, $entry + 8)
$offset = [BitConverter]::ToUInt32($bytes, $entry + 12)
$stream = [System.IO.MemoryStream]::new($bytes, [int]$offset, [int]$length)
$actualImage = $actual.ToBitmap()
$expectedImage = [System.Drawing.Bitmap]::new($stream)
try {
    $bluePixels = 0
    $matchingPixels = 0
    for ($y = 0; $y -lt $expectedImage.Height; $y++) {
        for ($x = 0; $x -lt $expectedImage.Width; $x++) {
            $reference = $expectedImage.GetPixel($x, $y)
            if ($reference.R -lt 160 -and $reference.G -lt 160 -and $reference.B -gt 80) {
                $bluePixels++
                $pixel = $actualImage.GetPixel($x, $y)
                if ($pixel.R -lt 190 -and $pixel.G -lt 190 -and $pixel.B -gt 80) {
                    $matchingPixels++
                }
            }
        }
    }
    if ($bluePixels -lt 5 -or $matchingPixels -lt $bluePixels * 0.8) {
        throw "Icon in $Executable does not match the company logo ($matchingPixels/$bluePixels pixels)"
    }
} finally {
    $actualImage.Dispose()
    $expectedImage.Dispose()
    $actual.Dispose()
    $stream.Dispose()
}

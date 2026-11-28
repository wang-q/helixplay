# Builds the browser bundle with Trunk and reports transfer sizes.
#
#   powershell -ExecutionPolicy Bypass -File tools/build_wasm.ps1
#   powershell -ExecutionPolicy Bypass -File tools/build_wasm.ps1 -Release
#
# Trunk is expected on PATH, or named by the TRUNK environment variable.
# `cargo install trunk` once if it is missing; -Release also needs wasm-opt,
# which Trunk downloads on demand.
param([switch]$Release)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$trunk = if ($env:TRUNK) { $env:TRUNK } else { 'trunk' }

if (-not (Get-Command $trunk -ErrorAction SilentlyContinue)) {
    throw "trunk not found; install it with 'cargo install trunk' or set TRUNK"
}

function Format-Size([long]$bytes) {
    if ($bytes -ge 1MB) { '{0:N1} MB' -f ($bytes / 1MB) }
    elseif ($bytes -ge 1KB) { '{0:N0} KB' -f ($bytes / 1KB) }
    else { "$bytes B" }
}

function Measure-Gzip([string]$path) {
    $stream = [System.IO.File]::OpenRead($path)
    try {
        $buffer = New-Object System.IO.MemoryStream
        $gzip = New-Object System.IO.Compression.GZipStream(
            $buffer, [System.IO.Compression.CompressionLevel]::Optimal, $true)
        $stream.CopyTo($gzip)
        $gzip.Dispose()
        return $buffer.Length
    } finally {
        $stream.Dispose()
    }
}

Push-Location $root
try {
    $arguments = @('build', '--dist', 'dist-web')
    if ($Release) { $arguments += '--release' }
    & $trunk @arguments
    if ($LASTEXITCODE -ne 0) { throw "trunk build failed with $LASTEXITCODE" }
} finally {
    Pop-Location
}

$dist = Join-Path $root 'dist-web'
$total = 0
$totalGzip = 0
Write-Host ''
Write-Host 'dist-web:'
Get-ChildItem $dist -File -Recurse |
    Where-Object { $_.Extension -in '.wasm', '.js', '.css', '.html' } |
    Sort-Object Length -Descending |
    ForEach-Object {
        $gzip = Measure-Gzip $_.FullName
        $total += $_.Length
        $totalGzip += $gzip
        Write-Host ("  {0,-28} {1,10}  ({2} gzip)" -f
            $_.Name, (Format-Size $_.Length), (Format-Size $gzip))
    }
Write-Host ("  {0,-28} {1,10}  ({2} gzip)" -f
    'total', (Format-Size $total), (Format-Size $totalGzip))
Write-Host ''
Write-Host "double-click $dist\serve.cmd to open it (file:// cannot load wasm)"

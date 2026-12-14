# Re-shoots the windowed app in one pass.
#
#   powershell -ExecutionPolicy Bypass -File tools/shoot.ps1
#   powershell -ExecutionPolicy Bypass -File tools/shoot.ps1 -Scene align,tree -En
#   powershell -ExecutionPolicy Bypass -File tools/shoot.ps1 -Set docs
#   powershell -ExecutionPolicy Bypass -File tools/shoot.ps1 -Set docs -Scene frames,kmer
#   powershell -ExecutionPolicy Bypass -File tools/shoot.ps1 -Scene align,tree -Out shots/check
#
# `review` (default) writes every scene at its final tick, the handout card for
# each scene, and the gallery, under shots/review/. `docs` refreshes the images
# README embeds into docs/img/. Images are clamped to the last tick, so 9999
# just means "the end".
#
# The app needs a GPU and a window, so each shot takes a few seconds; the whole
# review pass is about a minute. The window is created unfocused, so you can keep
# working while it runs. Run it when a change actually alters what is on screen,
# not after every edit.
param(
    [ValidateSet('review', 'docs', 'all')]
    [string]$Set = 'review',
    [string[]]$Scene = @(),
    [string]$Out = 'shots/review',
    [string]$DocsDir = 'docs/img',
    [switch]$En,
    [switch]$NoBuild,
    [int]$Width = 0,
    [int]$Height = 0
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$exe = Join-Path $root 'target/debug/helixplay.exe'
$clock = [System.Diagnostics.Stopwatch]::StartNew()

$scenes = @('codon', 'frames', 'magic', 'change', 'tour', 'dp', 'edit', 'matrix', 'blosum', 'profile', 'align', 'splice', 'kmer', 'bwt', 'automaton', 'dotplot', 'chain', 'net', 'wave', 'digest', 'reversal', 'sbh', 'sketch', 'tree', 'nj', 'fitch', 'likelihood', 'cluster', 'taxonomy', 'motif', 'msa', 'poa', 'rna', 'cover', 'microbe', 'spectrum', 'hmm', 'evalue', 'quant', 'dispersion', 'lambda', 'permutation', 'hwe', 'fdr', 'dnds', 'fst', 'phred', 'phase', 'coalescent', 'linkage', 'ld')
$end = '9999'

# README images. The align entry stops at tick 48, the last step of the filling
# phase that the caption calls "填表阶段"; everything else ends at the last frame.
# Keep this list in step with the `docs/img/` links in README.md and docs/SCENES.md;
# afterwards `tools/readme_shots.py` re-crops the README showcase from these files.
$docs = @(
    @{ File = 'dp.jpg'; Scene = 'dp'; Tick = $end }
    @{ File = 'change.jpg'; Scene = 'change'; Tick = $end }
    @{ File = 'tour.jpg'; Scene = 'tour'; Tick = $end }
    @{ File = 'codon-wheel.png'; Scene = 'codon'; Tick = '0'; Keep = 'png' }
    @{ File = 'magic.jpg'; Scene = 'magic'; Tick = $end }
    @{ File = 'frames.jpg'; Scene = 'frames'; Tick = $end }
    @{ File = 'align.jpg'; Scene = 'align'; Tick = '48' }
    @{ File = 'align-done.jpg'; Scene = 'align'; Tick = $end }
    @{ File = 'splice.jpg'; Scene = 'splice'; Tick = $end; Turn = 0 }
    @{ File = 'tree.jpg'; Scene = 'tree'; Tick = $end }
    @{ File = 'nj.jpg'; Scene = 'nj'; Tick = '3' }
    @{ File = 'fitch.jpg'; Scene = 'fitch'; Tick = $end }
    @{ File = 'likelihood.jpg'; Scene = 'likelihood'; Tick = $end }
    @{ File = 'kmer.jpg'; Scene = 'kmer'; Tick = $end }
    @{ File = 'bwt.jpg'; Scene = 'bwt'; Tick = $end }
    @{ File = 'automaton.jpg'; Scene = 'automaton'; Tick = $end }
    @{ File = 'net.jpg'; Scene = 'net'; Tick = $end }
    @{ File = 'dotplot.jpg'; Scene = 'dotplot'; Tick = $end }
    @{ File = 'msa.jpg'; Scene = 'msa'; Tick = $end }
    @{ File = 'poa.jpg'; Scene = 'poa'; Tick = $end }
    @{ File = 'microbe.jpg'; Scene = 'microbe'; Tick = $end }
    @{ File = 'spectrum.jpg'; Scene = 'spectrum'; Tick = $end }
    @{ File = 'hmm.jpg'; Scene = 'hmm'; Tick = $end }
    @{ File = 'evalue.jpg'; Scene = 'evalue'; Tick = $end }
    @{ File = 'quant.jpg'; Scene = 'quant'; Tick = $end }
    @{ File = 'phred.jpg'; Scene = 'phred'; Tick = $end }
    @{ File = 'blosum.jpg'; Scene = 'blosum'; Tick = $end }
    @{ File = 'profile.jpg'; Scene = 'profile'; Tick = $end }
    @{ File = 'cover.jpg'; Scene = 'cover'; Tick = $end }
    @{ File = 'fdr.jpg'; Scene = 'fdr'; Tick = $end }
    @{ File = 'dnds.jpg'; Scene = 'dnds'; Tick = $end }
    @{ File = 'fst.jpg'; Scene = 'fst'; Tick = $end }
    @{ File = 'coalescent.jpg'; Scene = 'coalescent'; Tick = $end }
    @{ File = 'phase.jpg'; Scene = 'phase'; Tick = $end }
    @{ File = 'dispersion.jpg'; Scene = 'dispersion'; Tick = $end }
    @{ File = 'lambda.jpg'; Scene = 'lambda'; Tick = $end }
    @{ File = 'linkage.jpg'; Scene = 'linkage'; Tick = $end }
    @{ File = 'permutation.jpg'; Scene = 'permutation'; Tick = $end }
    @{ File = 'hwe.jpg'; Scene = 'hwe'; Tick = $end }
    @{ File = 'ld.jpg'; Scene = 'ld'; Tick = $end; Example = 'ld-capped' }
    @{ File = 'motif.jpg'; Scene = 'motif'; Tick = $end }
    @{ File = 'sbh.jpg'; Scene = 'sbh'; Example = 'sbh-two'; Tick = $end }
    @{ File = 'sbh-skeleton.jpg'; Scene = 'sbh'; Example = 'sbh-two'; Tick = $end; Turn = 2 }
    @{ File = 'edit.jpg'; Scene = 'edit'; Tick = $end }
    @{ File = 'handout.jpg'; Scene = 'change'; Tick = $end; Handout = $true }
    @{ File = 'gallery.jpg'; Gallery = $true; Scene = 'gallery' }
)

function Invoke-Shot([string]$Path, [string[]]$Cli, [string]$Label) {
    $arguments = @('--screenshot', $Path) + $Cli
    if ($Width -gt 0) { $arguments += @('--width', "$Width") }
    if ($Height -gt 0) { $arguments += @('--height', "$Height") }
    $shown = if ($Path.StartsWith($root)) { $Path.Substring($root.Length + 1) } else { $Path }
    Write-Host ('  {0,-22} -> {1}' -f $Label, $shown)
    # The app logs to stderr. With $ErrorActionPreference = 'Stop' Windows
    # PowerShell 5.1 turns the first such line into a terminating
    # NativeCommandError, so relax it for this one call and restore it after.
    $previous = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    try {
        & $exe @arguments 2>&1 | Out-Null
    } finally {
        $ErrorActionPreference = $previous
    }
    if ($LASTEXITCODE -ne 0) { throw "helixplay exited with $LASTEXITCODE while shooting $Label" }
}

function Convert-ToJpeg([string]$Png, [string]$Jpeg) {
    $image = [System.Drawing.Image]::FromFile($Png)
    try {
        $codec = [System.Drawing.Imaging.ImageCodecInfo]::GetImageEncoders() |
            Where-Object { $_.MimeType -eq 'image/jpeg' }
        if (-not $codec) { throw 'no JPEG encoder available' }
        $parameters = New-Object System.Drawing.Imaging.EncoderParameters(1)
        $parameters.Param[0] = New-Object System.Drawing.Imaging.EncoderParameter(
            [System.Drawing.Imaging.Encoder]::Quality, [int64]88)
        $image.Save($Jpeg, $codec, $parameters)
    } finally {
        $image.Dispose()
    }
}

if (-not $NoBuild) {
    Push-Location $root
    try {
        & cargo build -p helixplay-app
        if ($LASTEXITCODE -ne 0) { throw "cargo build failed with $LASTEXITCODE" }
    } finally {
        Pop-Location
    }
}
if (-not (Test-Path $exe)) { throw "missing $exe; run without -NoBuild" }

$count = 0
$outDir = Join-Path $root $Out

if ($Set -in @('review', 'all')) {
    $targets = @($scenes | Where-Object { $Scene.Count -eq 0 -or $Scene -contains $_ })
    if ($targets.Count -eq 0) { throw "no scene matches '$($Scene -join ', ')'" }
    New-Item -ItemType Directory -Force -Path $outDir | Out-Null

    foreach ($name in $targets) {
        Invoke-Shot (Join-Path $outDir "$name.png") @('--scene', $name, '--tick', $end) $name
        $count++
        Invoke-Shot (Join-Path $outDir "$name-handout.png") `
            @('--scene', $name, '--tick', $end, '--handout') "$name + handout"
        $count++
        if ($En) {
            Invoke-Shot (Join-Path $outDir "$name-handout-en.png") `
                @('--scene', $name, '--tick', $end, '--handout', '--lang', 'en') "$name + handout (en)"
            $count++
        }
    }

    Invoke-Shot (Join-Path $outDir 'gallery.png') @('--gallery') 'gallery'
    $count++
    Write-Host "review: $($targets.Count) scene(s) -> $Out"
}

if ($Set -in @('docs', 'all')) {
    Add-Type -AssemblyName System.Drawing
    $sourceDir = Join-Path $root 'shots/docs-src'
    $targetDir = Join-Path $root $DocsDir
    New-Item -ItemType Directory -Force -Path $sourceDir, $targetDir | Out-Null

    $wanted = @($docs | Where-Object { $Scene.Count -eq 0 -or $Scene -contains $_.Scene })
    if ($wanted.Count -eq 0) { throw "no doc image is shot from '$($Scene -join ', ')'" }

    foreach ($doc in $wanted) {
        $png = Join-Path $sourceDir ([System.IO.Path]::GetFileNameWithoutExtension($doc.File) + '.png')
        $cli = @()
        if ($doc.Gallery) {
            $cli = @('--gallery')
        } else {
            $cli = @('--scene', $doc.Scene, '--tick', $doc.Tick)
            if ($doc.Example) { $cli += @('--example', $doc.Example) }
            # A scene whose payoff sits behind one press of a bar knob: `Turn`
            # is the slot number, passed through as `--turn`.
            if ($null -ne $doc.Turn) { $cli += @('--turn', "$($doc.Turn)") }
            if ($doc.Handout) { $cli += '--handout' }
        }
        Invoke-Shot $png $cli $doc.File

        $target = Join-Path $targetDir $doc.File
        if ($doc.Keep -eq 'png') {
            Copy-Item -Force $png $target
        } else {
            Convert-ToJpeg $png $target
        }
        $count++
    }
    Write-Host "docs: $($wanted.Count) image(s) -> $DocsDir"
}

$clock.Stop()
Write-Host ('{0} image(s) in {1:N0} s' -f $count, $clock.Elapsed.TotalSeconds)

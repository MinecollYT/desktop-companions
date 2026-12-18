<#
.SYNOPSIS
  Writes the license texts of every crate linked into the three exes, and of the
  bundled fonts, to one file.
.DESCRIPTION
  MIT, Apache-2.0, BSD and ISC require the copyright and license text to
  ship with binaries. Reads `cargo metadata` for the Windows target, walks the
  non-dev dependencies of the shipped packages (pets, settings, companion-updater)
  and copies the LICENSE/COPYING/NOTICE files of
  each crate package. Identical texts are written once. Crates that ship no
  license file get the copyright line from their upstream repository (table
  $copyright below, checked by hand) or, failing that, their Cargo authors.
  Called by release.ps1; also usable on its own.
.PARAMETER OutFile
  Path of the text file to write.
#>
param([Parameter(Mandatory)][string]$OutFile)
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path $PSScriptRoot -Parent)

$json = cargo metadata --format-version 1 --locked --filter-platform x86_64-pc-windows-msvc
if ($LASTEXITCODE -ne 0) { throw "cargo metadata failed (exit $LASTEXITCODE)" }
$meta = $json | ConvertFrom-Json

$packages = @{}
foreach ($p in $meta.packages) { $packages[$p.id] = $p }
$nodes = @{}
foreach ($n in $meta.resolve.nodes) { $nodes[$n.id] = $n }

# Everything reachable from the shipped packages over normal and build edges
# (dev-only edges are test code and not shipped). Our own workspace crates are
# walked through but not listed.
$shipped = 'pets', 'settings', 'companion-updater'
$ours = @($meta.packages | Where-Object { $null -eq $_.source } | ForEach-Object { $_.id })
$seen = [System.Collections.Generic.HashSet[string]]::new()
$queue = [System.Collections.Generic.Queue[string]]::new()
foreach ($p in $meta.packages) { if ($shipped -contains $p.name -and $null -eq $p.source) { $queue.Enqueue($p.id) } }
if ($queue.Count -ne $shipped.Count) { throw "Not all of $($shipped -join ', ') found in cargo metadata" }
while ($queue.Count -gt 0) {
    $id = $queue.Dequeue()
    if (-not $seen.Add($id)) { continue }
    foreach ($d in $nodes[$id].deps) {
        # kind is null for normal dependencies
        if ($d.dep_kinds | Where-Object { $_.kind -ne 'dev' }) { $queue.Enqueue($d.pkg) }
    }
}
foreach ($id in $ours) { [void]$seen.Remove($id) }

# Copyright lines for crates whose package has no license file, taken from
# the LICENSE/COPYRIGHT/AUTHORS files in their upstream repositories
# (checked 2026-12). Keyed by crate name.
$copyright = @{
    'accesskit'            = 'Copyright The AccessKit Authors (Matt Campbell, Arnold Loubriat, Google LLC and others, see AUTHORS in the repository)'
    'lyon_geom'            = 'Copyright (c) 2013 Nicolas Silva'
    'lyon_path'            = 'Copyright (c) 2013 Nicolas Silva'
    'profiling'            = 'Copyright (c) 2020 Philip Degarmo and other contributors'
    'svg_fmt'              = 'Copyright (c) 2019 Nicolas Silva'
    'taffy'                = 'Copyright (c) 2018 Visly Inc.; Copyright (c) 2026 Taffy Authors'
}
$copyright['accesskit_consumer'] = $copyright['accesskit']
$copyright['accesskit_windows'] = $copyright['accesskit']
$copyright['profiling-procmacros'] = $copyright['profiling']

$pattern = '^(LICEN[CS]E|COPYING|NOTICE|COPYRIGHT|UNLICENSE)([-_.].*)?$'
$texts = [ordered]@{}   # normalized text -> list of "name version"
$rows = @()
$missing = 0
foreach ($id in ($seen | Sort-Object { $packages[$_].name }, { $packages[$_].version })) {
    $p = $packages[$id]
    $label = "$($p.name) $($p.version)"
    $dir = Split-Path $p.manifest_path -Parent
    $files = @(Get-ChildItem -LiteralPath $dir -File | Where-Object { $_.Name -match $pattern } | Sort-Object Name)
    if ($p.license_file) {
        $lf = Join-Path $dir $p.license_file
        if ((Test-Path -LiteralPath $lf) -and -not ($files | Where-Object { $_.FullName -eq (Resolve-Path -LiteralPath $lf).Path })) {
            $files += Get-Item -LiteralPath $lf
        }
    }
    $license = if ($p.license) { $p.license } elseif ($p.license_file) { "see $($p.license_file)" } else { 'unknown' }
    $refs = @()
    foreach ($f in $files) {
        $text = ([IO.File]::ReadAllText($f.FullName) -replace "`r`n", "`n").Trim()
        if (-not $text) { continue }
        if (-not $texts.Contains($text)) { $texts[$text] = [System.Collections.Generic.List[string]]::new() }
        $texts[$text].Add("$label ($($f.Name))")
        $refs += [array]::IndexOf(@($texts.Keys), $text) + 1
    }
    if (-not $refs) { $missing++ }
    $refText = if ($refs) { 'text ' + (($refs | ForEach-Object { "#$_" }) -join ', ') } else {
        $holder = if ($copyright.ContainsKey($p.name)) { $copyright[$p.name] }
                  elseif ($p.authors) { 'Copyright the ' + $p.name + ' authors: ' + (($p.authors | ForEach-Object { $_ -replace '\s*<[^>]*>', '' }) -join ', ') }
                  else { 'Copyright the ' + $p.name + ' authors' }
        "no license file in the crate package; $holder"
    }
    $rows += "$label  [$license]  $refText  $($p.repository)"
}

# Fonts embedded in companions-settings.exe (SIL OFL 1.1 requires the text).
$fonts = @(Get-ChildItem crates/settings/assets/fonts -File -Filter 'OFL-*.txt' | Sort-Object Name)

$sb = [Text.StringBuilder]::new()
[void]$sb.AppendLine('Third-party software in Desktop Companions')
[void]$sb.AppendLine('==========================================')
[void]$sb.AppendLine('')
[void]$sb.AppendLine('companions.exe, companions-settings.exe and companions-update.exe statically')
[void]$sb.AppendLine('link the crates below. Each is used under its own license; their copyright')
[void]$sb.AppendLine('notices and license texts follow the list.')
[void]$sb.AppendLine('Desktop Companions itself: Desktop Companions License 1.0 (LICENSE.txt).')
[void]$sb.AppendLine('')
[void]$sb.AppendLine('Bundled assets:')
foreach ($f in $fonts) { [void]$sb.AppendLine("  $($f.Name -replace '^OFL-', '' -replace '\.txt$', '') font, built into companions-settings.exe  [OFL-1.1]  text below") }
[void]$sb.AppendLine('  Sound samples, built into companions.exe  [CC0-1.0]  sources: assets/sounds/CREDITS.md in the repository')
[void]$sb.AppendLine('')
[void]$sb.AppendLine('Crates marked "no license file" did not ship one in their package; they')
[void]$sb.AppendLine('are used under the standard text of the license named in brackets, which')
[void]$sb.AppendLine('appears below (MIT, Apache-2.0, Zlib). Their copyright holders are named')
[void]$sb.AppendLine('in the same line, taken from the upstream repository or the crate authors.')
[void]$sb.AppendLine('')
[void]$sb.AppendLine("Crates ($($rows.Count)):")
foreach ($r in $rows) { [void]$sb.AppendLine("  $r") }
$i = 0
foreach ($t in $texts.Keys) {
    $i++
    [void]$sb.AppendLine('')
    [void]$sb.AppendLine(('-' * 78))
    [void]$sb.AppendLine("Text #$i, from: $($texts[$t] -join ', ')")
    [void]$sb.AppendLine(('-' * 78))
    [void]$sb.AppendLine($t)
}
foreach ($f in $fonts) {
    [void]$sb.AppendLine('')
    [void]$sb.AppendLine(('-' * 78))
    [void]$sb.AppendLine("Font license, from: crates/settings/assets/fonts/$($f.Name)")
    [void]$sb.AppendLine(('-' * 78))
    [void]$sb.AppendLine(([IO.File]::ReadAllText($f.FullName) -replace "`r`n", "`n").Trim())
}
$out = [IO.Path]::GetFullPath($OutFile)
[IO.File]::WriteAllText($out, ($sb.ToString() -replace "`n", "`r`n" -replace "`r`r`n", "`r`n"), [Text.UTF8Encoding]::new($false))
Write-Host "Wrote $out ($($rows.Count) crates, $($texts.Count) texts, $missing without a license file)"

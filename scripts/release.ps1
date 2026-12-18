# Builds the installer, signs it and (with -Upload) attaches the three update files
# to an existing GitHub release. Same scheme as rift: the installer
# DesktopCompanions-Setup-<version>.exe plus a one-line manifest
# "companions-release <version> <sha256 of the installer>" and its SSH signature.
#
# There is deliberately no GitHub Actions workflow: Windows runners count double
# against the free minutes. Everything runs locally, the signing key never leaves
# this machine and is never stored as a GitHub secret.
#
#   scripts/release.ps1 -Version 0.2.0                  # build, test, pack, sign into dist/
#   scripts/release.ps1 -Version 0.2.0 -Upload          # same, then gh release upload v0.2.0
#   scripts/release.ps1 -Version 0.2.0 -NoSign          # local test build: installer only, unsigned
#
# The private key path comes from -Key or the environment variable
# COMPANIONS_SIGN_KEY, Inno Setup's compiler from -Iscc, the environment variable
# ISCC or PATH. See docs/releasing.md.
param(
    [Parameter(Mandatory)] [string] $Version,
    [string] $Key = $env:COMPANIONS_SIGN_KEY,
    [string] $Iscc = $env:ISCC,
    [switch] $Upload,
    [switch] $NoSign
)
$ErrorActionPreference = 'Stop'
$repo = Split-Path $PSScriptRoot -Parent
Set-Location $repo

$Namespace = 'companions-release'
$SshKeygen = Join-Path $env:SystemRoot 'System32\OpenSSH\ssh-keygen.exe'
if (-not (Test-Path $SshKeygen)) { $SshKeygen = 'ssh-keygen' }

function Fail([string] $msg) { Write-Host "ERROR: $msg" -ForegroundColor Red; exit 1 }
function Run([string] $exe, [string[]] $argv) {
    & $exe @argv
    if ($LASTEXITCODE -ne 0) { Fail "$exe $($argv -join ' ') failed ($LASTEXITCODE)" }
}

# --- Checks before anything is built --------------------------------------------
if ($Version -notmatch '^\d+\.\d+\.\d+$') { Fail "Version must look like 1.2.3" }
if ($NoSign -and $Upload) { Fail "-NoSign builds are for local tests and cannot be uploaded" }
if (-not $NoSign -and (-not $Key -or -not (Test-Path $Key))) { Fail "Signing key not found. Pass -Key <path> or set COMPANIONS_SIGN_KEY." }
if (-not $Iscc) { $Iscc = (Get-Command iscc -ErrorAction SilentlyContinue).Source }
if (-not $Iscc -or -not (Test-Path $Iscc)) { Fail "Inno Setup compiler not found. Pass -Iscc <path to ISCC.exe> or set ISCC." }
$iss = Join-Path $repo 'installer/desktop-companions.iss'
if (-not (Test-Path $iss)) { Fail "Installer script missing: installer/desktop-companions.iss" }

$cargoVersion = (Select-String -Path Cargo.toml -Pattern '^version\s*=\s*"([^"]+)"' | Select-Object -First 1).Matches[0].Groups[1].Value
if ($cargoVersion -ne $Version) { Fail "Cargo.toml has version $cargoVersion, not $Version. Bump [workspace.package] version first." }

# The public key built into the updater must belong to the private key used here,
# otherwise every client would reject the release.
$libRs = Get-Content crates/updater/src/lib.rs -Raw
if ($libRs -notmatch '"(ssh-ed25519 [A-Za-z0-9+/=]+)[^"]*"') { Fail "RELEASE_PUBKEY not found in crates/updater/src/lib.rs" }
$embedded = $Matches[1]
if (-not $NoSign) {
    $derived = (& $SshKeygen -y -f $Key) -join ''
    if ($LASTEXITCODE -ne 0) { Fail "Could not read the signing key" }
    if (-not $derived.StartsWith($embedded)) { Fail "Signing key does not match RELEASE_PUBKEY in crates/updater/src/lib.rs" }
}

if (git status --porcelain) { Write-Host "WARNING: working tree is not clean" -ForegroundColor Yellow }

# --- Test and build ----------------------------------------------------------------
Run cargo @('clippy', '--workspace', '--all-targets', '--', '-D', 'warnings')
Run cargo @('test', '--workspace')
Run cargo @('build', '--release', '-p', 'pets', '-p', 'settings', '-p', 'companion-updater')
$target = (cargo metadata --format-version 1 --no-deps | ConvertFrom-Json).target_directory
$bin = Join-Path $target 'release'

# --- Stage the files the installer ships -------------------------------------------
$dist = Join-Path $repo 'dist'
$stage = Join-Path $dist "bin-$Version"
$setup = Join-Path $dist "DesktopCompanions-Setup-$Version.exe"
$manifest = "$setup.manifest"
$sig = "$manifest.sig"
if (Test-Path $stage) { Remove-Item -Recurse -Force $stage }
foreach ($f in @($setup, $manifest, $sig)) { if (Test-Path $f) { Remove-Item -Force $f } }
New-Item -ItemType Directory -Force $stage | Out-Null

foreach ($exe in 'companions.exe', 'companions-settings.exe', 'companions-update.exe') {
    Copy-Item (Join-Path $bin $exe) $stage
}
# The settings window reads these PNGs from disk; the pet process has its own copy built in.
foreach ($dir in 'animals', 'accessories', 'items') {
    $src = Join-Path $repo "assets/$dir"
    Get-ChildItem $src -Recurse -File -Filter *.png | ForEach-Object {
        $rel = $_.FullName.Substring($src.Length).TrimStart('\', '/')
        $dest = Join-Path $stage "assets/$dir/$rel"
        New-Item -ItemType Directory -Force (Split-Path $dest -Parent) | Out-Null
        Copy-Item $_.FullName $dest
    }
}
# License texts of every linked crate and bundled font, installed next to the exes.
Run powershell @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', (Join-Path $PSScriptRoot 'third-party-notices.ps1'), '-OutFile', (Join-Path $stage 'THIRD_PARTY_LICENSES.txt'))

# --- Installer ---------------------------------------------------------------------------
# Contract with installer/desktop-companions.iss: /DAppVersion, /DBinDir (the staged
# exes, assets and THIRD_PARTY_LICENSES.txt), /DOutDir; it writes DesktopCompanions-Setup-<version>.exe and
# understands /RELAUNCH=1 (start the pets again after a silent update, as rift does).
Run $Iscc @("/DAppVersion=$Version", "/DBinDir=$stage", "/DOutDir=$dist", $iss)
if (-not (Test-Path $setup)) { Fail "Inno Setup did not write $setup" }

if ($NoSign) {
    Write-Host ""
    Write-Host "Unsigned test build (no manifest, not for release):" -ForegroundColor Yellow
    Get-Item $setup | ForEach-Object { "  {0}  ({1:N0} bytes)" -f $_.Name, $_.Length }
    exit 0
}

# --- Sign ------------------------------------------------------------------------------
$hash = (Get-FileHash -Algorithm SHA256 $setup).Hash.ToLowerInvariant()
# Exactly one line with LF, no BOM: the updater compares the whole text.
[System.IO.File]::WriteAllText($manifest, "$Namespace $Version $hash`n", (New-Object System.Text.UTF8Encoding $false))
Run $SshKeygen @('-Y', 'sign', '-f', $Key, '-n', $Namespace, $manifest)

# Verify with the embedded public key, exactly like the updater does.
$allowed = Join-Path $dist 'allowed_signers'
[System.IO.File]::WriteAllText($allowed, "$Namespace $embedded`n", (New-Object System.Text.UTF8Encoding $false))
# stdin straight from the file: a PowerShell pipe would add a line break.
$p = Start-Process $SshKeygen -ArgumentList @('-Y', 'verify', '-f', "`"$allowed`"", '-I', $Namespace, '-n', $Namespace, '-s', "`"$sig`"") `
    -RedirectStandardInput $manifest -NoNewWindow -Wait -PassThru
if ($p.ExitCode -ne 0) { Fail "Signature check failed" }
Remove-Item $allowed

Write-Host ""
Write-Host "Ready in dist/:" -ForegroundColor Green
Get-Item $setup, $manifest, $sig | ForEach-Object { "  {0}  ({1:N0} bytes)" -f $_.Name, $_.Length }

# --- Upload (optional) ---------------------------------------------------------------
if ($Upload) {
    $tag = "v$Version"
    gh release view $tag *> $null
    if ($LASTEXITCODE -ne 0) { Fail "Release $tag does not exist. Create it first: gh release create $tag --generate-notes" }
    Run gh @('release', 'upload', $tag, $setup, $manifest, $sig)
    Write-Host "Uploaded to $tag." -ForegroundColor Green
}

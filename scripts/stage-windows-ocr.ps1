param(
    [Parameter(Mandatory = $true)][string]$VcpkgExecutable,
    [Parameter(Mandatory = $true)][string]$InstallDirectory,
    [ValidateSet("x64", "arm64")][string]$Architecture = "x64"
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
[Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)
$root = Split-Path -Parent $PSScriptRoot
$engine = Join-Path $root 'src-tauri/ocr/engine'
$data = Join-Path $root 'src-tauri/ocr/tessdata'
$fixture = Join-Path $root 'src-tauri/fixtures/ocr-demo.png'
$triplet = "$Architecture-windows-static"
$hostTriplet = "$Architecture-windows"
$cache = Join-Path $root '.ci-cache/vcpkg'
New-Item -ItemType Directory -Force -Path $cache, $engine | Out-Null
$env:VCPKG_BINARY_SOURCES = "clear;files,$cache,readwrite"
$env:VCPKG_DISABLE_METRICS = '1'
& $VcpkgExecutable install "--x-manifest-root=$root" "--x-install-root=$InstallDirectory" "--overlay-triplets=$root/scripts/vcpkg-triplets" "--triplet=$triplet" "--host-triplet=$hostTriplet" '--disable-metrics'
if ($LASTEXITCODE -ne 0) { throw 'OCR dependencies did not build.' }
$installed = Join-Path $InstallDirectory $triplet
$staged = Join-Path $engine 'tesseract.exe'
Copy-Item -LiteralPath (Join-Path $installed 'tools/tesseract/tesseract.exe') -Destination $staged
$notices = Join-Path $engine 'licenses'
New-Item -ItemType Directory -Force -Path $notices | Out-Null
Get-ChildItem -LiteralPath (Join-Path $installed 'share') -Directory | ForEach-Object {
    $source = Join-Path $_.FullName 'copyright'
    if (Test-Path -LiteralPath $source -PathType Leaf) {
        Copy-Item -LiteralPath $source -Destination (Join-Path $notices ($_.Name + '.txt'))
    }
}
foreach ($required in @('tesseract.txt','leptonica.txt')) {
    if (-not (Test-Path -LiteralPath (Join-Path $notices $required) -PathType Leaf)) {
        throw "Missing redistribution notice: $required"
    }
}
'Built from the vcpkg.json revision without network or archive support.' |
    Set-Content -LiteralPath (Join-Path $engine 'BUILD.txt') -Encoding utf8
$savedPath = $env:Path
$env:Path = "$env:SystemRoot\System32;$env:SystemRoot"
try {
    & $staged --version
    if ($LASTEXITCODE -ne 0) { throw 'Bundled executable could not run independently.' }
    $recognized = (& $staged $fixture stdout --tessdata-dir $data -l tur+eng --psm 11) -join [Environment]::NewLine
    if ($LASTEXITCODE -ne 0 -or -not $recognized.Contains('English: Capture the moment.') -or -not $recognized.Contains('Sağlıklı')) {
        throw "Bundled bilingual OCR check failed: $recognized"
    }
    Write-Host 'Bundled OCR recognized Turkish and English without a system Tesseract.'
} finally {
    $env:Path = $savedPath
}

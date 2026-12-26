param(
    [Parameter(Mandatory = $true)][string]$VcpkgExecutable,
    [Parameter(Mandatory = $true)][string]$InstallDirectory,
    [ValidateSet("x64", "arm64")][string]$Architecture = "x64",
    [switch]$DependenciesOnly
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
[Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)
$root = Split-Path -Parent $PSScriptRoot
$engine = Join-Path $root 'src-tauri/ocr/engine'
$data = Join-Path $root 'src-tauri/ocr/tessdata'
$triplet = "$Architecture-windows-static"
$hostTriplet = "$Architecture-windows"
$cache = Join-Path $root '.ci-cache/vcpkg'
New-Item -ItemType Directory -Force -Path $cache, $engine | Out-Null
$env:VCPKG_BINARY_SOURCES = "clear;files,$cache,readwrite"
$env:VCPKG_DISABLE_METRICS = '1'
$manifestRoot = $root
if ($DependenciesOnly) {
    # Keep the identical baseline, triplet, versions and feature selection, but
    # postpone the final Tesseract port so this cold build fits the CI deadline.
    $manifestRoot = Join-Path ([IO.Path]::GetTempPath()) ('capture-ocr-base-' + [guid]::NewGuid())
    New-Item -ItemType Directory -Path $manifestRoot | Out-Null
}
try {
    if ($DependenciesOnly) {
        $manifest = Get-Content -Raw (Join-Path $root 'vcpkg.json') | ConvertFrom-Json
        $manifest.dependencies = @($manifest.dependencies | Where-Object { $_.name -ne 'tesseract' })
        # Tesseract requests Leptonica's defaults even though our direct
        # manifest entry disables them. Preserve this transitive feature union.
        $leptonica = $manifest.dependencies | Where-Object { $_.name -eq 'leptonica' }
        if (!$leptonica) { throw 'Missing OCR base dependencies.' }
        $leptonica.'default-features' = $true
        $manifest | ConvertTo-Json -Depth 10 | Set-Content -Encoding utf8 (Join-Path $manifestRoot 'vcpkg.json')
    }
    & $VcpkgExecutable install "--x-manifest-root=$manifestRoot" "--x-install-root=$InstallDirectory" "--overlay-triplets=$root/scripts/vcpkg-triplets" "--triplet=$triplet" "--host-triplet=$hostTriplet" '--disable-metrics'
    if ($LASTEXITCODE -ne 0) { throw 'OCR dependencies did not build.' }
} finally {
    if ($DependenciesOnly) { Remove-Item -LiteralPath $manifestRoot -Recurse -Force }
}
if ($DependenciesOnly) { return }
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
foreach ($model in @('eng', 'tur')) {
    $file = Get-Item -LiteralPath (Join-Path $data "$model.traineddata") -ErrorAction SilentlyContinue
    if (-not $file -or $file.PSIsContainer -or $file.Length -eq 0) {
        throw "Missing OCR language file: $model.traineddata"
    }
}
$nodeExecutable = (Get-Command node -ErrorAction Stop).Source
$savedPath = $env:Path
$env:Path = "$env:SystemRoot\System32;$env:SystemRoot"
try {
    & $nodeExecutable (Join-Path $root 'scripts/check-ocr-version.mjs') $staged
    if ($LASTEXITCODE -ne 0) { throw 'Bundled OCR engine versions could not be verified.' }
    Write-Host 'The bundled OCR engine launches without a system installation.'
} finally {
    $env:Path = $savedPath
}

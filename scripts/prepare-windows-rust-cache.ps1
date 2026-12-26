$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
if ($env:GITHUB_ACTIONS -ne 'true') { throw 'Run dependency preparation in a disposable Actions checkout.' }
if ($env:RUST_TARGET -notin @('x86_64-pc-windows-msvc','aarch64-pc-windows-msvc')) {
    throw 'Unsupported Windows Rust target.'
}
$cargo = (Get-Command cargo -ErrorAction Stop).Source
$build = Start-Process -FilePath $cargo -ArgumentList @(
    '+stable','build','--release','--locked','--manifest-path','src-tauri/Cargo.toml',
    '--target',$env:RUST_TARGET,'--features','custom-protocol'
) -NoNewWindow -PassThru
try {
    # Leave time to save completed dependency objects before the five-minute
    # job deadline. Cargo verifies fingerprints on the next preparation run.
    if ($build.WaitForExit(145000)) {
        if ($build.ExitCode -ne 0) { throw "Rust dependency build failed (exit $($build.ExitCode))." }
        'complete=true' >> $env:GITHUB_OUTPUT
    } else {
        # Terminate compiler descendants before archiving the dependency cache.
        & taskkill.exe /PID $build.Id /T /F
        if ($LASTEXITCODE -ne 0 -or !$build.WaitForExit(10000)) {
            throw 'Could not stop the Rust dependency build safely.'
        }
        'complete=false' >> $env:GITHUB_OUTPUT
        Write-Host 'Rust preparation reached its time budget; save only a partial cache.'
    }
} finally {
    $build.Dispose()
}

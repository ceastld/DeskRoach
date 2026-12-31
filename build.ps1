# Windows x64 release with the C runtime linked in and machine-local build
# paths remapped in Rust panic messages. Run from a Visual Studio / SDK host.
param([switch]$SpiderPreview, [switch]$InsectPreview)

$ErrorActionPreference = 'Stop'
$oldFlags = $env:CARGO_ENCODED_RUSTFLAGS
Push-Location -LiteralPath $PSScriptRoot
try {
    $flags = @('-C','target-feature=+crt-static')
    foreach ($root in @($env:USERPROFILE, $env:CARGO_HOME, $PSScriptRoot)) {
        if ($root) { $flags += "--remap-path-prefix=$root=/build" }
    }
    $env:CARGO_ENCODED_RUSTFLAGS = $flags -join [char]31
    if ($SpiderPreview -and $InsectPreview) { throw 'Choose a single preview.' }
    $features = @()
    if ($SpiderPreview) { $features += '--features', 'spider-preview' }
    if ($InsectPreview) { $features += '--features', 'insect-preview' }
    cargo build --release --locked --bin deskroach @features
    if ($LASTEXITCODE) { throw 'Cargo release build failed.' }
    $exe = Get-Item -LiteralPath 'target/release/deskroach.exe'
    if ($exe.Attributes -band 0x441400) { throw 'The release must be a local file.' }
    Get-FileHash -LiteralPath $exe.FullName -Algorithm SHA256
}
finally {
    $env:CARGO_ENCODED_RUSTFLAGS = $oldFlags
    Pop-Location
}

# Build a portable pair from one Rust binary. No installation or registry writes.
[CmdletBinding()]
param()

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

Push-Location -LiteralPath $PSScriptRoot
$priorFlags = $env:CARGO_ENCODED_RUSTFLAGS
try {
    $cargo = Get-Command cargo.exe -CommandType Application -ErrorAction SilentlyContinue |
        Select-Object -First 1 -ExpandProperty Source
    if (-not $cargo) {
        $cargo = Join-Path $HOME '.cargo\bin\cargo.exe'
    }
    if (-not (Test-Path -LiteralPath $cargo -PathType Leaf)) {
        throw 'Install the stable Rust MSVC toolchain and the Windows SDK before building.'
    }

    # Rust panic locations can otherwise include the builder's absolute home
    # directory. Encoded flags preserve spaces in paths, including CARGO_HOME.
    $cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $HOME '.cargo' }
    $flags = @(
        '-Ctarget-feature=+crt-static'
        "--remap-path-prefix=$HOME=/home"
        "--remap-path-prefix=$cargoHome=/cargo"
        "--remap-path-prefix=$PSScriptRoot=."
    )
    if ($priorFlags) { $flags = @($priorFlags) + $flags }
    $env:CARGO_ENCODED_RUSTFLAGS = $flags -join [char]31
    & $cargo build --locked --release --bin nocturne --target-dir target
    if ($LASTEXITCODE -ne 0) { throw 'Cargo build failed.' }

    $out = Join-Path $PSScriptRoot 'dist'
    New-Item -ItemType Directory -Path $out -Force | Out-Null
    $files = 'Nocturne.exe', 'Nocturne.scr', 'Quick start.txt', 'LICENSE', 'THIRD-PARTY-NOTICES.txt'
    foreach ($file in $files) {
        $source = if ($file -like 'Nocturne.*') { 'target\release\nocturne.exe' } else { $file }
        Copy-Item -LiteralPath $source -Destination (Join-Path $out $file) -Force
    }
    $paths = $files | ForEach-Object { Join-Path $out $_ }
    $archive = Join-Path $out 'Nocturne-Windows-x64.zip'
    Compress-Archive -LiteralPath $paths -DestinationPath $archive -CompressionLevel Optimal -Force
    $sources = '.cargo', '.gitattributes', 'assets', 'docs', 'examples', 'src', 'tests', 'build.rs', 'Cargo.toml',
        'Cargo.lock', 'package.ps1', '.gitignore', 'Quick start.txt', 'LICENSE', 'THIRD-PARTY-NOTICES.txt',
        'README.md', 'VERIFICATION.md'
    $sourceArchive = Join-Path $out 'Nocturne-source.zip'
    Compress-Archive -LiteralPath $sources -DestinationPath $sourceArchive -CompressionLevel Optimal -Force
    Get-Item -LiteralPath ($paths + $archive + $sourceArchive) | Select-Object Name, Length
}
finally {
    $env:CARGO_ENCODED_RUSTFLAGS = $priorFlags
    Pop-Location
}

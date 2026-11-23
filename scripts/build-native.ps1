param([ValidateSet('Linux','Windows')][string]$Platform = 'Linux', [switch]$SkipBuild)
$ErrorActionPreference = 'Stop'
$projectRoot = Split-Path -Parent $PSScriptRoot
$outputDir = Join-Path $projectRoot ".tmp/native-preview/$($Platform.ToLowerInvariant())"
function Check-Exit([string]$step) { if ($LASTEXITCODE -ne 0) { throw "$step failed with exit $LASTEXITCODE" } }
if ($Platform -eq 'Linux') {
    if (-not $SkipBuild) {
        & docker build --target native-preview -f (Join-Path $projectRoot 'docker/Dockerfile') -t duplicate-hunter-native-preview:local $projectRoot
        Check-Exit 'Native Linux preview build'
    }
    $containerName = 'duplicate-hunter-native-export-' + [guid]::NewGuid().ToString('N')
    try {
        & docker create --name $containerName --network none --read-only --cap-drop ALL --security-opt no-new-privileges --user 10001:10001 duplicate-hunter-native-preview:local | Out-Null
        Check-Exit 'Create stopped export container'
        New-Item -ItemType Directory -Force -Path $outputDir | Out-Null
        & docker cp "${containerName}:/opt/native-preview/bin/." $outputDir
        Check-Exit 'Export native Linux binaries'
    }
    finally { & docker rm $containerName | Out-Null }
    $binaries = @('dphunt','duplicate-hunter-desktop')
}
else {
    if ($SkipBuild) { throw '-SkipBuild only exports an already current Linux preview image.' }
    if ([Environment]::OSVersion.Platform -ne [PlatformID]::Win32NT) { throw 'Windows preview builds require Windows with MSVC. WSL builds Linux applications.' }
    foreach ($tool in 'rustup','cargo','rustc','node','npm') {
        if (-not (Get-Command $tool -ErrorAction SilentlyContinue)) { throw "Missing $tool. This script never installs host tools. See docs/NATIVE_PREVIEW.md." }
    }
    Push-Location $projectRoot
    $previousTarget = $env:CARGO_TARGET_DIR
    $previousToolchain = $env:RUSTUP_TOOLCHAIN
    try {
        $toolchain = '1.100.0-x86_64-pc-windows-msvc'
        $installedToolchains = & rustup toolchain list
        Check-Exit 'Installed Rust toolchains'
        if (-not ($installedToolchains -match ('^' + [regex]::Escape($toolchain) + '(\s|$)'))) { throw "Install $toolchain separately before building. This script never installs host tools." }
        # An explicit installed override avoids rust-toolchain.toml auto-installing components.
        $env:RUSTUP_TOOLCHAIN = $toolchain
        $nodeVersion = & node --version
        Check-Exit 'Node version check'
        if ($nodeVersion -ne 'v26.13.0') { throw 'Use project Node 26.13.0 for the Windows preview build.' }
        $rustHost = & rustc -vV
        Check-Exit 'Rust toolchain check'
        if (-not ($rustHost -match '^host: x86_64-pc-windows-msvc$')) { throw 'Use the x86_64-pc-windows-msvc Rust toolchain and Visual Studio C++ build tools.' }
        & npm --prefix apps/desktop ci --ignore-scripts --no-audit --no-fund
        Check-Exit 'Frontend dependencies'
        & npm --prefix apps/desktop run lint
        Check-Exit 'Frontend lint'
        & npm --prefix apps/desktop run build
        Check-Exit 'Frontend build'
        $env:CARGO_TARGET_DIR = Join-Path $projectRoot '.tmp/native-target/windows'
        & cargo build --release --locked -p dphunt -p duplicate-hunter-desktop --features dphunt/native-app,duplicate-hunter-desktop/native-app
        Check-Exit 'Native Windows build'
        New-Item -ItemType Directory -Force -Path $outputDir | Out-Null
        $binaries = @('dphunt.exe','duplicate-hunter-desktop.exe')
        foreach ($name in $binaries) { Copy-Item -LiteralPath (Join-Path $env:CARGO_TARGET_DIR "release/$name") -Destination (Join-Path $outputDir $name) }
    }
    finally { $env:CARGO_TARGET_DIR = $previousTarget; $env:RUSTUP_TOOLCHAIN = $previousToolchain; Pop-Location }
}
$checksums = foreach ($name in $binaries) { $hash = Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $outputDir $name); "$($hash.Hash.ToLowerInvariant())  $name" }
[IO.File]::WriteAllLines((Join-Path $outputDir 'SHA256SUMS.txt'), $checksums, [Text.UTF8Encoding]::new($false))
Copy-Item -LiteralPath (Join-Path $projectRoot 'docs/NATIVE_PREVIEW.md') -Destination (Join-Path $outputDir 'NATIVE_PREVIEW.md')
Write-Output "Native $Platform preview exported to $outputDir. No application was started."

# Deliberately refuses local and self-hosted execution before creating any files.
$ErrorActionPreference = 'Stop'
if ([Environment]::OSVersion.Platform -ne [PlatformID]::Win32NT -or $env:GITHUB_ACTIONS -ne 'true' -or $env:RUNNER_OS -ne 'Windows' -or $env:RUNNER_ENVIRONMENT -ne 'github-hosted') {
    throw 'Windows validation requires a disposable GitHub-hosted Windows VM. Personal hosts and self-hosted runners are not permitted.'
}
if ($env:GITHUB_RUN_ID -notmatch '^\d+$' -or $env:GITHUB_RUN_ATTEMPT -notmatch '^\d+$' -or -not [IO.Path]::IsPathRooted($env:RUNNER_TEMP)) { throw 'Invalid hosted runner identity or temp directory.' }
$PSNativeCommandUseErrorActionPreference = $false # Expected nonzero guard exits are checked explicitly.
$projectRoot = Split-Path -Parent $PSScriptRoot
$runnerBase = [IO.Path]::GetFullPath($env:RUNNER_TEMP)
$testRoot = [IO.Path]::GetFullPath((Join-Path $runnerBase "duplicate-hunter-$($env:GITHUB_RUN_ID)-$($env:GITHUB_RUN_ATTEMPT)"))
if ([IO.Path]::GetDirectoryName($testRoot) -ne $runnerBase.TrimEnd('\')) { throw 'Test directory must be a direct child of RUNNER_TEMP.' }
if (Test-Path -LiteralPath $testRoot) { throw 'Refusing to reuse an existing Windows test directory.' }
foreach ($name in 'fixtures','state','tmp','screenshots','evidence') { New-Item -ItemType Directory -Path (Join-Path $testRoot $name) -Force | Out-Null }
[IO.File]::WriteAllText((Join-Path $testRoot 'isolated-run.txt'), "$($env:GITHUB_RUN_ID):$($env:GITHUB_RUN_ATTEMPT)", [Text.UTF8Encoding]::new($false))
$env:DH_WINDOWS_ROOT = $testRoot
if ($env:GITHUB_ENV) { [IO.File]::AppendAllText($env:GITHUB_ENV, "DH_WINDOWS_ROOT=$testRoot`n", [Text.UTF8Encoding]::new($false)) }
$env:DUPLICATE_HUNTER_SANDBOX = '1'
$env:TEMP = Join-Path $testRoot 'tmp'
$env:TMP = $env:TEMP
$env:DH_ARTIFACTS_DIR = Join-Path $testRoot 'screenshots'
$env:DH_FIXTURE_BASE = Join-Path $testRoot 'fixtures'
$env:DH_STATE_BASE = Join-Path $testRoot 'state'
$env:DH_NATIVE_FIXTURE = Join-Path $env:DH_FIXTURE_BASE 'desktop-demo'
$env:DH_LARGE_FIXTURE = Join-Path $env:DH_FIXTURE_BASE 'desktop-large'
$env:DUPLICATE_HUNTER_ACCEPTANCE_OUTPUT = Join-Path $testRoot 'evidence/windows.json'
$env:CARGO_TARGET_DIR = Join-Path $testRoot 'target'
$env:CARGO_PROFILE_DEV_DEBUG = '0'
$env:CARGO_BUILD_JOBS = '4'
function Check-Exit([string]$step) { if ($LASTEXITCODE -ne 0) { throw "$step failed with exit $LASTEXITCODE" } }
Push-Location $projectRoot
$driver = $null
try {
    python -m pip install --only-binary=:all: --require-hashes -r ci/windows-requirements.txt
    Check-Exit 'Pinned Windows test dependency installation'
    python docker/desktop-fixtures.py
    Check-Exit 'Synthetic fixture creation'
    npm --prefix apps/desktop ci --ignore-scripts --no-audit --no-fund
    Check-Exit 'Frontend dependencies'
    npm --prefix apps/desktop run lint
    Check-Exit 'Frontend lint'
    npm --prefix apps/desktop run build
    Check-Exit 'Frontend build'
    cargo fmt --all --check
    Check-Exit 'Rust formatting'
    cargo build --locked -p dphunt
    Check-Exit 'Default Windows CLI build'
    $env:DH_CLI_BINARY = Join-Path $env:CARGO_TARGET_DIR 'debug/dphunt.exe'
    & $env:DH_CLI_BINARY scan $env:DH_NATIVE_FIXTURE *> (Join-Path $testRoot 'default-guard.log')
    if ($LASTEXITCODE -ne 4 -or -not (Select-String -LiteralPath (Join-Path $testRoot 'default-guard.log') -Pattern 'Docker-Sandbox' -Quiet)) { throw 'Default Windows binary must reject non-Docker execution through its sandbox guard.' }
    cargo test --locked -p dh-core -p dh-app -p dh-data -p dh-treemap
    Check-Exit 'Native shared Rust and filesystem tests'
    cargo test --locked -p dh-runtime --features hosted-windows-tests
    Check-Exit 'Native Windows state-boundary tests'
    cargo build --locked -p dphunt --features hosted-windows-tests
    Check-Exit 'Isolated Windows CLI build'
    python ci/windows-cli.py
    Check-Exit 'Native CLI checks'
    python ci/windows-tui.py
    Check-Exit 'Native ConPTY checks'
    cargo build --workspace --locked --features dphunt/hosted-windows-tests,duplicate-hunter-desktop/hosted-windows-tests
    Check-Exit 'Isolated Windows application build'
    cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
    Check-Exit 'Native Windows Clippy'
    cargo install tauri-driver --version 2.1.0 --locked
    Check-Exit 'Pinned native desktop driver'
    $edgeDriver = Join-Path $env:EDGEWEBDRIVER 'msedgedriver.exe'
    if (-not (Test-Path -LiteralPath $edgeDriver)) { throw 'Hosted image must provide Microsoft Edge Driver.' }
    $edge = Join-Path ${env:ProgramFiles(x86)} 'Microsoft/Edge/Application/msedge.exe'
    $browserVersion = [Diagnostics.FileVersionInfo]::GetVersionInfo($edge).ProductVersion
    $driverVersion = (& $edgeDriver --version) -replace '^.*?(\d+\.\d+\.\d+\.\d+).*$', '$1'
    $browserBuild = ($browserVersion -split '\.')[0..2] -join '.'
    $driverBuild = ($driverVersion -split '\.')[0..2] -join '.'
    if ($browserBuild -ne $driverBuild) { throw 'Hosted Edge and driver versions do not match.' }
    $env:DH_NATIVE_BINARY = Join-Path $env:CARGO_TARGET_DIR 'debug/duplicate-hunter-desktop.exe'
    $driverCommand = (Get-Command tauri-driver).Source
    $driver = Start-Process -FilePath $driverCommand -ArgumentList @('--native-driver',('"'+$edgeDriver+'"')) -PassThru -WindowStyle Hidden -RedirectStandardOutput (Join-Path $testRoot 'tauri-driver.log') -RedirectStandardError (Join-Path $testRoot 'tauri-driver-error.log')
    for ($attempt = 0; $attempt -lt 100; $attempt++) {
        try { $connection = [Net.Sockets.TcpClient]::new('127.0.0.1',4444); $connection.Dispose(); break } catch { Start-Sleep -Milliseconds 100 }
    }
    python docker/desktop-native-test.py
    Check-Exit 'Native Tauri/WebView2 checks'
    $evidencePath = Join-Path $projectRoot '.tmp/platform-evidence'
    New-Item -ItemType Directory -Path $evidencePath -Force | Out-Null
    Copy-Item -LiteralPath $env:DUPLICATE_HUNTER_ACCEPTANCE_OUTPUT -Destination (Join-Path $evidencePath 'windows.json')
    Write-Output 'PASS: native Windows validation on disposable hosted VM completed.'
}
finally {
    if ($driver -and -not $driver.HasExited) { Stop-Process -Id $driver.Id -ErrorAction SilentlyContinue }
    Pop-Location
    # Keep the synthetic evidence for artifact upload. The hosted VM is discarded
    # after the job; no recursive deletion or persistent runner is used here.
}

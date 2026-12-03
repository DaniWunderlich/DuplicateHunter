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
function Get-WebViewVersion {
    foreach ($key in @('HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}', 'HKCU:\Software\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}')) {
        $version = (Get-ItemProperty -LiteralPath $key -ErrorAction SilentlyContinue).pv
        if ($version -match '^\d+\.\d+\.\d+\.\d+$' -and [version]$version -gt [version]'0.0.0.0') { return $version }
    }
    return $null
}
function Assert-MicrosoftSignature([string]$path) {
    $signature = Get-AuthenticodeSignature -LiteralPath $path
    if ($signature.Status -ne 'Valid' -or $signature.SignerCertificate.Subject -notmatch 'O=Microsoft Corporation') { throw "Invalid Microsoft signature: $path" }
}
Push-Location $projectRoot
$driver = $null
$application = $null
try {
    # Edge Stable is not a WebView2 Runtime. Prepare only this disposable VM.
    $runtimeVersion = Get-WebViewVersion
    if (-not $runtimeVersion) {
        $bootstrap = Join-Path $testRoot 'MicrosoftEdgeWebview2Setup.exe'
        Invoke-WebRequest -Uri 'https://go.microsoft.com/fwlink/p/?LinkId=2124703' -OutFile $bootstrap
        Assert-MicrosoftSignature $bootstrap
        $installer = Start-Process -FilePath $bootstrap -ArgumentList @('/silent','/install') -Wait -PassThru -WindowStyle Hidden
        if ($installer.ExitCode -ne 0) { throw "WebView2 bootstrap failed: $($installer.ExitCode)" }
        $runtimeVersion = Get-WebViewVersion
        if (-not $runtimeVersion) { throw 'WebView2 Runtime is still missing after setup.' }
    }
    $edgeDriver = Join-Path $env:EDGEWEBDRIVER 'msedgedriver.exe'
    if (-not (Test-Path -LiteralPath $edgeDriver)) { throw 'Hosted image must provide Microsoft Edge Driver.' }
    $driverVersion = (& $edgeDriver --version) -replace '^.*?(\d+\.\d+\.\d+\.\d+).*$', '$1'
    $runtimeBuild = ($runtimeVersion -split '\.')[0..2] -join '.'
    $driverBuild = ($driverVersion -split '\.')[0..2] -join '.'
    if ($runtimeBuild -ne $driverBuild) {
        $archive = Join-Path $testRoot 'edgedriver.zip'
        $driverDirectory = Join-Path $testRoot 'webdriver'
        Invoke-WebRequest -Uri "https://msedgedriver.microsoft.com/$runtimeVersion/edgedriver_win64.zip" -OutFile $archive
        Expand-Archive -LiteralPath $archive -DestinationPath $driverDirectory
        $edgeDriver = Join-Path $driverDirectory 'msedgedriver.exe'
        Assert-MicrosoftSignature $edgeDriver
        $driverVersion = (& $edgeDriver --version) -replace '^.*?(\d+\.\d+\.\d+\.\d+).*$', '$1'
        if ((($driverVersion -split '\.')[0..2] -join '.') -ne $runtimeBuild) { throw 'WebView2 Runtime and downloaded driver versions do not match.' }
    }
    Write-Output "WebView2 Runtime: $runtimeVersion; Edge Driver: $driverVersion"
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
    $env:DH_NATIVE_BINARY = Join-Path $env:CARGO_TARGET_DIR 'debug/duplicate-hunter-desktop.exe'
    if (-not (Test-Path -LiteralPath $env:DH_NATIVE_BINARY)) { throw 'Native desktop executable is missing.' }
    $env:DH_NATIVE_DEBUGGER = '127.0.0.1:9222'
    $env:WEBVIEW2_USER_DATA_FOLDER = Join-Path $testRoot 'state/webview'
    $env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = '--remote-debugging-port=9222 --enable-logging --log-file="' + (Join-Path $testRoot 'webview2.log') + '"'
    $application = Start-Process -FilePath $env:DH_NATIVE_BINARY -PassThru -WindowStyle Hidden -RedirectStandardOutput (Join-Path $testRoot 'application.log') -RedirectStandardError (Join-Path $testRoot 'application-error.log')
    $debuggerReady = $false
    for ($attempt = 0; $attempt -lt 150; $attempt++) {
        if ($application.HasExited) { throw "Native application exited at startup: $($application.ExitCode). $(Get-Content -Raw -LiteralPath (Join-Path $testRoot 'application-error.log'))" }
        try {
            $version = Invoke-RestMethod -Uri 'http://127.0.0.1:9222/json/version' -TimeoutSec 2
            if ($version.webSocketDebuggerUrl) { $debuggerReady = $true; break }
        } catch { Start-Sleep -Milliseconds 200 }
    }
    if (-not $debuggerReady) { throw 'Native WebView2 debugging endpoint did not become ready.' }
    $driver = Start-Process -FilePath $edgeDriver -ArgumentList @('--port=4444','--verbose',('--log-path="'+(Join-Path $testRoot 'webdriver.log')+'"')) -PassThru -WindowStyle Hidden -RedirectStandardOutput (Join-Path $testRoot 'webdriver-output.log') -RedirectStandardError (Join-Path $testRoot 'webdriver-error.log')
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
catch {
    # Capture only the throwaway VM's synthetic desktop, including startup errors.
    try {
        Add-Type -AssemblyName System.Windows.Forms, System.Drawing
        $bounds = [Windows.Forms.Screen]::PrimaryScreen.Bounds
        $bitmap = [Drawing.Bitmap]::new($bounds.Width, $bounds.Height)
        $graphics = [Drawing.Graphics]::FromImage($bitmap)
        try {
            $graphics.CopyFromScreen($bounds.Location, [Drawing.Point]::Empty, $bounds.Size)
            $bitmap.Save((Join-Path $testRoot 'screenshots/desktop-failure.png'))
        } finally { $graphics.Dispose(); $bitmap.Dispose() }
    } catch { Write-Warning "Could not capture isolated Windows desktop: $_" }
    throw
}
finally {
    if ($driver -and -not $driver.HasExited) { Stop-Process -Id $driver.Id -ErrorAction SilentlyContinue }
    if ($application -and -not $application.HasExited) { Stop-Process -Id $application.Id -ErrorAction SilentlyContinue }
    Pop-Location
    # Keep the synthetic evidence for artifact upload. The hosted VM is discarded
    # after the job; no recursive deletion or persistent runner is used here.
}

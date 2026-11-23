param([switch]$SkipBuild, [switch]$ExportScreenshots, [switch]$ExportEvidence, [switch]$NativePreview)
$ErrorActionPreference = 'Stop'
$projectRoot = Split-Path -Parent $PSScriptRoot
$containerName = 'duplicate-hunter-desktop-check-' + [guid]::NewGuid().ToString('N')
$composeArgs = @('compose', '-f', (Join-Path $projectRoot 'compose.yaml'), '-f', (Join-Path $projectRoot 'compose.desktop.yaml'))
if ($NativePreview) {
    if ($ExportEvidence) { throw 'The native preview is a separate product-flow check; use the standard desktop suite for platform evidence.' }
    $composeArgs += @('-f', (Join-Path $projectRoot 'compose.native.yaml'))
}
if (-not $SkipBuild) {
    & docker @composeArgs build dev
    if ($LASTEXITCODE -ne 0) { throw 'Desktop image build failed.' }
}
try {
    & docker @composeArgs run -d --no-deps --name $containerName dev sleep infinity
    if ($LASTEXITCODE -ne 0) { throw 'Cannot start desktop test container.' }
    $testScript = if ($NativePreview) { '/opt/sandbox/native-tests.sh' } else { '/opt/sandbox/desktop-tests.sh' }
    & docker exec $containerName bash $testScript
    $testExit = $LASTEXITCODE
    $raw = & docker inspect $containerName
    if ($LASTEXITCODE -ne 0) { throw 'Cannot inspect desktop isolation.' }
    $container = ($raw | ConvertFrom-Json)[0]
    if ($container.Config.User -ne '10001:10001' -or -not $container.HostConfig.ReadonlyRootfs) { throw 'Desktop must be non-root with read-only root filesystem.' }
    if ($container.HostConfig.NetworkMode -ne 'none' -or $container.HostConfig.Privileged -or $container.HostConfig.CapAdd) { throw 'Unexpected desktop network or privileges.' }
    if ('ALL' -notin $container.HostConfig.CapDrop -or 'no-new-privileges:true' -notin $container.HostConfig.SecurityOpt) { throw 'Desktop security settings missing.' }
    if ($container.HostConfig.Binds -or @($container.Mounts | Where-Object { $_ -and $_.Type -ne 'tmpfs' }).Count -gt 0) { throw 'Desktop host mounts and volumes are forbidden.' }
    if ($container.HostConfig.PortBindings -and @($container.HostConfig.PortBindings.PSObject.Properties).Count -gt 0) { throw 'Published desktop ports are forbidden.' }
    Write-Output 'PASS: desktop Docker inspection confirms non-root, no host mounts, volumes, network or published ports.'
    if ($ExportEvidence) {
        $evidencePath = Join-Path $projectRoot '.tmp/platform-evidence'
        New-Item -ItemType Directory -Force -Path $evidencePath | Out-Null
        $evidence = & docker exec $containerName base64 /workspace/acceptance/linux.json
        if ($LASTEXITCODE -ne 0) { throw 'Linux acceptance evidence is missing.' }
        [IO.File]::WriteAllBytes((Join-Path $evidencePath 'linux.json'), [Convert]::FromBase64String(($evidence -join '')))
    }
    if ($ExportScreenshots) {
        $outputPath = Join-Path $projectRoot $(if ($NativePreview) { '.tmp/native-screenshots' } else { '.tmp/desktop-screenshots' })
        New-Item -ItemType Directory -Force -Path $outputPath | Out-Null
        # Docker's archive API does not reliably expose tmpfs contents. Read only
        # our generated PNGs from the running container, without mounting a host path.
        $screenshots = @(& docker exec $containerName find /workspace/screenshots -maxdepth 1 -type f -name '*.png')
        if ($LASTEXITCODE -ne 0) { throw 'Cannot enumerate generated screenshots.' }
        foreach ($screenshot in $screenshots) {
            $encoded = & docker exec $containerName base64 $screenshot
            if ($LASTEXITCODE -ne 0) { throw 'Screenshot export failed.' }
            $imageBytes = [Convert]::FromBase64String(($encoded -join ''))
            [IO.File]::WriteAllBytes((Join-Path $outputPath ([IO.Path]::GetFileName($screenshot))), $imageBytes)
        }
    }
    if ($testExit -ne 0) {
        & docker exec $containerName test -f /workspace/tauri-driver.log
        if ($LASTEXITCODE -eq 0) {
            $driverLog = & docker exec $containerName cat /workspace/tauri-driver.log
            if ($LASTEXITCODE -eq 0) { Set-Content -Path (Join-Path $projectRoot '.tmp/tauri-driver.log') -Value $driverLog -Encoding utf8 }
        }
        throw 'Desktop tests failed.'
    }
}
finally {
    & docker rm -f $containerName
    if ($LASTEXITCODE -ne 0) { Write-Warning "Could not remove $containerName" }
}

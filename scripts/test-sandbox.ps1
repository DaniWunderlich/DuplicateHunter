param([switch]$SkipBuild, [switch]$Application)
$ErrorActionPreference = 'Stop'
$projectRoot = Split-Path -Parent $PSScriptRoot
$containerName = 'duplicate-hunter-check-' + [guid]::NewGuid().ToString('N')
$composeArgs = @('compose', '-f', (Join-Path $projectRoot 'compose.yaml'))

if (-not $SkipBuild) {
    & docker @composeArgs build dev
    if ($LASTEXITCODE -ne 0) { throw 'Sandbox image build failed.' }
}

try {
    if ($Application) {
        & docker @composeArgs run --no-deps --name $containerName dev bash /opt/sandbox/run-tests.sh
    } else {
        & docker @composeArgs run --no-deps --name $containerName dev
    }
    if ($LASTEXITCODE -ne 0) { throw 'Sandbox readiness checks failed.' }

    $raw = & docker inspect $containerName
    if ($LASTEXITCODE -ne 0) { throw 'Cannot inspect sandbox isolation.' }
    $container = ($raw | ConvertFrom-Json)[0]
    if ($container.Config.User -ne '10001:10001') { throw 'Unexpected runtime user.' }
    if (-not $container.HostConfig.ReadonlyRootfs) { throw 'Root filesystem must be read-only.' }
    if ($container.HostConfig.NetworkMode -ne 'none') { throw 'Runtime network must be disabled.' }
    if ($container.HostConfig.Privileged) { throw 'Privileged runtime is forbidden.' }
    if ($container.HostConfig.CapAdd) { throw 'Added capabilities are forbidden.' }
    if ('ALL' -notin $container.HostConfig.CapDrop) { throw 'Capabilities must be dropped.' }
    if ('no-new-privileges:true' -notin $container.HostConfig.SecurityOpt) { throw 'Privilege escalation must be disabled.' }
    if ($container.HostConfig.Binds) { throw 'Bind mounts are forbidden.' }
    if (@($container.Mounts | Where-Object { $_ -and $_.Type -ne 'tmpfs' }).Count -gt 0) { throw 'Only temporary memory mounts are permitted.' }
    if ($container.HostConfig.PortBindings -and @($container.HostConfig.PortBindings.PSObject.Properties).Count -gt 0) { throw 'Published ports are forbidden.' }
    Write-Output 'PASS: Docker inspection confirms no bind mounts, volumes, network or published ports.'
}
finally {
    # Remove only the uniquely named container created by this invocation.
    & docker rm $containerName
    if ($LASTEXITCODE -ne 0) { Write-Warning "Could not remove $containerName" }
}

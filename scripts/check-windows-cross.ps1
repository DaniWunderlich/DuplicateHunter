$ErrorActionPreference = 'Stop'
$projectRoot = Split-Path -Parent $PSScriptRoot
& docker build --target windows-cross-check -f (Join-Path $projectRoot 'docker/Dockerfile') -t duplicate-hunter-windows-check:local $projectRoot
if ($LASTEXITCODE -ne 0) { throw 'Windows cross-compilation/lint failed.' }
Write-Output 'PASS: Windows branches compiled and linted inside Linux Docker. No Windows application was executed; native Windows validation remains separate.'

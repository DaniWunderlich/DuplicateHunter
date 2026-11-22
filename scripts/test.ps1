param([switch]$SkipBuild)
$ErrorActionPreference = 'Stop'
& (Join-Path $PSScriptRoot 'test-sandbox.ps1') -SkipBuild:$SkipBuild -Application

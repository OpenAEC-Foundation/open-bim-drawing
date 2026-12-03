param(
    [Parameter(Mandatory=$true)][string]$OcsRoot,
    [Parameter(Mandatory=$true)][string]$ToolRoot,
    [string]$Dist = 'dist-prepared/app'
)
$ErrorActionPreference = 'Stop'
# Historical monolithic route, retained for earlier verification receipts.
# New builds must use the installed ocs_web_chain.py run OUTSIDE the slot;
# read the build-slot README's Inspected OCS app/worker chain section first.
$trunk = Join-Path $ToolRoot 'trunk-v0.22.1/trunk.exe'
$bindgen = Join-Path $ToolRoot 'wasm-bindgen-0.2.108-x86_64-pc-windows-msvc'
if (!(Test-Path -LiteralPath $trunk) -or !(Test-Path -LiteralPath (Join-Path $bindgen 'wasm-bindgen.exe'))) {
    throw 'Expected existing Trunk 0.22.1 / wasm-bindgen 0.2.108 tools'
}
$env:PATH = (Split-Path $trunk) + ';' + $bindgen + ';C:\Program Files\Git\usr\bin;' + $env:PATH
Push-Location -LiteralPath $OcsRoot
try {
    & $trunk build --locked --features shared-projection --dist $Dist
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
} finally {
    Pop-Location
}

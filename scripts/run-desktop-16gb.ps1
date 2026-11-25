if ($args.Count -eq 0) {
    Write-Error "Usage: .\scripts\run-desktop-16gb.ps1 <xcl arguments>"
    exit 2
}

$exe = Join-Path $PSScriptRoot "..\target\release\xcl.exe"
if (-not (Test-Path -LiteralPath $exe -PathType Leaf)) {
    Write-Error "Release executable not found: $exe. Build with cargo build --release --workspace first."
    exit 2
}

$oldThreads = $env:XCL_DXC_THREADS
$oldWanted = $env:XCL_DXC_WANTED_AT_ONCE
$oldNetwork = $env:XCL_NETWORK
if ([string]::IsNullOrWhiteSpace($oldThreads)) { $env:XCL_DXC_THREADS = "4" }
if ([string]::IsNullOrWhiteSpace($oldWanted)) { $env:XCL_DXC_WANTED_AT_ONCE = "2" }
if ([string]::IsNullOrWhiteSpace($oldNetwork)) { $env:XCL_NETWORK = "0" }

try {
    & $exe @args
    $result = $LASTEXITCODE
}
finally {
    if ($null -eq $oldThreads) { Remove-Item Env:XCL_DXC_THREADS -ErrorAction SilentlyContinue }
    else { $env:XCL_DXC_THREADS = $oldThreads }
    if ($null -eq $oldWanted) { Remove-Item Env:XCL_DXC_WANTED_AT_ONCE -ErrorAction SilentlyContinue }
    else { $env:XCL_DXC_WANTED_AT_ONCE = $oldWanted }
    if ($null -eq $oldNetwork) { Remove-Item Env:XCL_NETWORK -ErrorAction SilentlyContinue }
    else { $env:XCL_NETWORK = $oldNetwork }
}

exit $result

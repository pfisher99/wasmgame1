param(
    [switch]$Release = $true
)

if (-not (Get-Command wasm-pack -ErrorAction SilentlyContinue)) {
    throw "wasm-pack is required. Install with: cargo install wasm-pack --locked"
}

$mode = if ($Release) { "--release" } else { "" }
$cmd = "wasm-pack build --target web $mode --out-dir www/pkg"
Write-Host "Running: $cmd"
Invoke-Expression $cmd

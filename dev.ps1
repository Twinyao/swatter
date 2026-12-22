$env:RUSTUP_HOME = Join-Path $PSScriptRoot '.rust\rustup'
$env:CARGO_HOME = Join-Path $PSScriptRoot '.rust\cargo'
$env:PATH = (Join-Path $PSScriptRoot '.rust\tools') + ';' + $env:PATH
Set-Location $PSScriptRoot
$windowsRoot = $PSScriptRoot.Replace('\', '/')
$hideRoot = "target.x86_64-pc-windows-gnu.rustflags=['--remap-path-prefix=$windowsRoot=.']"
& (Join-Path $PSScriptRoot '.rust\cargo\bin\cargo.exe') --config $hideRoot @args
exit $LASTEXITCODE

$ErrorActionPreference = 'Stop'
if ($env:CI -ne 'true') { throw 'Run on a disposable CI runner.' }
$setup = @(Get-ChildItem 'dist/*-setup.exe')
if ($setup.Count -ne 1) { throw 'Expected one installer.' }
$dir = Join-Path $env:RUNNER_TEMP 'aero-native-smoke'
$p = Start-Process -FilePath $setup[0].FullName -ArgumentList @('/S', "/D=$dir") -Wait -PassThru
if ($p.ExitCode -ne 0) { throw 'Installation failed.' }
$exe = Join-Path $dir 'aero-ai.exe'
if (-not (Test-Path -LiteralPath $exe)) { throw 'Executable missing.' }
$env:AERO_DIAGNOSTIC_PATH = Join-Path $env:RUNNER_TEMP 'aero-startup.log'
$app = Start-Process -FilePath $exe -WindowStyle Hidden -PassThru
Start-Sleep -Seconds 6
if ($app.HasExited) {
    $detail = if (Test-Path $env:AERO_DIAGNOSTIC_PATH) { Get-Content $env:AERO_DIAGNOSTIC_PATH -Raw } else { 'No startup diagnostic was written.' }
    throw "Native application exited: $($app.ExitCode). $detail"
}
Stop-Process -Id $app.Id
$u = Start-Process -FilePath (Join-Path $dir 'Uninstall.exe') -ArgumentList '/S' -Wait -PassThru
if ($u.ExitCode -ne 0 -or (Test-Path -LiteralPath $exe)) { throw 'Uninstall failed.' }
Write-Output 'Native installer, launch and uninstall passed.'

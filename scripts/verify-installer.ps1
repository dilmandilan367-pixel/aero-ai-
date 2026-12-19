$ErrorActionPreference = 'Stop'
if ($env:CI -ne 'true') { throw 'Run this installation smoke test on a disposable CI runner.' }
$installer = @(Get-ChildItem 'src-tauri/target/release/bundle/nsis/*-setup.exe')
if ($installer.Count -ne 1) { throw 'Expected one NSIS setup executable.' }
$dir = Join-Path $env:RUNNER_TEMP 'aero-install-smoke'
$process = Start-Process -FilePath $installer[0].FullName -ArgumentList @('/S', "/D=$dir") -Wait -PassThru
if ($process.ExitCode -ne 0) { throw "Installer failed with exit code $($process.ExitCode)" }
$exe = Join-Path $dir 'aero-ai.exe'
if (-not (Test-Path -LiteralPath $exe)) { throw 'Installed application executable was not found.' }
$app = Start-Process -FilePath $exe -WindowStyle Hidden -PassThru
Start-Sleep -Seconds 5
if ($app.HasExited) { throw "Application exited during startup with code $($app.ExitCode)" }
Stop-Process -Id $app.Id
$uninstaller = @(Get-ChildItem -LiteralPath $dir -Filter 'uninstall*.exe')
if ($uninstaller.Count -ne 1) { throw 'Uninstaller was not found.' }
$uninstall = Start-Process -FilePath $uninstaller[0].FullName -ArgumentList '/S' -Wait -PassThru
if ($uninstall.ExitCode -ne 0) { throw 'Uninstall failed.' }
if (Test-Path -LiteralPath $exe) { throw 'Application was not removed.' }
Write-Output 'Installer, startup and uninstall smoke test passed.'

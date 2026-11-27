param(
    [string]$MicroMacro = 'D:/MicroMacro',
    [string]$Klad = 'klad',
    [string]$Output = 'scratch/humanoid/Bee.klad'
)

$ErrorActionPreference = 'Stop'
if (Test-Path -LiteralPath $Output) { throw "Drawing already exists: $Output" }
$folder = Split-Path -Parent $Output
if ($folder) { New-Item -ItemType Directory -Force -Path $folder | Out-Null }
$art = Join-Path $MicroMacro 'Assets/Characters/Bee/Bee-RIG.psd'
& $Klad import $art -o $Output
if ($LASTEXITCODE -ne 0) { throw 'Bee PSD import failed' }

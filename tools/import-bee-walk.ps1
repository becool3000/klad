param(
    [string]$MicroMacro = 'D:/MicroMacro',
    [string]$Klad = 'klad',
    [string]$Drawing = 'scratch/humanoid/Bee.klad'
)

$ErrorActionPreference = 'Stop'
$clip = Get-Content -LiteralPath (Join-Path $MicroMacro 'Assets/Characters/Bee/Walk.anim') -Raw
$euler = [regex]::Match($clip, '(?ms)^  m_EulerCurves:\s*\n(.*?)(?=^  m_)').Groups[1].Value
$joint = 'Body/Pelvis/Chest/UpperArm_Left/Forearm_Left'
$curve = ($euler -split '(?m)^  - curve:\s*$') | Where-Object { $_ -match "(?m)^    path: $joint\s*$" }
$keys = [regex]::Matches([string]$curve, 'time: ([\d.]+)\s+value: \{x: 0, y: 0, z: (-?[\d.]+)\}')
if ($keys.Count -eq 0) { throw "No planar rotation keys for $joint" }

$doc = Get-Content -Raw -LiteralPath (Join-Path $Drawing 'doc.json') | ConvertFrom-Json
if (-not ($doc.layers | Where-Object name -EQ 'Forearm_Left')) { throw 'Use the Bee layered artwork import' }
$forearm = ($doc.layers | Where-Object name -EQ 'Forearm_Left').cels[0].nodes[0]
$parts = $doc.layers | Where-Object name -In 'Forearm_Left', 'Coat Forearm_Left', 'Hand_Left'
$pivot = @(($forearm.x + $forearm.w * 0.5), ($forearm.y + $forearm.h * 0.1))
$fps = 60
$culture = [Globalization.CultureInfo]::InvariantCulture
$end = 0
$ops = @(foreach ($part in $parts) {
    $id = $part.cels[0].nodes[0].id
    @{ op = 'set'; id = $id; 'transform.pivot' = $pivot }
    foreach ($key in $keys) {
        $frame = [int][Math]::Round([double]::Parse($key.Groups[1].Value, $culture) * $fps)
        $end = [Math]::Max($end, $frame)
        @{ op = 'key'; id = $id; frame = $frame; rotate = -[double]::Parse($key.Groups[2].Value, $culture) }
    }
})
$ops | ForEach-Object { $_ | ConvertTo-Json -Compress } | & $Klad apply $Drawing
if ($LASTEXITCODE -ne 0) { throw 'Could not apply the forearm keys' }
if ($doc.timeline.frames -lt ($end + 1)) {
    & $Klad timeline $Drawing --fps $fps --frames ($end + 1)
    if ($LASTEXITCODE -ne 0) { throw 'Could not set the Walk timeline' }
}
if (-not ($doc.timeline.clips | Where-Object name -EQ 'Walk')) {
    & $Klad clip $Drawing --add Walk --from 0 --to $end --loop
    if ($LASTEXITCODE -ne 0) { throw 'Could not add the Walk clip' }
}

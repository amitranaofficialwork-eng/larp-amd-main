# Test the custom launcher presets without opening WPF or writing any settings.
# Run from Windows PowerShell with -Bin pointing at the launcher's bin directory.
param([Parameter(Mandatory=$true)][string]$Bin)
$ErrorActionPreference = 'Stop'
$sourceFile = Join-Path $Bin 'launcher2.ps1'
$errorsFound = $null
$ast = [System.Management.Automation.Language.Parser]::ParseFile($sourceFile, [ref]$null, [ref]$errorsFound)
if ($errorsFound) { throw $errorsFound }
$functions = 'Preset-List', 'Resolve-Preset', 'Default-Of', 'Get-PresetLock30', 'Preset-Active', 'Preset-Matches'
foreach ($fn in $ast.FindAll({
    param($node)
    $node -is [System.Management.Automation.Language.FunctionDefinitionAst] -and $node.Name -in $functions
}, $false)) {
    . ([scriptblock]::Create($fn.Extent.Text))
}
$values = @{}
$rowsById = @{}
$data = Get-Content -LiteralPath (Join-Path $Bin 'launcher-options.json') -Raw -Encoding UTF8 | ConvertFrom-Json
foreach ($row in $data.tabs.sections.rows) {
    if ($row.src -eq 'settings') { $rowsById["settings:$($row.k)"] = $row }
}
$all = @(Preset-List)
$cases = 0
foreach ($preset in $all) {
    foreach ($locked in @($true, $false)) {
        if ($locked -and !$preset.canLock) { continue }
        $r = Resolve-Preset $preset $locked
        foreach ($id in $rowsById.Keys) { $values[$id] = Default-Of $rowsById[$id] }
        foreach ($k in $r.settings.Keys) {
            $row = $rowsById["settings:$k"]
            # The Reference control preserves its historical inactive sharpening value.
            $inactive = $k -eq 'upscaler_sharpening' -and $r.settings.upscaler -eq 'off' -and $r.settings[$k] -eq '0.5'
            if (!$row -or ($row.c.Count -and !$row.free -and !$inactive -and $r.settings[$k] -notin $row.c)) {
                throw "Unknown option $k $($r.settings[$k]) in $($preset.id)"
            }
            $values["settings:$k"] = $r.settings[$k]
        }
        $values['state:console'] = $r.console
        foreach ($k in 'advanced','hdr','defer_lists') { $values["launcher:$k"] = $r[$k] }
        $script:presetLock30 = @{}
        $active = @($all | Where-Object { Preset-Active $_ })
        if ($active.Count -ne 1 -or $active[0].id -ne $preset.id) { throw "Active row mismatch for $($preset.id)" }
        $cap = if ($locked) { '30' } else { '60' }
        if (($r.advanced -like '*EVEN_PACING=1*') -ne $locked -or $r.settings.frame_generation -ne 'off' -or
            $r.settings.frame_rate -ne $cap -or ($preset.canLock -and $r.advanced -notlike '*VSYNC=1*')) {
            throw "Pacing or presentation mismatch for $($preset.id)"
        }
        foreach ($other in $all) {
            if ($other.canLock -and $other.id -ne $preset.id -and !(Get-PresetLock30 $other)) {
                throw "Unlocked state leaked into $($other.id)"
            }
        }
        $cases++
    }
}
if ($all.id -notcontains 'bench' -or $all.id -notcontains 'timing_full' -or $all.id -notcontains 'timing') {
    throw 'Missing benchmark preset'
}
"$cases preset states passed"

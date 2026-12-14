<#
.SYNOPSIS
    Offline AMD Radeon GPU Analyzer (RGA) DXIL compiler analysis for RX 6750 XT (gfx1031).

.DESCRIPTION
    Compiles translated DXIL binaries (.dxil / .bin) using AMD RGA in DX12/DXIL offline mode
    for the target ASIC (default: gfx1031, Navi 22 / RX 6750 XT), collects VGPR, SGPR,
    scratch-memory, LDS, and ISA size metrics into a sorted CSV report, and optionally diffs
    against a baseline CSV to detect register-pressure or spill regressions before launching.

.EXAMPLE
    tools\analyze-shaders-rga.ps1 -InputDir .\dumps\shaders -Filter 39f0e9aeb156a61c
.EXAMPLE
    tools\analyze-shaders-rga.ps1 -InputDir .\dumps\shaders -OutCsv after.csv -BaselineCsv before.csv
#>
param(
    [Parameter(Mandatory)] [string] $InputDir,
    [string] $Asic = 'gfx1031',
    [string] $Filter = '',
    [string] $RgaPath = '',
    [string] $OutCsv = 'rga-gfx1031-report.csv',
    [string] $BaselineCsv = ''
)

$ErrorActionPreference = 'Stop'

function Resolve-RgaExecutable {
    param([string] $Explicit)
    if ($Explicit -and (Test-Path -LiteralPath $Explicit)) {
        return (Resolve-Path -LiteralPath $Explicit).Path
    }
    $onPath = Get-Command rga, rga.exe -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($onPath) { return $onPath.Source }

    $roots = @(
        'C:\Program Files\AMD\Radeon Developer Tool Suite*',
        'C:\AMD\Radeon Developer Tool Suite*',
        'C:\Program Files\AMD\RGA*'
    )
    foreach ($pattern in $roots) {
        $hit = Get-ChildItem -Path $pattern -Recurse -Filter 'rga.exe' -ErrorAction SilentlyContinue | Select-Object -First 1
        if ($hit) { return $hit.FullName }
    }
    throw @"
Radeon GPU Analyzer (rga.exe) was not found.
Install AMD Radeon Developer Tool Suite (RGA CLI) from GPUOpen or pass -RgaPath <path\to\rga.exe>.
"@
}

function Parse-RgaAnalysis {
    param([string] $CsvPath)
    if (-not (Test-Path -LiteralPath $CsvPath)) { return $null }
    $rows = Import-Csv -LiteralPath $CsvPath
    if (-not $rows) { return $null }
    $row = $rows | Select-Object -First 1
    $get = {
        param([string[]] $Names)
        foreach ($n in $Names) {
            $prop = $row.PSObject.Properties[$n]
            if ($prop -and $null -ne $prop.Value -and "$($prop.Value)".Trim() -ne '') {
                return [int64]($prop.Value -replace '[^\d\-]', '')
            }
        }
        return -1
    }
    return [pscustomobject]@{
        UsedVgprs       = & $get @('USED_VGPRs', 'UsedVGPRs', 'VGPRs', 'USED_VGPRS')
        UsedSgprs       = & $get @('USED_SGPRs', 'UsedSGPRs', 'SGPRs', 'USED_SGPRS')
        ScratchBytes    = & $get @('SCRATCH_MEM', 'ScratchMemory', 'ScratchMemoryBytes', 'SCRATCH_SIZE')
        LdsBytes        = & $get @('USED_LDS', 'LDS', 'UsedLDS')
        IsaSizeBytes    = & $get @('ISA_SIZE', 'ISASize', 'CodeSize')
    }
}

$rga = Resolve-RgaExecutable -Explicit $RgaPath
if (-not (Test-Path -LiteralPath $InputDir)) {
    throw "Input directory not found: $InputDir"
}

$files = Get-ChildItem -LiteralPath $InputDir -Recurse -File |
    Where-Object { $_.Extension -in '.dxil', '.bin', '.cso' } |
    Where-Object { -not $Filter -or $_.BaseName -like "*$Filter*" } |
    Sort-Object FullName

if (-not $files) {
    Write-Warning "No .dxil/.bin/.cso shaders matched under '$InputDir' (Filter='$Filter')."
    exit 0
}

$work = Join-Path ([IO.Path]::GetTempPath()) ("larp-rga-" + [guid]::NewGuid())
New-Item -ItemType Directory -Force -Path $work | Out-Null

try {
    $results = New-Object System.Collections.Generic.List[object]
    foreach ($f in $files) {
        $stem = $f.BaseName
        $analysisOut = Join-Path $work "$stem-analysis.csv"
        $isaOut = Join-Path $work "$stem-isa.txt"

        # RGA DXIL stage flag (-s dx12 vs -s dxil differs across RGA 2.x releases; try dxil then cs/ps stage offline DX12).
        & $rga -s dxil -c $Asic --analysis $analysisOut --isa $isaOut $f.FullName *> $null
        if ($LASTEXITCODE -ne 0) {
            & $rga -s dx12 --cs $f.FullName --offline -c $Asic --analysis $analysisOut --isa $isaOut *> $null
        }
        if ($LASTEXITCODE -ne 0) {
            Write-Warning "RGA failed for $($f.Name) (exit $LASTEXITCODE)"
            continue
        }

        $stats = Parse-RgaAnalysis -CsvPath $analysisOut
        $isaLines = if (Test-Path -LiteralPath $isaOut) { (Get-Content -LiteralPath $isaOut).Count } else { -1 }
        if ($stats) {
            $results.Add([pscustomobject]@{
                Shader       = $stem
                Asic         = $Asic
                VGPRs        = $stats.UsedVgprs
                SGPRs        = $stats.UsedSgprs
                ScratchBytes = $stats.ScratchBytes
                LdsBytes     = $stats.LdsBytes
                IsaSizeBytes = $stats.IsaSizeBytes
                IsaLines     = $isaLines
            })
        }
    }

    $sorted = $results | Sort-Object -Property @{ Expression = 'ScratchBytes'; Descending = $true }, @{ Expression = 'VGPRs'; Descending = $true }, 'Shader'
    $sorted | Export-Csv -LiteralPath $OutCsv -NoTypeInformation
    Write-Host "Wrote $($sorted.Count) shader RGA entries ($Asic) to $OutCsv"
    $sorted | Select-Object -First 20 | Format-Table -AutoSize

    if ($BaselineCsv -and (Test-Path -LiteralPath $BaselineCsv)) {
        $baseMap = @{}
        foreach ($b in (Import-Csv -LiteralPath $BaselineCsv)) {
            $baseMap[$b.Shader] = $b
        }
        Write-Host "`n=== Delta vs $BaselineCsv (non-zero VGPR / Scratch changes) ==="
        $deltas = foreach ($cur in $sorted) {
            $prev = $baseMap[$cur.Shader]
            if ($prev) {
                $dVgpr = [int64]$cur.VGPRs - [int64]$prev.VGPRs
                $dScratch = [int64]$cur.ScratchBytes - [int64]$prev.ScratchBytes
                if ($dVgpr -ne 0 -or $dScratch -ne 0) {
                    [pscustomobject]@{
                        Shader       = $cur.Shader
                        VGPR_Before  = $prev.VGPRs
                        VGPR_After   = $cur.VGPRs
                        VGPR_Delta   = $dVgpr
                        Scratch_Before = $prev.ScratchBytes
                        Scratch_After  = $cur.ScratchBytes
                        Scratch_Delta  = $dScratch
                    }
                }
            }
        }
        if ($deltas) {
            $deltas | Sort-Object Scratch_Delta, VGPR_Delta | Format-Table -AutoSize
        } else {
            Write-Host "No VGPR or scratch-memory changes vs baseline."
        }
    }
} finally {
    Remove-Item -Recurse -Force $work -ErrorAction SilentlyContinue
}

# Starts the game with the program in this folder, in its window, and waits for it to end. Started by
# Package location: <Root>\bin\launch2.ps1 (beside larp.exe and launcher2.ps1).
# series-x.cmd (the game sees an Xbox Series X) and series-s.cmd (which passes -SeriesS); both hand on
# -Intro, which keeps the game's intro video.
#
# The game's folder is read from game-dir.txt (configure.cmd writes it), the frame-rate cap and the
# stream budget from options.ini, both in the package's folder, at each launch. The shader cache, the
# game's saves and settings, and the log stay there too: cache\, data\, logs\play.log (written anew at
# each launch).
# The new launcher's additions: -BenchRuns <n> starts n benchmark runs by themselves once the world is there
# (-BenchRoute <n>: that route alone; -BenchFixed: fixed settings for comparing) and closes the game after the
# last; -PrepareShaders builds the shaders and pipelines without starting the game. The launcher's own options
# are the lines after the first of launcher.ini.
param([switch]$Intro, [switch]$SeriesS, [int]$BenchRuns = 0, [int]$BenchRoute = 0, [switch]$BenchFixed, [switch]$PrepareShaders)
$ErrorActionPreference = 'Stop'
$bin = $PSScriptRoot
$here = Split-Path -Parent $bin

$gameFile = Join-Path $here 'game-dir.txt'
if (-not (Test-Path $gameFile)) { throw 'no game-dir.txt: run configure.cmd first' }
$gameDir = (Get-Content $gameFile -TotalCount 1).Trim()
$title = Join-Path $gameDir 'game_scarlett_master.exe'
if (-not (Test-Path $title)) { throw "no game at ${title}: run configure.cmd again" }

# options.ini: `key = value` lines, `;` starts a comment. A key left out keeps the value below.
$ini = Join-Path $here 'options.ini'
$opt = @{ frame_rate = 'default'; stream_budget = 'default'; wave_lanes = 'default'; darner_mouse = 'default'; fsr_fg_version = 'default'; gpu_debug = 'off'; mesh_counts = 'default'; heap_first_lane = 'default'; audio_gain = 'default'; audio_reverb = 'on'; byte_views = 'default'; shader_replace = 'on' ; pipeline_wait = 'full'; cpu_cores = 'fast'; compile_threads = 'default'; leave_out = 'none'; fg_hudless = 'on'; heap_nonuniform = 'default'; no_live_quads = 'default'; amd_leave_out = 'default'; defer_discards = 'off'; pipeline_hold = 'drawn'; fg_proxy = 'off'; antilag2 = 'menu'; xess_fg = 'off'; game_taa = 'auto'; prompts = 'auto'; bindings_only = 'off'; fg_record = 'off'; fg_car_fix = 'on'; fg_edge_fix = 'off'; record_priority = 'on'; join_wake = 'on' }
if (Test-Path $ini) {
    foreach ($line in Get-Content $ini) {
        $t = ($line -replace '[;#].*$', '').Trim()
        if (-not $t) { continue }
        $k, $v = $t -split '=', 2 | ForEach-Object { $_.Trim().ToLowerInvariant() }
        if ($null -eq $v -or -not $opt.ContainsKey($k)) { throw "${ini}: not an option: $line" }
        $opt[$k] = $v
    }
}
if ($opt['frame_rate'] -notin 'default', '30', '40', '60', '120', '240') {
    throw "${ini}: frame_rate is default, 30, 40, 60, 120 or 240, not $($opt['frame_rate'])"
}
if ($opt['stream_budget'] -notmatch '^(default|[1-9][0-9]{0,6})$') {
    throw "${ini}: stream_budget is default or a number of MB (as 2000), not $($opt['stream_budget'])"
}
if ($opt['wave_lanes'] -notin 'default', '32', '64') {
    throw "${ini}: wave_lanes is default, 32 or 64, not $($opt['wave_lanes'])"
}
if ($opt['darner_mouse'] -notin 'default', 'off', 'on') {
    throw "${ini}: darner_mouse is default, off or on, not $($opt['darner_mouse'])"
}
if ($opt['fsr_fg_version'] -notin 'default', '3.1', '4.0') {
    throw "${ini}: fsr_fg_version is default, 3.1 or 4.0, not $($opt['fsr_fg_version'])"
}
if ($opt['gpu_debug'] -notin 'off', 'on') {
    throw "${ini}: gpu_debug is off or on, not $($opt['gpu_debug'])"
}
if ($opt['pipeline_wait'] -notmatch '^(full|[1-9][0-9]?)$') {
    throw "${ini}: pipeline_wait is full or a number of milliseconds (as 8), not $($opt['pipeline_wait'])"
}
if ($opt['cpu_cores'] -notin 'fast', 'free', 'title') {
    throw "${ini}: cpu_cores is fast, free or title, not $($opt['cpu_cores'])"
}
if ($opt['compile_threads'] -notmatch '^(default|low|medium|high|max|[1-9]|[12][0-9]|3[0-2])$') {
    throw "${ini}: compile_threads is default, max or a number from 1 to 32, not $($opt['compile_threads'])"
}
if ($opt['leave_out'] -notmatch '^(none|[0-9a-f]{16}(,[0-9a-f]{16})*)$') {
    throw "${ini}: leave_out is none or shader hashes of 16 hex digits separated by commas, not $($opt['leave_out'])"
}
if ($opt['fg_hudless'] -notin 'off', 'on') {
    throw "${ini}: fg_hudless is off or on, not $($opt['fg_hudless'])"
}
if ($opt['heap_nonuniform'] -notmatch '^(default|off|on|(default,)?[0-9a-f]{16}(,[0-9a-f]{16})*)$') {
    throw "${ini}: heap_nonuniform is default, on, off or shader hashes of 16 hex digits separated by commas, not $($opt['heap_nonuniform'])"
}
if ($opt['no_live_quads'] -notmatch '^(default|off|all|[0-9a-f]{16}(,[0-9a-f]{16})*)$') {
    throw "${ini}: no_live_quads is default, off, all or shader hashes of 16 hex digits separated by commas, not $($opt['no_live_quads'])"
}
if ($opt['amd_leave_out'] -notmatch '^(default|off|on|((default|on),)?[0-9a-f]{16}(,[0-9a-f]{16})*)$') {
    throw "${ini}: amd_leave_out is default, off, on or shader hashes of 16 hex digits separated by commas, not $($opt['amd_leave_out'])"
}
if ($opt['pipeline_hold'] -notin 'all', 'drawn') {
    throw "${ini}: pipeline_hold is all or drawn, not $($opt['pipeline_hold'])"
}
if ($opt['fg_proxy'] -notin 'off', 'on') {
    throw "${ini}: fg_proxy is off or on, not $($opt['fg_proxy'])"
}
if ($opt['prompts'] -notin 'auto', 'keys', 'playstation', 'xbox') {
    throw "${ini}: prompts is auto, keys, playstation or xbox, not $($opt['prompts'])"
}
if ($opt['bindings_only'] -notin 'off', 'on') {
    throw "${ini}: bindings_only is off or on, not $($opt['bindings_only'])"
}
if ($opt['game_taa'] -notin 'auto', 'keep') {
    throw "${ini}: game_taa is auto or keep, not $($opt['game_taa'])"
}
if ($opt['xess_fg'] -notin 'off', '2', '3', '4') {
    throw "${ini}: xess_fg is off, 2, 3 or 4, not $($opt['xess_fg'])"
}
if ($opt['antilag2'] -notin 'menu', 'off', 'on') {
    throw "${ini}: antilag2 is menu, off or on, not $($opt['antilag2'])"
}
if ($opt['defer_discards'] -notin 'off', 'on') {
    throw "${ini}: defer_discards is off or on, not $($opt['defer_discards'])"
}
if ($opt['mesh_counts'] -notin 'default', 'exact') {
    throw "${ini}: mesh_counts is default or exact, not $($opt['mesh_counts'])"
}
if ($opt['heap_first_lane'] -notin 'default', 'on', 'off') {
    throw "${ini}: heap_first_lane is default, on or off, not $($opt['heap_first_lane'])"
}
if ($opt['audio_gain'] -notmatch '^(default|[0-4](\.[0-9]+)?)$') {
    throw "${ini}: audio_gain is default or a number from 0 to 4 (as 0.5), not $($opt['audio_gain'])"
}
if ($opt['audio_reverb'] -notin 'on', 'off') {
    throw "${ini}: audio_reverb is on or off, not $($opt['audio_reverb'])"
}
if ($opt['byte_views'] -notin 'default', 'off') {
    throw "${ini}: byte_views is default or off, not $($opt['byte_views'])"
}
if ($opt['shader_replace'] -notin 'on', 'off') {
    throw "${ini}: shader_replace is on or off, not $($opt['shader_replace'])"
}

# launcher.ini: the console on its first line, then the launcher's own `key = value` lines.
$mine = @{ perf_overlay = 'off'; defer_lists = 'on'; list_priority = 'above'; unpack_threads = 'default'; advanced = 'none'; cache_dir = 'default'; hdr = 'off'; hdr_paper_white = 'default'; vram_saver = 'off'; vram_saver_explorer = 'off' }
$own = Join-Path $here 'launcher.ini'
if (Test-Path $own) {
    foreach ($line in @(Get-Content $own | Select-Object -Skip 1)) {
        if ($line -match '^\s*([a-z_]+)\s*=\s*(.*?)\s*$' -and $mine.ContainsKey($Matches[1])) { $mine[$Matches[1]] = $Matches[2] }
    }
}
if ($mine['defer_lists'] -notin 'off', 'on') { throw "${own}: defer_lists is off or on, not $($mine['defer_lists'])" }
if ($mine['hdr'] -notin 'off', 'on') { throw "${own}: hdr is off or on, not $($mine['hdr'])" }
if ($mine['vram_saver'] -notin 'off', 'on') { throw "${own}: vram_saver is off or on, not $($mine['vram_saver'])" }
if ($mine['vram_saver_explorer'] -notin 'off', 'on') { throw "${own}: vram_saver_explorer is off or on, not $($mine['vram_saver_explorer'])" }
if ($mine['hdr_paper_white'] -ne 'default' -and ($mine['hdr_paper_white'] -notmatch '^[0-9]{2,3}$' -or [int]$mine['hdr_paper_white'] -lt 80 -or [int]$mine['hdr_paper_white'] -gt 500)) { throw "${own}: hdr_paper_white is default or a number from 80 to 500, not $($mine['hdr_paper_white'])" }
if ($mine['list_priority'] -notin 'normal', 'above', 'highest') { throw "${own}: list_priority is normal, above or highest, not $($mine['list_priority'])" }
if ($mine['unpack_threads'] -notin 'default', '4', '6', '8', '12') { throw "${own}: unpack_threads is default, 4, 6, 8 or 12, not $($mine['unpack_threads'])" }
if ($mine['perf_overlay'] -notin 'off', 'on', 'large', 'small') { throw "${own}: perf_overlay is off, large or small, not $($mine['perf_overlay'])" }
if ($mine['advanced'] -ne 'none' -and $mine['advanced'] -notmatch '^\s*[A-Za-z0-9_]+\s*=[^;]*(;\s*[A-Za-z0-9_]+\s*=[^;]*)*;?\s*$') {
    throw "${own}: advanced is none or NAME=VALUE pairs separated by semicolons, not $($mine['advanced'])"
}
if ($mine['cache_dir'] -ne 'default' -and -not (Test-Path -LiteralPath $mine['cache_dir'])) { throw "${own}: the shader cache folder $($mine['cache_dir']) is not there" }

# Intel XeSS frame generation: Intel's own SDK release, fetched once into bin\xess when xess_fg asks for it
# (pinned and checked against its SHA-256; not shipped: Intel's licence, and 77 MB). Only its two DLLs and the licence.
$XessUrl = 'https://github.com/intel/xess/releases/download/v3.0.2/XeSS_SDK_3.0.2.zip'
$XessSha = '88B8A373F30E33F3558A77A93E634F11B8132FC3047EA1A8EDEEAD32B8471990'
function Get-Xess {
    $dir = Join-Path $bin 'xess'
    if ((Test-Path (Join-Path $dir 'libxess_fg.dll')) -and (Test-Path (Join-Path $dir 'libxell.dll'))) { return $true }
    $tmp = Join-Path $env:TEMP "larp-xess-$(Get-Random)"
    try {
        New-Item -ItemType Directory -Force $tmp, $dir | Out-Null
        $zip = Join-Path $tmp 'xess.zip'
        Write-Host "Intel XeSS: downloading Intel's SDK once (77 MB) from github.com/intel/xess ..."
        [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12
        $ProgressPreference = 'SilentlyContinue'
        Invoke-WebRequest $XessUrl -OutFile $zip -UseBasicParsing -TimeoutSec 900
        if ((Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash -ne $XessSha) { throw 'the download is not Intel''s file (hash mismatch)' }
        Expand-Archive -LiteralPath $zip -DestinationPath (Join-Path $tmp 'x')
        foreach ($f in 'libxess_fg.dll', 'libxell.dll') { Copy-Item -LiteralPath (Join-Path $tmp "x\bin\$f") $dir -Force }
        Copy-Item -LiteralPath (Join-Path $tmp 'x\LICENSE.txt') (Join-Path $dir 'LICENSE-XeSS.txt') -Force
        $true
    } catch {
        Write-Host "Intel XeSS: not downloaded ($($_.Exception.Message)); this run uses the frame generation of F10."
        $false
    } finally { if (Test-Path -LiteralPath $tmp) { Remove-Item -LiteralPath $tmp -Recurse -Force -ErrorAction SilentlyContinue } }
}
$xess = $opt['xess_fg'] -ne 'off' -and (Get-Xess)
# XeSS named as the frame generator in the game's menu (F10; settings.ini): Intel's files are fetched for it too.
# larp finds them in the xess folder beside larp.exe by itself.
if (-not $xess) {
    try {
        $named = Join-Path (Join-Path (Join-Path $here 'data') '7952987A') 'settings.ini'
        if ((Test-Path $named) -and (Select-String -Path $named -Pattern '^\s*frame_generator\s*=\s*xess\s*$' -Quiet)) { [void](Get-Xess) }
    } catch { }
}

# Only these switches: none taken over from the shell this is started in.
Get-ChildItem env:LARP_* | ForEach-Object { Remove-Item "env:$($_.Name)" }
$env:LARP_CACHE_DIR = $(if ($mine['cache_dir'] -ne 'default') { $mine['cache_dir'] } else { Join-Path $here 'cache' })
$env:LARP_DATA_DIR = Join-Path $here 'data'
foreach ($candidate in @((Join-Path $here 'controls.ini'), (Join-Path $here 'data\7952987A\controls.ini'), (Join-Path $bin 'controls.ini'))) {
    if (Test-Path -LiteralPath $candidate -PathType Leaf) { $env:LARP_CONTROLS_INI = $candidate; break }
}
if ($opt['frame_rate'] -ne 'default') { $env:LARP_FRAME_RATE = $opt['frame_rate'] }
$env:LARP_DLSS_PATH = Join-Path $bin 'dlss'
$env:LARP_FSR_PATH = Join-Path $bin 'fsr'
if ($opt['wave_lanes'] -ne 'default') { $env:LARP_HOST_MAX_WAVE = $opt['wave_lanes'] }
if ($opt['darner_mouse'] -eq 'on') { $env:LARP_MNK = '1' }
if ($opt['fsr_fg_version'] -ne 'default') { $env:LARP_FSR_FG_VERSION = $opt['fsr_fg_version'] }
# fg_proxy = on: FSR frame generation 3.1 unless asked. An RX 9070 XT lost the card as the 4.0 frame generation was
# made under AMD's swap chain (a player's log, 4.5); no test on an RX 9000 says it holds since. fsr_fg_version = 4.0 takes it.
if ($opt['fsr_fg_version'] -eq 'default' -and $opt['fg_proxy'] -eq 'on') { $env:LARP_FSR_FG_VERSION = '3.1' }
if ($opt['gpu_debug'] -eq 'on') { $env:LARP_D3D12_DRED = '1' }
if ($opt['pipeline_wait'] -ne 'full') { $env:LARP_PIPELINE_WAIT_MS = $opt['pipeline_wait'] }
if ($opt['cpu_cores'] -ne 'fast') { $env:LARP_CORES = $opt['cpu_cores'] }
if ($opt['compile_threads'] -ne 'default') { $env:LARP_PRELOAD_THREADS = $opt['compile_threads'] }
if ($opt['leave_out'] -ne 'none') { $env:LARP_LEAVE_OUT = $opt['leave_out'] }
if ($opt['fg_hudless'] -eq 'off') { $env:LARP_FG_HUDLESS = '0' }
if ($opt['heap_nonuniform'] -ne 'default') { $env:LARP_HEAP_NONUNIFORM = $opt['heap_nonuniform'] }
if ($opt['mesh_counts'] -eq 'exact') { $env:LARP_MESH_COUNTS = 'exact' }
if ($opt['no_live_quads'] -eq 'off') { $env:LARP_NO_LIVE_QUADS = '0' }
elseif ($opt['no_live_quads'] -ne 'default') { $env:LARP_NO_LIVE_QUADS = $opt['no_live_quads'] }
if ($opt['amd_leave_out'] -ne 'default') { $env:LARP_AMD_LEAVE_OUT = $opt['amd_leave_out'] }
if ($opt['defer_discards'] -eq 'on') { $env:LARP_DEFER_DISCARDS = '1' }
if ($opt['pipeline_hold'] -eq 'drawn') { $env:LARP_PIPELINE_HOLD = 'drawn' }
if ($opt['fg_proxy'] -eq 'on') { $env:LARP_FSR_FG_PROXY = '1' }
# fg_record = on: Ctrl+F9 with frame generation on writes the next 12 frames it is given to logs\fg-record.
if ($opt['fg_record'] -notin 'off', 'on') { throw "${ini}: fg_record is off or on, not $($opt['fg_record'])" }
if ($opt['fg_record'] -eq 'on') { $env:LARP_FG_RECORD = Join-Path $here 'logs\fg-record' }
# FSR 3.1 frame generation: AMD's passes swapped for patched ones (the car and its shadow; the screen's edges).
if ($opt['fg_car_fix'] -notin 'off', 'on') { throw "${ini}: fg_car_fix is off or on, not $($opt['fg_car_fix'])" }
if ($opt['fg_edge_fix'] -notin 'off', 'on') { throw "${ini}: fg_edge_fix is off or on, not $($opt['fg_edge_fix'])" }
if ($opt['fg_car_fix'] -eq 'off') { $env:LARP_FG_CAR_FIX = '0' }
if ($opt['fg_edge_fix'] -eq 'off') { $env:LARP_FG_EDGE_FIX = '0' }
if ($opt['record_priority'] -notin 'off', 'on', 'all', 'key') { throw "${ini}: record_priority is off, on, all or key, not $($opt['record_priority'])" }
$env:LARP_RECORD_PRIORITY = $opt['record_priority']
if ($opt['join_wake'] -notin 'off', 'report', 'on', 'all') { throw "${ini}: join_wake is off, report, on or all, not $($opt['join_wake'])" }
if ($opt['join_wake'] -ne 'off') { $env:LARP_JOIN_WAKE = $(if ($opt['join_wake'] -eq 'on') { '1' } else { $opt['join_wake'] }) }
if ($xess) { $env:LARP_XESS_FG = $opt['xess_fg']; $env:LARP_XESS_PATH = Join-Path $bin 'xess' }
if ($opt['game_taa'] -eq 'keep') { $env:LARP_KEEP_GAME_TAA = '1' }
if ($opt['bindings_only'] -eq 'on') { $env:LARP_BINDINGS_ONLY = '1' }
if ($opt['prompts'] -ne 'auto') { $env:LARP_PROMPTS = $opt['prompts'] }
if ($opt['antilag2'] -eq 'on') { $env:LARP_ANTILAG2 = '1' }
if ($opt['antilag2'] -eq 'off') { $env:LARP_ANTILAG2 = '0' }
if ($opt['heap_first_lane'] -eq 'on') { $env:LARP_HEAP_FIRST_LANE = '1' }
if ($opt['heap_first_lane'] -eq 'off') { $env:LARP_HEAP_FIRST_LANE = '0' }
if ($opt['audio_gain'] -ne 'default') { $env:LARP_DSP_GAIN = $opt['audio_gain'] }
if ($opt['audio_reverb'] -eq 'off') { $env:LARP_DSP_CONVOLVE = '0' }
if ($opt['byte_views'] -eq 'off') { $env:LARP_BYTE_VIEWS = '0' }
# No replacement shaders: an empty folder of them (LARP_SHADER_REPLACE names a folder; '0' was read as one and larp quit).
if ($opt['shader_replace'] -eq 'off') { $none = Join-Path $bin 'shader-replace-none'; New-Item -ItemType Directory -Force $none | Out-Null; $env:LARP_SHADER_REPLACE = $none }

# The launcher's own options, after options.ini's (an advanced switch wins over both).
if ($mine['perf_overlay'] -in 'on', 'large') { $env:LARP_PERF_OVERLAY = '1' }
if ($mine['perf_overlay'] -eq 'small') { $env:LARP_PERF_OVERLAY = 'mini' }
if ($mine['defer_lists'] -eq 'on') { $env:LARP_DEFER_LISTS = '1' }
if ($mine['hdr'] -eq 'on') { $env:LARP_HDR = '1'; if ($mine['hdr_paper_white'] -ne 'default') { $env:LARP_HDR_PAPER_WHITE = $mine['hdr_paper_white'] } }
if ($mine['list_priority'] -ne 'above') { $env:LARP_THIN_PRIORITY = $mine['list_priority'] }
if ($mine['unpack_threads'] -ne 'default') { $env:LARP_DSTORAGE_WORKERS = $mine['unpack_threads'] }
if ($mine['advanced'] -ne 'none') {
    foreach ($pair in ($mine['advanced'] -split ';')) {
        if ($pair -match '^\s*(?:LARP_)?([A-Za-z0-9_]+)\s*=\s*(.*?)\s*$') { Set-Item ('env:LARP_' + $Matches[1].ToUpperInvariant()) $Matches[2]; Write-Host "advanced: LARP_$($Matches[1].ToUpperInvariant())=$($Matches[2])" }
    }
}
# A benchmark that starts by itself: the runs, one route or all, and fixed settings where asked for (they fix
# the options for this run only; settings.ini stays as it is).
if ($BenchRuns -gt 0) {
    $env:LARP_BENCH_RUNS = "$BenchRuns"
    if ($BenchRoute -gt 0) { $env:LARP_BENCH_ROUTE = "$BenchRoute" }
    if ($BenchFixed) {
        $env:LARP_RESOLUTION = '1920x1080'; $env:LARP_UPSCALER = 'fsr'; $env:LARP_UPSCALER_SCALE = 'native'
        $env:LARP_FRAME_RATE = '60'; $env:LARP_FRAME_GENERATION = 'off'; $env:LARP_TEXTURE_DETAIL = 'full'
    }
}

$logs = Join-Path $here 'logs'
New-Item -ItemType Directory -Force $env:LARP_CACHE_DIR, $env:LARP_DATA_DIR, $logs | Out-Null
$log = Join-Path $logs 'play.log'

# logs\system.log: the hardware and Windows of this PC, for bug reports (no user or machine names).
# Refresh hardware WMI queries at most once per 24 hours so repeated launches avoid ~1.5 s WMI overhead.
$sysLogPath = Join-Path $logs 'system.log'
try {
    $refreshSys = -not (Test-Path -LiteralPath $sysLogPath -PathType Leaf) -or ((Get-Date) - (Get-Item -LiteralPath $sysLogPath).LastWriteTime).TotalHours -ge 24
    if ($refreshSys) {
        $gpu = Get-CimInstance Win32_VideoController | Where-Object { $_.Name -notmatch 'Basic|Virtual|Remote' }
        $cpu = (Get-CimInstance Win32_Processor | Select-Object -First 1).Name
        $os = Get-CimInstance Win32_OperatingSystem
        $sys = @(
            "graphics: " + (($gpu | ForEach-Object { "$($_.Name) (driver $($_.DriverVersion))" }) -join '; ')
            "cpu:      $cpu"
            ("ram:      {0:N1} GB, commit limit (RAM + page file) {1:N1} GB" -f ($os.TotalVisibleMemorySize / 1MB), ($os.TotalVirtualMemorySize / 1MB))
            "windows:  $($os.Caption) $($os.Version) (build $($os.BuildNumber))"
            "console:  Xbox Series $(if ($SeriesS) { 'S' } else { 'X' })"
            "options:  " + (($opt.Keys | Sort-Object | ForEach-Object { "$_=$($opt[$_])" }) -join ' ')
        )
        Set-Content -Path $sysLogPath -Value $sys -Encoding utf8
    } else {
        $sysLines = @(Get-Content -LiteralPath $sysLogPath -ErrorAction SilentlyContinue | Where-Object { $_ -notmatch '^(console|options):' })
        $sysLines += "console:  Xbox Series $(if ($SeriesS) { 'S' } else { 'X' })"
        $sysLines += "options:  " + (($opt.Keys | Sort-Object | ForEach-Object { "$_=$($opt[$_])" }) -join ' ')
        Set-Content -Path $sysLogPath -Value $sysLines -Encoding utf8
    }
} catch { }
# Series S: the game's global illumination is "low" there, whose bounce lighting flickers in dark patches
# (larp-amd issue 414; MrEikka/jaxe's testers too); "medium" does not and costs about 1 fps. Put in once
# when settings.ini names none: a value picked in F10 or the launcher stays.
if ($SeriesS) {
    try {
        $gameSettings = Join-Path (Join-Path (Join-Path $here 'data') '7952987A') 'settings.ini'
        $text = if (Test-Path $gameSettings) { [IO.File]::ReadAllText($gameSettings) } else { "[picture]`r`n" }
        if ($text -notmatch '(?m)^\s*global_illumination_quality\s*=') {
            New-Item -ItemType Directory -Force (Split-Path -Parent $gameSettings) | Out-Null
            $text = $text.TrimEnd() + "`r`nglobal_illumination_quality = medium`r`n"
            [IO.File]::WriteAllText($gameSettings, $text, (New-Object System.Text.UTF8Encoding($false)))
        }
    } catch { }
}
Set-Location $here
if ($PrepareShaders) {
    # The shaders and pipelines built ahead, with the switches a start would have: larp prints `PROGRESS done/total`
    # lines, which the launcher reads from logs\prepare-shaders.log.
    $made = Join-Path $logs 'prepare-shaders.log'
    Write-Host "building the shaders of $gameDir (log: $made)"
    $p = Start-Process -FilePath (Join-Path $bin 'larp.exe') -ArgumentList @('prepare-shaders', "`"$gameDir`"", '--pipelines') -NoNewWindow -PassThru `
        -RedirectStandardOutput $made -RedirectStandardError "$made.err"
    $null = $p.Handle
    $p.WaitForExit()
    Write-Host "exit $($p.ExitCode)"
    exit $p.ExitCode
}
$args_ = @('run', "`"$title`"", '--execute')
if ($SeriesS) { $args_ += @('--console', 'series-s') }
if ($opt['stream_budget'] -ne 'default') { $args_ += @('--stream-budget', $opt['stream_budget']) }
$args_ += '--'
if (-not $Intro) { $args_ += '-skipToIIS' }
function Stop-TargetProcess {
    param([string]$ProcessName, [bool]$Graceful)
    $procs = @(Get-Process -Name $ProcessName -ErrorAction SilentlyContinue)
    if ($procs.Count -eq 0) { return }
    if ($Graceful) {
        foreach ($proc in $procs) {
            try {
                if ($proc.MainWindowHandle -ne [IntPtr]::Zero) { $null = $proc.CloseMainWindow() }
            } catch {}
        }
        $deadline = (Get-Date).AddMilliseconds(2000)
        while ((Get-Date) -lt $deadline) {
            $alive = @(Get-Process -Name $ProcessName -ErrorAction SilentlyContinue)
            if ($alive.Count -eq 0) { return }
            Start-Sleep -Milliseconds 150
        }
    }
    Get-Process -Name $ProcessName -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
}

function Ensure-ShellWinType {
    if (-not ('LarpVramSaver.ShellWin' -as [type])) {
        Add-Type -Namespace LarpVramSaver -Name ShellWin -MemberDefinition '[DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern System.IntPtr FindWindow(string lpClassName, string lpWindowName); [DllImport("user32.dll")] public static extern bool PostMessage(System.IntPtr hWnd, uint Msg, System.IntPtr wParam, System.IntPtr lParam);'
    }
}

function Stop-ExplorerClean {
    # Note: PostMessage(Shell_TrayWnd, 0x05B4) hangs explorer.exe on Windows 11 26100, and
    # Stop-Process -Force triggers Winlogon AutoRestartShell=1 immediately before launch.
    # Leave taskbar shell untouched unless an existing Shell_TrayWnd is already hung.
    return $false
}

function Enter-VramSaver {
    param([bool]$CloseApps, [bool]$CloseExplorer, [string]$RestoreFile)
    if (-not $CloseApps -and -not $CloseExplorer) { return @() }
    $saved = [System.Collections.Generic.List[object]]::new()
    $seen = @{}

    if ($CloseApps) {
        $targets = @(
            @{ proc = 'chrome';           kind = 'browser'; graceful = $true }
            @{ proc = 'msedge';           kind = 'browser'; graceful = $true }
            @{ proc = 'brave';            kind = 'browser'; graceful = $true }
            @{ proc = 'firefox';          kind = 'browser'; graceful = $true }
            @{ proc = 'opera';            kind = 'browser'; graceful = $true }
            @{ proc = 'ChatGPT';          kind = 'app';     graceful = $true; appPattern = '*OpenAI.Codex*' }
            @{ proc = 'ProtonVPN.Client'; kind = 'exe';     graceful = $false }
            @{ proc = 'copilotapphost';   kind = 'none';    graceful = $false }
            @{ proc = 'copilotapp';       kind = 'exe';     graceful = $false }
            @{ proc = 'Spotify';          kind = 'exe';     graceful = $true }
            @{ proc = 'Discord';          kind = 'exe';     graceful = $true }
            @{ proc = 'WidgetBoard';      kind = 'none';    graceful = $false }
            @{ proc = 'Widgets';          kind = 'none';    graceful = $false }
        )
        $startApps = $null
        foreach ($t in $targets) {
            $procs = @(Get-Process -Name $t.proc -ErrorAction SilentlyContinue)
            if ($procs.Count -eq 0) { continue }

            $entry = $null
            if ($t.kind -eq 'browser' -or $t.kind -eq 'exe') {
                $exePath = $null
                foreach ($pr in $procs) {
                    try {
                        if ($pr.Path -and (Test-Path -LiteralPath $pr.Path)) { $exePath = $pr.Path; break }
                    } catch {}
                }
                if ($exePath) {
                    if ($t.proc -eq 'ProtonVPN.Client') {
                        $launcherExe = Join-Path (Split-Path $exePath -Parent) 'ProtonVPN.Launcher.exe'
                        $parentLauncher = Join-Path (Split-Path (Split-Path $exePath -Parent) -Parent) 'ProtonVPN.Launcher.exe'
                        if (Test-Path -LiteralPath $launcherExe) { $exePath = $launcherExe }
                        elseif (Test-Path -LiteralPath $parentLauncher) { $exePath = $parentLauncher }
                    }
                    $key = "$($t.kind):$($exePath.ToLowerInvariant())"
                    if (-not $seen.ContainsKey($key)) {
                        $seen[$key] = $true
                        $argsList = if ($t.kind -eq 'browser') { @('--restore-last-session') } else { @() }
                        $entry = [pscustomobject]@{ name = $t.proc; kind = $t.kind; path = $exePath; args = $argsList }
                    }
                }
            } elseif ($t.kind -eq 'app') {
                if ($null -eq $startApps) {
                    try { $startApps = @(Get-StartApps) } catch { $startApps = @() }
                }
                $match = $startApps | Where-Object { $_.AppID -like $t.appPattern } | Select-Object -First 1
                if ($match -and $match.AppID) {
                    $key = "app:$($match.AppID.ToLowerInvariant())"
                    if (-not $seen.ContainsKey($key)) {
                        $seen[$key] = $true
                        $entry = [pscustomobject]@{ name = $t.proc; kind = 'app'; path = $match.AppID; args = @() }
                    }
                }
            }
            if ($null -ne $entry) { $saved.Add($entry) }
        }
    }

    if ($CloseExplorer -and @(Get-Process -Name explorer -ErrorAction SilentlyContinue).Count -gt 0) {
        $expPath = Join-Path $env:WINDIR 'explorer.exe'
        if (-not $seen.ContainsKey('explorer')) {
            $seen['explorer'] = $true
            $saved.Add([pscustomobject]@{ name = 'explorer'; kind = 'explorer'; path = $expPath; args = @() })
        }
    }

    if ($saved.Count -gt 0 -and $RestoreFile) {
        try {
            $dir = Split-Path -Parent $RestoreFile
            if ($dir -and -not (Test-Path -LiteralPath $dir)) { New-Item -ItemType Directory -Path $dir -Force | Out-Null }
            $saved | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath $RestoreFile -Encoding UTF8
        } catch {}
    }

    if ($CloseApps) {
        # Signal all graceful windows first and share one bounded 2 s drain window
        # instead of blocking up to 2 s sequentially per browser/app.
        $gracefulNames = @($targets | Where-Object { $_.graceful } | ForEach-Object { [string]$_.proc })
        foreach ($name in $gracefulNames) {
            foreach ($proc in @(Get-Process -Name $name -ErrorAction SilentlyContinue)) {
                try {
                    if ($proc.MainWindowHandle -ne [IntPtr]::Zero) { $null = $proc.CloseMainWindow() }
                } catch {}
            }
        }
        $deadline = (Get-Date).AddMilliseconds(2000)
        while ((Get-Date) -lt $deadline) {
            $stillOpen = $false
            foreach ($name in $gracefulNames) {
                if (@(Get-Process -Name $name -ErrorAction SilentlyContinue).Count -gt 0) { $stillOpen = $true; break }
            }
            if (-not $stillOpen) { break }
            Start-Sleep -Milliseconds 150
        }
        foreach ($t in $targets) {
            Get-Process -Name $t.proc -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
        }
    }
    if ($CloseExplorer) {
        $null = Stop-ExplorerClean
    }

    $closedNames = @($saved | ForEach-Object { $_.name })
    if ($closedNames.Count -gt 0) {
        Write-Host "vram saver: closed $($closedNames -join ', ')"
    } else {
        Write-Host "vram saver: enabled (no target apps running)"
    }
    return ,($saved.ToArray())
}

function Exit-VramSaver {
    param([object[]]$Saved, [string]$RestoreFile)
    if ($null -eq $Saved -or $Saved.Count -eq 0) {
        if ($RestoreFile -and (Test-Path -LiteralPath $RestoreFile)) {
            Remove-Item -LiteralPath $RestoreFile -Force -ErrorAction SilentlyContinue
        }
        return
    }

    $explorerEntries = @($Saved | Where-Object { $_.kind -eq 'explorer' })
    if ($explorerEntries.Count -gt 0) {
        Ensure-ShellWinType
        $hung = @(Get-Process -Name explorer -ErrorAction SilentlyContinue | Where-Object { $_.MainWindowHandle -ne [IntPtr]::Zero -and -not $_.Responding })
        if ($hung.Count -gt 0) {
            $hung | Stop-Process -Force -ErrorAction SilentlyContinue
            Start-Sleep -Milliseconds 600
        }
        if ([LarpVramSaver.ShellWin]::FindWindow('Shell_TrayWnd', $null) -eq [IntPtr]::Zero) {
            $expPath = if ($explorerEntries[0].path) { $explorerEntries[0].path } else { Join-Path $env:WINDIR 'explorer.exe' }
            try {
                Start-Process -FilePath $expPath -ErrorAction Stop | Out-Null
                Write-Host "vram saver: restarted explorer"
            } catch {}
        }
    }

    if ($RestoreFile -and (Test-Path -LiteralPath $RestoreFile)) {
        Remove-Item -LiteralPath $RestoreFile -Force -ErrorAction SilentlyContinue
    }
}
Write-Host "game: $title, as an Xbox Series $(if ($SeriesS) { 'S' } else { 'X' })"
Write-Host "options.ini: frame rate $($opt['frame_rate']) (default: the game's settings, F10 or the launcher), stream budget $($opt['stream_budget'])"
Write-Host "log:  $log"
$vramRestoreFile = Join-Path (Split-Path -Parent $log) 'vram-saver-restore.json'
$vramSaved = @()
$exitCode = 1
try {
    $vramSaved = Enter-VramSaver -CloseApps ($mine['vram_saver'] -eq 'on') -CloseExplorer ($mine['vram_saver_explorer'] -eq 'on') -RestoreFile $vramRestoreFile
    $p = Start-Process -FilePath (Join-Path $bin 'larp.exe') -ArgumentList $args_ -NoNewWindow -PassThru `
        -RedirectStandardOutput $log -RedirectStandardError "$log.err"
    $null = $p.Handle
if ($BenchRuns -gt 0) {
    # The runs start by themselves once the world is there; each adds a line to results.csv. After the last one
    # the game's window is asked to close as a click on its X asks (WM_SYSCOMMAND with SC_CLOSE: larp ends the
    # title on that; a bare WM_CLOSE only takes the window away and leaves the game running without one). A game
    # that is still there a minute later is ended.
    $results = Join-Path $env:LARP_DATA_DIR 'benchmark\results.csv'
    $lines = { if (Test-Path $results) { @(Import-Csv -LiteralPath $results).Count } else { 0 } }
    $before = & $lines
    Write-Host "benchmark: $BenchRuns run(s); get into the world (Enter at the title screen), the rides start by themselves"
    while (-not $p.HasExited -and ((& $lines) - $before) -lt $BenchRuns) { Start-Sleep -Seconds 2 }
    if (-not $p.HasExited) {
        Start-Sleep -Seconds 3
        Add-Type -Namespace LarpLaunch -Name Win -MemberDefinition '[DllImport("user32.dll")] public static extern bool PostMessage(System.IntPtr h, uint m, System.IntPtr w, System.IntPtr l);'
        Get-Process -Id $p.Id -ErrorAction SilentlyContinue | Where-Object { $_.MainWindowHandle -ne 0 } | ForEach-Object { [void][LarpLaunch.Win]::PostMessage($_.MainWindowHandle, 0x0112, [IntPtr]0xF060, [IntPtr]::Zero) }
        if (-not $p.WaitForExit(60000)) { Write-Host 'benchmark: the game did not close by itself, ending it'; try { $p.Kill() } catch { } }
    }
}
    $p.WaitForExit()
    if (Test-Path -LiteralPath "$log.err") {
        try {
            $inFs = [IO.File]::Open("$log.err", [IO.FileMode]::Open, [IO.FileAccess]::Read, [IO.FileShare]::ReadWrite)
            try {
                $outFs = [IO.File]::Open($log, [IO.FileMode]::Append, [IO.FileAccess]::Write, [IO.FileShare]::Read)
                try { $inFs.CopyTo($outFs) } finally { $outFs.Dispose() }
            } finally { $inFs.Dispose() }
        } catch {}
        Remove-Item -LiteralPath "$log.err" -Force -ErrorAction SilentlyContinue
    }
    $exitCode = $p.ExitCode
} finally {
    Exit-VramSaver -Saved $vramSaved -RestoreFile $vramRestoreFile
}
Write-Host "exit $exitCode"
exit $exitCode

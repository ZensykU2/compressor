param(
    [string]$Folder = "data/silesia",
    [ValidateSet("compact", "standard", "max")]
    [string]$ProfileName = "standard",
    [ValidateRange(1, 65536)][int]$Threads = 1,
    [string]$BlockSize,
    [string]$Memory,
    [ValidateRange(1, 1000)][int]$Runs = 1,
    [switch]$Native,
    [switch]$Prefetch,
    [switch]$SkipComparisons
)

$ErrorActionPreference = "Stop"
if (!$BlockSize) {
    $BlockSize = if ($ProfileName -eq "compact") { "8M" } else { "64M" }
}
$memoryArgs = @()
$budget = "automatic"
if ($Memory) {
    $memoryArgs = @("--memory", $Memory)
    $budget = $Memory
}
$build = @("build", "--release", "--locked", "--quiet")
if ($Prefetch) { $build += @("--features", "prefetch") }
# Apply the CPU setting to both the codec library and the CLI for this build.
$oldFlags = $env:RUSTFLAGS
try {
    if ($Native) { $env:RUSTFLAGS = "$oldFlags -Ctarget-cpu=native".Trim() }
    cargo @build
    if ($LASTEXITCODE -ne 0) { throw "Release build failed" }
} finally {
    if ($Native) { $env:RUSTFLAGS = $oldFlags }
}
$exe = (Resolve-Path -LiteralPath "./target/release/compressor.exe").Path

function Measure-CodecRun([string[]]$Arguments) {
    $info = [Diagnostics.ProcessStartInfo]::new($exe)
    $info.UseShellExecute = $false
    $info.CreateNoWindow = $true
    if ($null -ne $info.ArgumentList) {
        foreach ($arg in $Arguments) { $info.ArgumentList.Add($arg) }
    } else {
        # Windows PowerShell 5.1 has only the Arguments string.
        $info.Arguments = ($Arguments | ForEach-Object { '"' + $_ + '"' }) -join ' '
    }
    $watch = [Diagnostics.Stopwatch]::StartNew()
    $child = [Diagnostics.Process]::Start($info)
    try {
        $peak = 0
        # Sample the OS high-water mark while the process is still alive.
        do {
            $child.Refresh()
            $peak = [Math]::Max([long]$peak, [long]$child.PeakWorkingSet64)
        } until ($child.WaitForExit(5))
        $watch.Stop()
        if ($child.ExitCode -ne 0) { throw "Codec failed with exit code $($child.ExitCode)" }
        [pscustomobject]@{
            Wall = $watch.Elapsed.TotalSeconds
            Cpu = $child.TotalProcessorTime.TotalSeconds
            Peak = $peak / 1MB
        }
    } finally {
        $child.Dispose()
    }
}

function Get-Median([double[]]$Values) {
    $ordered = @($Values | Sort-Object)
    ($ordered[($ordered.Count - 1) -shr 1] + $ordered[$ordered.Count -shr 1]) / 2
}

function Get-ComparisonSize($Tool, $Level, $Suffix) {
    if ($SkipComparisons -or !(Get-Command $Tool -ErrorAction SilentlyContinue)) { return "-" }
    & $Tool $Level -k -f -q $copy
    if ($LASTEXITCODE -ne 0) { throw "$Tool failed" }
    (Get-Item -LiteralPath "$copy.$Suffix").Length
}

$tmp = New-Item -ItemType Directory -Path (Join-Path $PSScriptRoot "target/bench-$([guid]::NewGuid())")
$archive = Join-Path $tmp "x.cmp"
$decoded = Join-Path $tmp "x.out"
$copy = Join-Path $tmp "x"
try {
    "Profile $ProfileName, native=$Native, prefetch=$Prefetch, $Threads thread(s), $BlockSize blocks, $budget budget, $Runs measured run(s)"
    "| File | Original | Compressed | Enc s | Dec s | Enc CPU s | Dec CPU s | Enc peak MiB | Dec peak MiB | gzip -9 | xz -9 | zstd -19 |"
    "|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|"
    foreach ($file in Get-ChildItem -LiteralPath $Folder -File) {
        if ($file.Extension -ne "") { continue }
        $hash = (Get-FileHash -LiteralPath $file.FullName).Hash
        $encoded = @()
        $restored = @()
        $reference = $null
        # With repetitions, discard one warm-up pair.
        $first = if ($Runs -gt 1) { 0 } else { 1 }
        for ($i = $first; $i -le $Runs; $i++) {
            $enc = Measure-CodecRun (@("compress", "-t", $Threads, "--block-size", $BlockSize,
                "--profile", $ProfileName, $file.FullName, $archive) + $memoryArgs)
            $dec = Measure-CodecRun (@("decompress", "-t", $Threads, $archive, $decoded) + $memoryArgs)
            if ((Get-FileHash -LiteralPath $decoded).Hash -ne $hash) { throw "Roundtrip failed on $file" }
            $packedHash = (Get-FileHash -LiteralPath $archive).Hash
            if ($reference -and $packedHash -ne $reference) { throw "Archive changed between runs on $file" }
            $reference = $packedHash
            if ($i -gt 0) {
                $encoded += $enc
                $restored += $dec
            }
        }
        if (!$SkipComparisons) { Copy-Item -LiteralPath $file.FullName -Destination $copy -Force }
        $values = @(
            $file.Name
            $file.Length
            (Get-Item -LiteralPath $archive).Length
            [Math]::Round((Get-Median $encoded.Wall), 3)
            [Math]::Round((Get-Median $restored.Wall), 3)
            [Math]::Round((Get-Median $encoded.Cpu), 3)
            [Math]::Round((Get-Median $restored.Cpu), 3)
            [Math]::Round(($encoded.Peak | Measure-Object -Maximum).Maximum, 2)
            [Math]::Round(($restored.Peak | Measure-Object -Maximum).Maximum, 2)
            Get-ComparisonSize gzip -9 gz
            Get-ComparisonSize xz -9 xz
            Get-ComparisonSize zstd -19 zst
        )
        "| " + ($values -join " | ") + " |"
    }
} finally {
    foreach ($path in @($archive, $decoded, $copy, "$copy.gz", "$copy.xz", "$copy.zst")) {
        if (Test-Path -LiteralPath $path) { Remove-Item -LiteralPath $path }
    }
    Remove-Item -LiteralPath $tmp.FullName
}

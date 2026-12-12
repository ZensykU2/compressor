param(
    [ValidateSet("decode", "roundtrip")]
    [string]$Target = "decode",
    [ValidateRange(1, 86400)]
    [int]$Seconds = 180
)

$ErrorActionPreference = "Stop"
$oldFlags = $env:RUSTFLAGS
Push-Location -LiteralPath (Split-Path -Parent $PSScriptRoot)
try {
    $tool = ".\target\fuzz-tools\bin\cargo-fuzz.exe"
    if (!(Test-Path -LiteralPath $tool)) {
        cargo install --locked --root target/fuzz-tools cargo-fuzz --version 0.13.2
        if ($LASTEXITCODE) { throw "Could not install cargo-fuzz" }
    }

    # MSVC supplies the coverage symbols in this library even without ASan.
    $env:RUSTFLAGS = "$oldFlags -Clink-arg=clang_rt.asan_dynamic_runtime_thunk-x86_64.lib".Trim()
    & $tool fuzz run -s none $Target -- "-max_total_time=$Seconds" -max_len=4096 -print_final_stats=1
    if ($LASTEXITCODE) { throw "cargo-fuzz exited with code $LASTEXITCODE" }
} finally {
    $env:RUSTFLAGS = $oldFlags
    Pop-Location
}

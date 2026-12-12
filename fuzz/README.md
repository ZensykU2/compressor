# Round-trip fuzzing

Run the following commands from the repository root. The separate Cargo
workspace keeps libFuzzer out of the release binary.

```sh
cargo install --locked cargo-fuzz
cargo +nightly fuzz run roundtrip -- -runs=5000 -max_len=4096
```

The target uses the same codec as the CLI. Each input supplies up to 4 KiB
of original data and selects a profile and one to three blocks. The target
checks that decoding restores the exact bytes and that decoding an incomplete
prefix of the resulting archive reports `UnexpectedEof`. It does not exercise
arbitrary archive bytes or the CLI's file replacement logic.

## Windows x64 with MSVC

On the tested Visual Studio Build Tools installation, libFuzzer needs the
coverage symbols from the MSVC runtime library below. This PowerShell variant
runs with coverage feedback and assertions. AddressSanitizer is disabled.

```powershell
cargo install --locked --root target/fuzz-tools cargo-fuzz
$oldFlags = $env:RUSTFLAGS
try {
    $env:RUSTFLAGS = "$oldFlags -Clink-arg=clang_rt.asan_dynamic_runtime_thunk-x86_64.lib"
    .\target\fuzz-tools\bin\cargo-fuzz.exe fuzz run -s none roundtrip -- -runs=5000 -max_len=4096
} finally {
    $env:RUSTFLAGS = $oldFlags
}
```

# Codec fuzzing

The two targets use the same codec as the CLI. The separate Cargo workspace
keeps libFuzzer out of the release binary. Neither target writes decoded files.

- `decode` passes the input directly to the decoder. A successful decode and
  a regular error are both acceptable. A panic fails the run. Output goes to
  a sink. The 64 MiB codec budget limits block allocations. The process also
  needs memory for libFuzzer, the runtime and its input corpus.
- `roundtrip` uses up to 4 KiB of original data and selects a profile and
  one to three blocks. It checks that decoding restores the exact bytes and
  that an incomplete prefix of the archive reports `UnexpectedEof`.

Run from the repository root. On a system with Rust nightly and the default
sanitizer available, run each target for three minutes.

```sh
cargo install --locked cargo-fuzz
cargo +nightly fuzz run decode -- -max_total_time=180 -max_len=4096
cargo +nightly fuzz run roundtrip -- -max_total_time=180 -max_len=4096
```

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

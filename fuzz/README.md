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

From the repository root, run one of these PowerShell commands.

```powershell
.\fuzz\run.ps1
.\fuzz\run.ps1 -Target roundtrip -Seconds 30
```

The first command runs `decode` for three minutes. The second runs the
round-trip check for 30 seconds. On first use the script installs
`cargo-fuzz` under `target/fuzz-tools` and calls the executable directly.
It leaves the global Cargo installation and PATH unchanged.

This setup was tested on stable Rust 1.99.1 with Visual Studio Build Tools
and the x64 MSVC coverage runtime. It uses coverage feedback with
AddressSanitizer disabled. The script restores `RUSTFLAGS` on exit.

Both targets keep local inputs in `fuzz/corpus/<target>`. To start the
decoder test with examples of your own, put small, non-sensitive MLCM
archives in `fuzz/corpus/decode`. The corpus is ignored by Git.

# compressor

A lossless file compressor written in Rust. It models each block independently
and stores the original bytes when compression would make that block larger.

## Quick start

Build the release binary and try a round trip in PowerShell with an existing
file named `input.bin`.

```powershell
cargo build --release --locked
.\target\release\compressor.exe compress input.bin archive.mlcm
.\target\release\compressor.exe decompress archive.mlcm restored.bin
(Get-FileHash input.bin).Hash -eq (Get-FileHash restored.bin).Hash
```

The last command should return `True`. A successful run replaces the destination.
The decoder reads the profile and block boundaries from the archive.

## Choosing a profile

| Profile | Default block size | When to use it |
|---|---:|---|
| `standard` | 64 MiB | Start here for general use. |
| `compact` | 8 MiB | Reduce memory use with smaller model tables. |
| `max` | 64 MiB | Try larger model tables when archive size matters most. |

```powershell
.\target\release\compressor.exe compress input.bin compact.mlcm --profile compact --memory 64M
.\target\release\compressor.exe compress input.bin parallel.mlcm -t 8 --block-size 8M
.\target\release\compressor.exe decompress parallel.mlcm restored.bin -t 8
```

## Threads, block size and memory

`-t N` allows up to N workers. The default is one. Each worker needs its own
block. A 48 MiB file fits in a single 64 MiB block, so `-t 8` alone still uses
one worker. With `--block-size 8M` the same file has six blocks that can run
concurrently if CPU and memory allow.

Smaller blocks restart the model more often and can increase archive size.
The 64 MiB default gives the model more history. Any fixed block size is
reproducible. For the same input, profile and block size, changing the thread
count or memory budget preserves the exact archive bytes on successful runs.

`--memory SIZE` sets a shared budget for model tables, buffers and worker
overhead. Without it, the budget starts at 512 MiB and scales with the number
of usable workers. Each individual block must still fit within 512 MiB by
default. A small budget can limit parallelism or prevent a block from fitting.
The budget is an estimate, so the actual process working set can differ.
Sizes accept bytes or binary suffixes `K`, `M` and `G`.

See [benchmarks](BENCHMARKS.md) for measured sizes, memory use and timings.

## Archive compatibility

This build reads and writes MLCM v2. Its CRC-32 covers each block's zero-based
position, packed bytes and original bytes. Moving a complete block to another
position or replacing it with a copy of a different block invalidates its CRC.
Anyone able to edit an archive can also recompute the CRC, so it provides no
authentication.

For an MLCM v1 archive, decompress with a v1 build (for example, commit
`2883272`) before compressing again with v2. Keep the original until you
have verified the restored file.

## License

[MIT](LICENSE)

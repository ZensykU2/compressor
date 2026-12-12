# compressor

A lossless compressor for single files, written in Rust. It works best when
you can spend CPU time once to save space on data you rarely need to read.

## When to use it

A good first job is a **monthly database export**. Once the export finishes,
compress the plain SQL, CSV or XML file overnight. Restore it to a separate
file, verify the contents and compare the sizes before changing your retention
policy. Repeated column names, tags and record layouts give the model useful
patterns to learn.

| Your situation | What to try |
|---|---|
| Storing rotated application logs or JSON exports | Start with `standard` on one representative file. Use a closed log so it cannot grow during compression. |
| Archiving on a machine with little free RAM | Use `--profile compact --memory 64M` and one worker. Test restoration with the same budget. |
| Uploading a large export over a slow connection | Compare the upload time saved with the time to compress and restore. Try `-t 8 --block-size 8M` if you have spare CPU and RAM. |
| Keeping a rarely accessed snapshot for a long time | Compare `max` with `standard`. Keep a compatible decoder and a separate backup, and test recovery periodically. |

**A measured example.** On the [Silesia corpus](BENCHMARKS.md#silesia-corpus),
the `xml` file shrank from 5,345,280 to 350,819 bytes with `standard`. Packing
a gzip-compressed copy of that same file grew it from 661,899 to 661,933
bytes. A block that fails to shrink is stored verbatim, but the file and
block headers still take space.

**When to skip it.** Already compressed files such as ZIP, JPEG and MP4
usually have little space left to save. A time-critical pipeline may also
spend more time compressing than it saves in transfer. For example, the
[parallel benchmark](BENCHMARKS.md#parallel-encoding) took about nine seconds
just to encode a 49 MiB file using eight requested threads.

**What the archive preserves.** MLCM stores the contents of one file.
For a directory tree, filenames or permissions, create an uncompressed
tar archive first. Anyone receiving an MLCM file needs a compatible decoder.

## Quick start

Build the release binary and try a round trip in PowerShell with an existing
file named `input.bin`. Choose unused output paths. A successful run replaces
the destination.

```powershell
cargo build --release --locked
if ($LASTEXITCODE) { throw "Build failed" }
.\target\release\compressor.exe compress input.bin archive.mlcm
if ($LASTEXITCODE) { throw "Compression failed" }
.\target\release\compressor.exe decompress archive.mlcm restored.bin
if ($LASTEXITCODE) { throw "Restore failed" }
(Get-FileHash input.bin).Hash -eq (Get-FileHash restored.bin).Hash
Get-Item input.bin, archive.mlcm | Select-Object Name, Length
```

The hash comparison should return `True`. The table shows whether the archive
saved any space. The decoder reads the profile and block boundaries from the
archive. If it reports `archive is truncated`, check that the copy or transfer
finished and retrieve a complete copy before retrying.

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

## Development

Run `cargo test --locked` for the regression tests. See the
[decoder and round-trip fuzzing guide](fuzz/README.md) for longer randomized checks.

## License

[MIT](LICENSE)

# MLCM v1 benchmarks

Measurements use Windows x86-64 and Rust 1.99.1 with the default release build.
Archive sizes include all headers. Peak memory is the Windows peak working set
of the encoder process, in MiB.

## Silesia corpus

The corpus contains 12 files totalling 211,938,580 bytes. Each file was encoded
separately with one worker. All 48 decoded files matched the originals byte for
byte. The peak column shows the largest working set across the 12 runs.

| Profile | Block size | Total archive bytes | Peak MiB |
|---|---:|---:|---:|
| compact | 8 MiB | 44,217,584 | 49.91 |
| compact | 64 MiB | 43,769,741 | 99.51 |
| standard | 64 MiB | 42,744,028 | 183.14 |
| max | 64 MiB | 42,465,908 | 294.99 |

## Parallel encoding

Silesia's `mozilla` file (51,220,480 bytes), standard profile, AMD Ryzen 7 9800X3D.
Each row is one run. Wall time includes process startup and file I/O.

| Threads requested | Block size | Blocks | Memory budget | Wall seconds | Peak MiB | Archive bytes |
|---:|---:|---:|---|---:|---:|---:|
| 8 | 64 MiB | 1 | automatic | 38.91 | 183.11 | 13,157,830 |
| 1 | 8 MiB | 7 | automatic | 36.89 | 133.84 | 13,436,657 |
| 8 | 8 MiB | 7 | 512 MiB | 17.14 | 386.41 | 13,436,657 |
| 8 | 8 MiB | 7 | automatic | 11.57 | 871.50 | 13,436,657 |

The default 64 MiB block fits the entire file, so only one worker can run.
With 8 MiB blocks the 512 MiB budget admitted three full blocks at a time.
The automatic budget allowed all seven. The three 8 MiB runs produced
byte-identical archives and the decoded file matched the original.
Restarting the model at each block boundary increased the archive by
278,827 bytes compared with a single block.

## Reproduce

```powershell
.\bench.ps1 -ProfileName compact -SkipComparisons
.\bench.ps1 -ProfileName compact -BlockSize 64M -SkipComparisons
.\bench.ps1 -ProfileName standard -SkipComparisons
.\bench.ps1 -ProfileName max -SkipComparisons
.\bench.ps1 -Threads 8 -BlockSize 8M -Memory 512M -SkipComparisons
.\bench.ps1 -Threads 8 -BlockSize 8M -SkipComparisons
```

Use `-Folder` to select a directory of extensionless input files. The script
compares SHA-256 hashes after decoding. With `-Runs 5` it discards a warm-up,
checks archive stability and reports median times and maximum memory.
It samples the peak working set every 5 ms, so it can miss a final peak
on short runs. The tables use the process high-water mark read after exit.

The automatic budget is the larger of 512 MiB and the usable worker count
times 64 MiB (compact), 256 MiB (standard) or 384 MiB (max). Each block
must still fit within 512 MiB on its own. An explicit `--memory` sets both
limits. The budget covers model and buffer estimates plus headroom.
Actual process memory varies with the allocator and runtime.

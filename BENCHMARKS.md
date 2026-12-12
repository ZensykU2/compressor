# MLCM v2 benchmarks

Measured on Windows x86-64 with an AMD Ryzen 7 9800X3D and Rust 1.99.1
using the default release build. Archive sizes include all headers.
Peak memory is the Windows peak working set of an individual encoder process.

## Silesia corpus

The corpus contains 12 files totalling 211,938,580 bytes. Each file used one
codec worker. Up to eight files ran concurrently for this size and memory check.
The table reports the total archive size and the highest per-process peak
for each configuration.

| Profile | Block size | Total archive bytes | Peak MiB |
|---|---:|---:|---:|
| compact | 8 MiB | 44,217,584 | 49.80 |
| compact | 64 MiB | 43,769,741 | 99.54 |
| standard | 64 MiB | 42,744,028 | 183.15 |
| max | 64 MiB | 42,465,908 | 295.00 |

All 48 decoded files matched their inputs byte for byte. Compared with the
corresponding v1 archives, only the version byte and the CRC fields changed.
The block index used by v2 is implicit, so it adds no bytes.

## Parallel encoding

The input was Silesia's `mozilla` (51,220,480 bytes) with the standard profile.
After one warm-up per configuration, we ran three rounds with one encoder
process at a time, rotating the starting configuration each round. Wall and
CPU times are separate medians. Wall time includes process startup and file I/O.
CPU time sums user and kernel time across all threads. Peak memory is the
maximum across the three measured runs.

| Threads requested | Block size | Budget | Wall (s) | CPU (s) | Peak MiB | Archive bytes |
|---:|---:|---|---:|---:|---:|---:|
| 8 | 64 MiB | automatic | 36.293 | 35.984 | 183.21 | 13,157,830 |
| 1 | 8 MiB | automatic | 35.664 | 34.594 | 133.85 | 13,436,657 |
| 8 | 8 MiB | 512 MiB | 16.405 | 44.844 | 386.48 | 13,436,657 |
| 8 | 8 MiB | automatic | 9.178 | 47.391 | 871.54 | 13,436,657 |

The default 64 MiB block fits the entire file, so only one worker can run.
With 8 MiB blocks the 512 MiB budget admitted three full blocks at a time.
The automatic budget allowed all seven. With eight threads and 8 MiB
blocks, the automatic budget reduced wall time by 44% compared with the
512 MiB budget. CPU time rose by 6% and peak memory more than doubled.

All runs with the same block size produced byte-identical archives. Both
distinct archives decoded to the original file. Restarting the model at
each block boundary increased the archive by 278,827 bytes (2.12%).

## Reproduce

Run the four corpus configurations from the repository root with the
extensionless Silesia files in `data/silesia`.

```powershell
.\bench.ps1 -ProfileName compact -SkipComparisons
.\bench.ps1 -ProfileName compact -BlockSize 64M -SkipComparisons
.\bench.ps1 -ProfileName standard -SkipComparisons
.\bench.ps1 -ProfileName max -SkipComparisons
```

To measure the four thread and memory settings for `mozilla` individually,
use the following commands.

```powershell
$settings = @{
    Folder = 'data/silesia/mozilla'
    Runs = 3
    SkipComparisons = $true
}
.\bench.ps1 @settings -Threads 8
.\bench.ps1 @settings -Threads 1 -BlockSize 8M
.\bench.ps1 @settings -Threads 8 -BlockSize 8M -Memory 512M
.\bench.ps1 @settings -Threads 8 -BlockSize 8M
```

The script processes files sequentially and pairs each encode with a decode.
It checks SHA-256 hashes after decoding. With `-Runs 3` it discards one warm-up,
checks archive stability and reports median times and maximum memory.
It samples the peak working set every 5 ms, so it can miss a final peak
on short runs. The tables use the process high-water mark read after exit.

The automatic budget is the larger of 512 MiB and the usable worker count
times 64 MiB (compact), 256 MiB (standard) or 384 MiB (max). Each block
must still fit within 512 MiB on its own. An explicit `--memory` sets both
limits.

See the [README](README.md#threads-block-size-and-memory) for the trade-offs
between parallelism, memory and archive size.

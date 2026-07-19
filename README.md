# brc

A solution to the [1 Billion Row Challenge](https://github.com/gunnarmorling/1brc) in Rust.

Mmaps 13GB input file with 1 billion rows, reads, parses, aggregates, and writes results in 1.2 seconds

Hand-rolled low-latency parser with unsafe pointer, branch minimization, float parsed as fixed-point integer, SIMD memchr, etc.

Follows map-reduce pattern, distributing work to thread workers.

Elapsed before pool: 654.45µs

Elapsed after map and reduce: 1.20s

Elapsed after sort: 1.20s

Total Elapsed: 1.21s

CPU: Intel Core i5-14400F (10 cores: 6P+4E, up to 4.7 GHz)

RAM: 32 GB, DDR5

OS: NixOS 26.05, kernel 6.18

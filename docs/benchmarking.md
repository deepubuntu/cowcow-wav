# Benchmarking

The first CowCow milestone is correctness under failure. Speed matters after resume, verification, and priority ordering are reliable.

Benchmarks to add:

- BLAKE3 hashing throughput
- fixed chunking throughput
- manifest write throughput
- local filesystem sync throughput
- resume overhead
- memory usage estimate during chunking

FastCDC, compression, and parallel uploads should be benchmarked against the fixed-size chunking baseline.

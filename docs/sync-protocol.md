# Sync Protocol

The MVP sync sink is a local filesystem path. It behaves like an object store so the same flow can later support S3-compatible storage.

Sync order:

1. Read samples, chunks, priority results, policy, and previous sync state.
2. Filter out held samples.
3. Sort uploadable samples by sync class and priority score.
4. Copy each chunk to `destination/chunks/<hash-prefix>/<hash>`.
5. Recompute the destination chunk hash.
6. Append a verified sync state record.
7. Write the sample manifest only after all chunks for that sample verify.

If the process dies, `--resume` skips chunks that were already verified and continues from the remaining work.

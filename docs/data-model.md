# Data Model

CowCow stores audit-friendly JSONL records in the project directory.

Core records:

- `Sample`: one source file, its modality, file hash, metadata, QC status, priority score, sync class, privacy status, and review status.
- `ChunkDescriptor`: one content-addressed chunk with sample id, offset, size, BLAKE3 hash, local path, and timestamp.
- `QcResult`: local quality checks with `pass`, `warn`, or `fail`.
- `PriorityResult`: score, sync class, and human-readable reasons.
- `JournalEvent`: append-only event with timestamp, event type, optional sample id, and JSON payload.

The model is intentionally conservative: low priority does not mean worthless, failed QC does not mean deletion, and privacy risk routes to hold.

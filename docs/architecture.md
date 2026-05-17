# CowCow Architecture

CowCow is a local-first priority data plane for physical AI data. The CLI is the product surface. The MVP is designed to prove that CowCow can ingest files, chunk them, verify them, rank them, sync important data first, resume after failure, and explain what happened.

## Boundaries

CowCow does not replace MCAP, Zenoh, ReductStore, rclone, restic, lakeFS, or Holoscan.

CowCow owns the missing edge layer:

- local sample registration
- provenance and manifests
- chunk integrity
- priority and policy decisions
- offline queueing
- resumable sync
- reports that prove chain of custody

## Workspace

```text
crates/
  cowcow-cli       CLI commands
  cowcow-core      models, project layout, manifests, hashing, chunking, journal
  cowcow-ingest    file walking and modality detection
  cowcow-qc        cheap local quality checks
  cowcow-priority  deterministic priority scoring
  cowcow-policy    hold/upload policy decisions
  cowcow-sync      priority-aware resumable filesystem sync
  cowcow-ai        future local AI adapter traits
  cowcow-report    dataset, integrity, and sync reports
```

The old speech collection code remains in the repository for reference, but the active workspace now uses the `crates/` layout.

## Data Flow

```text
files on disk
  -> ingest
  -> sample manifest
  -> fixed chunks
  -> chunk manifest
  -> QC JSONL
  -> priority queue
  -> filesystem sync
  -> remote chunks + sample manifests
  -> verify + reports
```

Every major step appends an event to `.cowcow/journal.jsonl`.

## MVP Guarantees

- Raw source files are not moved during ingest.
- BLAKE3 hashes identify files and chunks.
- Chunks are stored by content hash under `.cowcow/chunks/`.
- Duplicate chunks are stored once locally.
- QC never deletes or rejects data automatically.
- Priority decisions include human-readable reasons.
- Policy and privacy risks route data to `hold`.
- Sync uploads chunks before sample manifests.
- Resume state is written after each verified chunk.
- Verification exits nonzero if chunk integrity fails.

## Sync Classes

`urgent` data moves first. Examples include safety events, rare event tags, collisions, hard braking, model uncertainty, and sensor failure.

`high` data is valuable but less immediate. Examples include unusual environments, QC warnings, and incomplete but recoverable metadata.

`normal` data is ordinary valid material.

`low` data is still preserved locally but is not bandwidth-critical.

`hold` data should not be uploaded until policy, consent, privacy, or corruption issues are resolved.

## Future Integration Points

- MCAP import/export for robotics logs
- S3-compatible object storage
- FastCDC for content-defined chunking
- Parquet and WebDataset exports
- Ollama, ONNX, and other local model adapters
- Iroh-style peer-to-peer blob transfer
- simulation and curation reports for physical AI data factories

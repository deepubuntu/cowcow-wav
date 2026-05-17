# CowCow

CowCow is a Rust-based priority data plane for physical AI. It helps edge devices capture, verify, rank, and synchronize high-volume data when connectivity is unreliable.

In plain terms: CowCow decides what edge AI data deserves bandwidth first.

Robots, vehicles, drones, cameras, phones, and field devices can collect more data than teams can upload right away. CowCow keeps the raw data local, breaks it into verifiable chunks, explains why some samples should move first, and resumes safely after Wi-Fi or processes fail.

## Why It Matters

Physical AI teams do not just need more data. They need to know which data is urgent, trustworthy, private, corrupted, repetitive, or worth reviewing.

CowCow is built for the boring but important part of that workflow:

- ingest files without moving the originals
- compute fast BLAKE3 hashes
- split files into content-addressed chunks
- keep an append-only event journal
- run cheap local quality checks
- assign explainable sync priority
- hold data blocked by policy or privacy
- sync important chunks first
- resume after interrupted transfers
- prove local and remote hashes match
- generate dataset and integrity reports

CowCow does not delete raw data automatically.

## What CowCow Is Not

CowCow is not a dashboard. It is not a data labeling tool. It is not another dataset manager.

It also does not replace MCAP, Zenoh, ReductStore, rclone, restic, lakeFS, or NVIDIA Holoscan. Those projects already solve important problems. CowCow sits around the edge data flow as the local-first priority, provenance, and integrity layer.

## Quick Demo

```bash
cargo run -p cowcow-cli -- init fleet-demo
cargo run -p cowcow-cli -- ingest ./examples/dashcam-small --project fleet-demo
cargo run -p cowcow-cli -- chunk --project fleet-demo --chunk-size 64mb
cargo run -p cowcow-cli -- qc --project fleet-demo
cargo run -p cowcow-cli -- score --project fleet-demo
cargo run -p cowcow-cli -- sync ./remote --project fleet-demo --resume --priority urgent,high,normal
cargo run -p cowcow-cli -- verify --project fleet-demo
cargo run -p cowcow-cli -- report --project fleet-demo
```

The first useful demo is simple:

```text
100GB in.
Wi-Fi dies.
Process dies.
CowCow resumes.
Important clips moved first.
Hashes match.
Manifest proves chain of custody.
```

## Commands

`cowcow init <project_name>` creates a local project:

```text
project/
  cowcow.yml
  .cowcow/
    journal.jsonl
    chunks/
    manifests/
    queue/
    state.sqlite
  data/
  metadata/
  qc/
  reports/
  exports/
```

`cowcow ingest <path> --project <project_dir>` walks files, detects a basic modality, computes a file hash, registers each file as a sample, and writes journal events.

`cowcow chunk --project <project_dir> --chunk-size 64mb` splits registered files into fixed-size chunks, hashes each chunk, stores chunks by hash, and deduplicates matching chunks.

`cowcow qc --project <project_dir>` runs local checks. The MVP checks readability, metadata completeness, WAV duration when available, and placeholders for image/video checks.

`cowcow score --project <project_dir>` assigns a deterministic priority score and sync class: `urgent`, `high`, `normal`, `low`, or `hold`.

`cowcow sync <destination> --project <project_dir> --resume --priority urgent,high,normal` copies chunks and manifests to a local filesystem destination in priority order. A sample is not marked synced until its chunks are verified.

`cowcow verify --project <project_dir>` recomputes chunk hashes and checks sample-to-chunk mappings.

`cowcow report --project <project_dir>` writes machine-readable and human-readable reports under `reports/`.

`cowcow simulate network-failure <destination> --project <project_dir>` intentionally interrupts a sync and resumes it.

## Current MVP

This version proves correctness under failure before trying to be fast or smart.

Implemented now:

- Rust workspace with focused crates
- local project initialization
- multimodal file ingest
- BLAKE3 file and chunk hashing
- fixed-size chunking
- append-only JSONL manifests and journal
- cheap local QC
- rule-based priority scoring
- policy-aware hold behavior
- local filesystem sync
- resumable chunk upload state
- local verification
- dataset, sync, and integrity reports
- integration test for interrupted priority sync

## Roadmap

Phase 1 focuses on correctness: local ingest, fixed chunking, BLAKE3 hashing, JSONL manifests, local sync, resume, verify, and reports.

Phase 2 adds S3-compatible sync, zstd compression, FastCDC chunking, MCAP import/export, Parquet metadata export, and WebDataset export.

Phase 3 adds local AI triage adapters such as Ollama and ONNX. AI should rank and route data, not delete it by default.

Phase 4 adds peer-to-peer and store-and-forward sync with LAN discovery and chunk repair.

Phase 5 adds exports and reports for larger physical AI data factories, simulation gap analysis, scenario mining, and active data collection recommendations.

## Development

```bash
cargo check
cargo test
cargo fmt
```

Run the focused resume test:

```bash
cargo test -p cowcow-cli --test offline_resume
```

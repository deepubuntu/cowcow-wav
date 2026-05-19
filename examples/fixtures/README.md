# CowCow test fixtures

Small generated files for local testing. They are **not** real dashcam video, LiDAR scans, or audio captures.

Regenerate after changing the generator:

```bash
./scripts/generate-fixtures.sh
```

## Layout

| Path | Role |
|------|------|
| `video/*.mp4` | Video modality samples, including a larger file for chunking |
| `lidar/*.bin` | Generic binary / LiDAR-like payloads |
| `images/*.jpg` | Image modality |
| `telemetry/*.jsonl` | Generic binary telemetry |
| `private/consent_missing.raw` | Should score `hold` (privacy/consent) |
| `manifest.jsonl` | Per-file metadata, tags, and policy hints applied at ingest |

## Ingest

```bash
cargo run -p cowcow-cli -- ingest ./examples/fixtures --project fleet-demo
```

CowCow reads `manifest.jsonl` automatically when it sits in the ingest directory.

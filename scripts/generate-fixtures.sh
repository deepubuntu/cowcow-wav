#!/usr/bin/env bash
# Generate small multimodal fixture files for CowCow testing (not real sensor captures).
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
FIXTURES="$ROOT/examples/fixtures"

mkdir -p "$FIXTURES/video" "$FIXTURES/lidar" "$FIXTURES/images" "$FIXTURES/telemetry" "$FIXTURES/private"
find "$FIXTURES" -mindepth 1 ! -name README.md -delete 2>/dev/null || true

# Distinct payloads so hashes differ and chunking can be exercised.
printf 'COWCOW-FIXTURE-VIDEO-FRONT-ROUTINE-v1-%s' "$(date -u +%Y%m%d)" >"$FIXTURES/video/front_routine.mp4"
printf 'COWCOW-FIXTURE-VIDEO-REAR-ROUTINE-v1-%s' "$(date -u +%Y%m%d)" >"$FIXTURES/video/rear_routine.mp4"
printf 'COWCOW-FIXTURE-VIDEO-NEAR-MISS-SAFETY-v1-%s' "$(date -u +%Y%m%d)" >"$FIXTURES/video/near_miss.mp4"
printf 'COWCOW-FIXTURE-LIDAR-SCAN-001-v1' >"$FIXTURES/lidar/scan_001.bin"
printf 'COWCOW-FIXTURE-LIDAR-SCAN-002-v1' >"$FIXTURES/lidar/scan_002.bin"
printf 'COWCOW-FIXTURE-IMAGE-INSPECTION-v1' >"$FIXTURES/images/inspection.jpg"
printf 'COWCOW-FIXTURE-TELEMETRY-IMU-v1\n{"ax":0.1,"ay":0.0,"az":9.8}\n' >"$FIXTURES/telemetry/imu.jsonl"
printf 'COWCOW-FIXTURE-PRIVATE-SHOULD-HOLD-v1' >"$FIXTURES/private/consent_missing.raw"

# Multi-chunk payload (~48 KiB) for chunk/resume tests with small --chunk-size.
head -c 49152 /dev/zero | tr '\0' 'A' >"$FIXTURES/video/bulk_segment.mp4"

cat >"$FIXTURES/manifest.jsonl" <<'EOF'
{"file":"video/front_routine.mp4","device_id":"vehicle-01","sensor_id":"cam-front","tags":["routine"]}
{"file":"video/rear_routine.mp4","device_id":"vehicle-01","sensor_id":"cam-rear","tags":["routine"]}
{"file":"video/near_miss.mp4","device_id":"vehicle-01","sensor_id":"cam-front","tags":["safety","near_collision"]}
{"file":"video/bulk_segment.mp4","device_id":"vehicle-01","sensor_id":"cam-front","tags":["routine"]}
{"file":"lidar/scan_001.bin","device_id":"vehicle-01","sensor_id":"lidar-top","tags":["mapping"]}
{"file":"lidar/scan_002.bin","device_id":"vehicle-01","sensor_id":"lidar-top","tags":["mapping"]}
{"file":"images/inspection.jpg","device_id":"drone-02","sensor_id":"cam-down","tags":["inspection"]}
{"file":"telemetry/imu.jsonl","device_id":"vehicle-01","sensor_id":"imu-0","tags":["telemetry"]}
{"file":"private/consent_missing.raw","device_id":"vehicle-01","sensor_id":"mic-interior","privacy_status":"unsafe","consent_status":"missing"}
EOF

echo "Generated fixtures under $FIXTURES"

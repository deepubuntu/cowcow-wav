# Policy Engine

Project policy lives in `cowcow.yml`.

The MVP supports simple built-in decisions:

- `privacy_status == "unsafe"` holds a sample.
- `consent_status == "missing"` holds a sample.
- configured upload classes decide which classes sync.
- held samples are preserved locally and excluded from upload.

The policy engine is deliberately small for now. It should become more expressive only when real deployment rules require it.

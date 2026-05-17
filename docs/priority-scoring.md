# Priority Scoring

The MVP scorer is deterministic and rule based.

Inputs include:

- QC status
- modality
- size and metadata completeness
- user tags
- privacy and policy status
- placeholders for novelty, model uncertainty, and safety signals

Outputs include:

- `priority_score` from `0.0` to `1.0`
- `sync_class`: `urgent`, `high`, `normal`, `low`, or `hold`
- `reasons`: plain-language explanations
- `decision_type`: currently `rule_based_v0`

Bad QC can increase priority because it may reveal a sensor or capture failure. Privacy risk routes to `hold`, not deletion.

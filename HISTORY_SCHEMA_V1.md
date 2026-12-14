# NFDesk history schema v1

History lives at `NFDesk/.nfdesk/History/YYYY/MM/YYYY-MM-DD.jsonl`. The date and all event timestamps are UTC; date folders use the `ended_at` UTC date. Each non-empty line is one flat JSON object (`SessionHistoryEvent`) with `schema_version`, unique `event_id`, stable `session_id`, optional `task_id` and title, timer mode, outcome, planned and actual seconds, pause count, start/end timestamps, and an optional user supplied outcome note.

The flat object is the canonical v1 contract. Readers must ignore malformed lines and unknown future fields. The writer checks existing records by `session_id` before append, making finalization idempotent across retries and process restarts. Focus metrics count validated v1 focus events by task ID and sum `actual_duration_seconds`; estimates remain task metadata and are never overwritten by actuals.

The selected Vault's manifest timezone is currently not applied to history paths. UTC is deliberate for v1 history consistency. Daily Markdown uses the host's local calendar date, matching the date shown by the Planner.

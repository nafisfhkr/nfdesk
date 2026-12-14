# Changelog

## v0.2.0 (release candidate)

This candidate brings together the v0.1.5–v0.1.9 work for review.

- Rust timer state is checkpointed in the application data directory and recovered after restart. Focus events use an idempotent JSONL record keyed by session ID.
- Planner and a dynamically created Focus Companion share the Rust timer service. The companion is closed when the session is finalized.
- The Daily space provides Quick Note, Journal, Manifesting, and Reflection entries in the selected Vault. Files are created on first use and kept section-aware.
- Task detail shows estimates beside actual focused session counts and minutes derived from history.
- The mascot is an original SVG illustration with optional subtle motion. OS and in-app reduced-motion preferences disable animation.
- Package metadata is advanced to v0.2.0.
- JSONL history fields and the UTC date policy are specified in [HISTORY_SCHEMA_V1.md](HISTORY_SCHEMA_V1.md).

Legacy checklists and Daily Notes now support explicit backup-first, idempotent import/copy. Root-level legacy files stay in place, and a checklist already at the canonical NFDesk path is converted only after its original content has been backed up. Existing v0.1.1 timer preference keys are preserved in place; preference preview/backup and upgrade verification remain release gates.

The candidate is not a published release. Windows clean-install/upgrade, sleep/wake, multi-monitor, accessibility, and performance checks must pass in manual Windows validation before tagging or publishing v0.2.0.

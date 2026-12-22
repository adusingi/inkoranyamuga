# Log

## 2026-12-22

- Ticket 01 resolved: Cargo workspace, `data/dictionary.json` committed, crate `ink-core` with the trigram search of PostgreSQL (603 golden cases with equal ids, order, scores and totals), `translate`, a benchmark and a Rust CI job. CTO review: all checks run again, golden files made again from PostgreSQL without a difference. Rows with an equal headword and score have a fixed order now (entry id); PostgreSQL gives them in no fixed order.
- Bundle created: map and tickets 01 to 08. The owner accepted the plan and the decisions N1 to N8.

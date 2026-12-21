# Project AGENTS.md

This file adds project-specific rules for assistants working in this repository.

## Git Workflow

- Do not work directly from `main`.
- Start from `development` or a dedicated feature/fix branch.
- If a change must land on both `development` and `main`, do the work off `main` first, then fast-forward or cherry-pick into `main`.
- Treat `main` as an integration target, not an active working branch.

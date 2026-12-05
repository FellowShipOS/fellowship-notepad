# Fellowship Notepad roadmap

## Phase 1 — audited foundation and federation

- [x] Verify the RusTXT v0.6.0 tag and inspect core/frontend/storage.
- [x] Inventory reusable behavior, licensing and vendored renderer patches.
- [x] Establish independent identity, configuration and recovery locations.
- [x] Add standalone/Fellowship feature builds using shared theme infrastructure.
- [x] Document the independent repository, release and upstream-sync contracts.

## Phase 2 — programming notepad

- [x] Add data-driven language detection and explicit per-tab language choice.
- [x] Add optional native highlighting for Markdown, SQL, T-SQL, PL/SQL, C,
  C++, Python, Rust, JavaScript, TypeScript, HTML, CSS, JSON, YAML, TOML,
  Bash and PowerShell.
- [x] Add Markdown source, split and preview modes with native Iced rendering.
- [x] Keep status, menus and settings concise; no IDE feature creep.

## Phase 3 — independent distribution

- [x] Add deterministic Desktop PIN/build scripts and signed-feed publisher
  integration (building/publishing are separate operations).
- [x] Add application metadata, icon, documentation and standalone packages.
- [x] Run locked tests, clippy, both feature configurations, package smoke
  tests, and real-window session/recovery/Markdown checks.
- [ ] Tag a release only after its source and package checks pass; publish the
  signed apt feed only as an explicit release operation.

## Later, only when justified

- Regenerate and review Notepad golden screenshots with CI's `update_goldens`
  workflow; stale RusTXT references were removed rather than allowed to fail.
- Additional syntax definitions through the language registry.
- Markdown local-image loading and print-direct rendering after native tests.
- Upstream updates through `UPSTREAM.md`, never a wholesale frontend rewrite.
- Evaluate a maintained date/time crate jointly with fellowship-libs; replacing
  Chrono only in this app would not remove the shared theme dependency.

## Licensing resolution

FellowshipOS assigned MIT licensing to fellowship-libs on 2026-12-05. The root
LICENSE and per-crate metadata were released as `fellowship-libs v0.6.1`
(`a1dfe2f75f94e83e28866f056f731794f7462a38`), and Notepad pins that tag.
No cargo-deny license exception is used.

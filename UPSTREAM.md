# Upstream provenance and synchronization

Fellowship Notepad is an independent, MIT-licensed derivative of
[RusTXT](https://github.com/tsubaie/RusTXT), by Talal A. Alsubaie and its
contributors.

## Verified baseline

- Upstream tag: `v0.6.0`
- Commit: `2b0ec4423934d4f82f7d873bf681e4cd32173b24`
- Verified with: `git rev-parse 'v0.6.0^{}'`
- Upstream remote name in development checkouts: `upstream`

The baseline includes RusTXT's Iced frontend, `rustxt-core`, and its patched
Iced crates. Their copyright notices and MIT licenses are preserved. Vendored
Iced changes are documented in `vendor/README.md`.

## Synchronization strategy

1. Fetch and inspect upstream; never merge directly over local work.

   ```sh
   git fetch --tags upstream
   git log --oneline HEAD..upstream/main
   git diff --stat HEAD...upstream/main
   ```

2. Create a short-lived integration branch. Prefer merging or cherry-picking
   complete upstream fixes over copying isolated function bodies.
3. Keep `rustxt-core`, `document.rs`, `storage.rs`, `files.rs`, and the
   vendored Iced patches as close to upstream as practical. Fellowship
   integration belongs in separate modules or small, marked adaptation points.
4. Re-run the complete core, UI, renderer, recovery, and real-window tests.
   Review upstream `CHANGELOG.md`, migration notes, and vendored crate versions
   before accepting dependency changes.
5. Record the new upstream tag/commit here and user-visible migration effects
   in `CHANGELOG.md`. Never retag a Fellowship Notepad release to move its
   baseline.

The application uses its own configuration and recovery directories. It does
not share a writable session database with RusTXT.

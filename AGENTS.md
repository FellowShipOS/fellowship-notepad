# Repository guidance

Fellowship Notepad is the independent federated text-editor application
(`fellowship-notepad`, app ID `org.fellowship.Notepad`). Read
`../fellowship-libs/ARCHITECTURE.md` when it is available and the live public
copy otherwise. Desktop owns package pins and cross-app tests; this repository
owns the application and its app-specific tests.

- Start from the audited RusTXT baseline in `UPSTREAM.md`; retain its MIT
  attribution and vendored Iced licenses. Use the `upstream` remote for
  synchronization and never move release tags.
- Preserve `rustxt-core`, the document/recovery model, safe-save behavior and
  vendored editor fixes. Do not replace working subsystems with a new stack.
- Standalone is the default build. `--features fellowship` adds shared theme
  and font integration through tag-pinned `fellowship-libs`; both feature
  configurations must pass formatting, clippy and tests.
- Never make build, test or CI steps depend on a Desktop checkout. Desktop's
  package builder may use `FELLOWSHIP_NOTEPAD_SRC` for a local source smoke
  test, but released PINs always name a tag and its exact remote commit.
- Do not change Fellowship's shared theme schema or compositor IPC here.
- Session persistence writes only the private recovery database. It must never
  save over the user's documents; permanent recovery deletion requires the
  existing explicit confirmation.
- `main` is the long-lived branch. One commit, one area, with prefixes such as
  `core:`, `editor:`, `markdown:`, `theme:`, `packaging:`, and `docs:`.

## Releases

Version lives in the workspace `Cargo.toml` and `CHANGELOG.md`, tagged
`vX.Y.Z` on `main`. Commit `Cargo.lock`; use `--locked`. Desktop's
`image/notepad/PIN` records the tag and matching commit. Building a .deb,
tagging source, and publishing the signed apt feed are separate operations.

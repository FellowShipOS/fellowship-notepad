# RusTXT v0.6.0 audit and Fellowship Notepad gaps

Audit date: 2026-12-05. Baseline: RusTXT `v0.6.0`, commit
`2b0ec4423934d4f82f7d873bf681e4cd32173b24`.

## Verified architecture

RusTXT v0.6.0 is a native Rust/Iced application. Despite an outdated search
engine description mentioning Tauri, this tag contains no Tauri, Electron,
Chromium, GTK, or embedded browser editor. Its Linux renderer uses Iced's
CPU-based tiny-skia backend. The only browser use is opening the user's print
page or an explicitly clicked external link.

| Area | Existing implementation | Fellowship Notepad decision |
| --- | --- | --- |
| Editing engine | Iced `text_editor`, Unicode/RTL shaping, bounded compact undo/redo, large-edit fast path | Preserve `document.rs` and vendored Iced fixes; extend rather than replace |
| Document model | `DocumentState` with ID, optional path, title, UTF-8 text, dirty state, cursor, viewport, line ending and disk fingerprint | Preserve; derive language from path/title and keep UI-only mode state outside recovered text |
| Tabs/session | SQLite snapshots, layout order, active tab, closed-tab stack and single-instance file forwarding | Preserve; rename only application identity and private storage paths |
| Unsaved recovery | 250 ms dirty snapshots, corrupt-database preservation, view state, undo history and confirmed permanent discard | Preserve; recovery remains enabled for untitled and saved documents |
| Safe files | Atomic writes, external-change detection, duplicate-open checks, symlink handling, CRLF preservation, size/type limits | Preserve. Session persistence writes only the private recovery DB, never the user's document |
| Search | Find/replace, regex captures, match options and navigation | Preserve |
| Native dialogs | `rfd`/XDG portal file dialogs | Preserve |
| Configuration | Watched TOML file, live appearance reload, zoom, wrap, status bar and font | Extend additively for programming options; use independent Fellowship Notepad paths |
| Themes | System/light/dark/Omarchy/custom palettes and live reload | Retain system/light/dark/custom for standalone use (Omarchy removed after 0.1.0); add optional shared `fellowship-theme` adapter, not another theme format |
| Frontend | Windows-like in-window File/Edit/View/Settings menus and tab strip | Retain and refine, adding language and Markdown controls |
| Testing | Core/unit tests, renderer regressions, real-window recovery/editing tests, CI and packaging | Keep gates and add language, Markdown, theme fallback and package tests |

## Existing Fellowship application contract

Westlight supplies the matching native-Iced application pattern: a standalone
build by default and an optional `fellowship` Cargo feature. That feature uses
`fellowship-libs`'s pinned `fellowship-theme` crate. `choices_changed()` notices
applied theme, mode, font and icon changes; `reload()` refreshes them without
restarting. No compositor IPC or theme-schema change is required.

Desktop owns independent package pins and the signed apt publisher. The new
application repository owns the editor, app-specific tests and release version.
The package must build from a tag whose commit is verified by Desktop's PIN.

## Implementation gaps

1. **Identity and isolation:** RusTXT names, desktop files, data directories,
   environment overrides, package metadata and user documentation still name
   the upstream app.
2. **Shared theme:** no Fellowship palette/font adapter or applied-choice
   polling exists. Standalone light/dark/system themes remain the fallback.
3. **Programming options:** no syntax selection, language detection or
   highlighting toggle exists.
4. **Markdown:** no source/split/preview mode, native parsed-content cache or
   safe link handling exists.
5. **Federation:** no independent Notepad package PIN/build/publisher route,
   cross-app registration, or synchronization guide exists.
6. **Validation:** upstream behavior must be rerun after adaptation; syntax
   coverage must be checked against the actual Iced highlighter's syntax set.

## Explicit non-goals

No IDE project system, debugger, language server, terminal, plugin host,
compositor coupling, webview editor, or replacement recovery/file format.
No Fellowship theme fields or semantics are changed by this project.

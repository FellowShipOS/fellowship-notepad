# Security policy

## Supported versions and reporting

Only the latest Fellowship Notepad release receives fixes. Please do not open a
public issue for a suspected vulnerability; use [GitHub private vulnerability
reporting](https://github.com/slackerchris/fellowship-notepad/security/advisories/new).
Include the app version, operating system and reproduction steps. Reports are
handled by the project maintainers as time permits; there is no fixed response
window.

## Scope

In scope are file loading/saving, the recovery database, configuration/theme
parsing, native Markdown rendering and links, single-instance forwarding,
printing, release packaging and install scripts, and the vendored Iced patches.
Problems requiring an attacker already to control the user's account or home
directory are outside the application's trust boundary. Operating-system,
portal, browser and unrelated third-party package vulnerabilities belong to
those projects.

## Data handling

Notepad is designed for recoverability, not secrecy.

### Recovery database

Every open tab is snapshotted to SQLite about 250 ms after editing. Locations:

| Platform | Location |
|---|---|
| Linux | `$XDG_DATA_HOME/fellowship-notepad/session.db`, by default `~/.local/share/fellowship-notepad/session.db` |
| macOS | `~/.local/share/fellowship-notepad/session.db` |
| Windows | `%LOCALAPPDATA%\fellowship-notepad\session.db` |

`FELLOWSHIP_NOTEPAD_DATA_DIR` moves this directory for an isolated session.
The plaintext database may contain unsaved text, snapshots of open files,
bounded undo/redo edits (including deleted text), file paths, cursor/scroll
positions and window geometry. Recently closed unsaved notes remain until
**Discard changes and close** is confirmed; up to twenty closed saved files are
remembered by path.

The database and its directory are created owner-only (`0600`/`0700` on Unix).
No encryption is provided. Anyone who can read the database can read its text.
Permanent discard deletes the logical snapshot/history, but SQLite free pages
may retain bytes until vacuumed or overwritten.

Recovery persistence never writes the original document. Explicit saves use a
temporary file and atomic rename, preserve permissions, write through symlinks,
and refuse an unchanged-target save after an external change. The temporary
file briefly exists beside the target.

### Configuration and custom themes

`config.toml` and custom standalone themes contain appearance and editor
settings, written through the same atomic file helper. Fellowship shared themes
remain owned by their existing Fellowship locations and are only read here.

### Print view

**File → Print…** writes an escaped HTML copy in the cache directory with a
random per-process filename. The file is created owner-only (`0600` on Unix),
and print files older than one hour are pruned when a later print occurs. The
default browser opens the local file only after the print command; it may keep
its own history or copies. Delete a current print file if its text is sensitive.

### Network and external links

The editor makes no background network requests and does not fetch Markdown
images. The About dialog and Markdown preview open external links only after a
click. Markdown links are restricted to HTTP, HTTPS and mailto; file, script,
relative and application-specific schemes are rejected. The browser's own
network/privacy behavior then applies. The optional `install.sh` downloads a
release only when the user explicitly runs it.

## Release integrity

GitHub releases carry `SHA256SUMS` and workflow build-provenance attestations.
Standalone Windows executables are unsigned; macOS bundles are ad-hoc signed,
not notarized; standalone Linux packages are checksum-verified rather than
individually code-signed.

FellowshipOS Desktop's separately built `fellowship-notepad` .deb is distributed
through the existing signed apt repository. Apt verifies the repository's
signed package index and package hashes. That repository signature is distinct
from per-binary developer signing.

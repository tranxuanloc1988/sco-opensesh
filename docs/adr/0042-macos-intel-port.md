# ADR 0042: The macOS port — Intel, minimum version and toolchain

- **Status:** accepted
- **Date:** 2026-12-28
- **Plan:** docs/plans/macos-intel.md (Intel execution plan), docs/plans/macos-port.md
  (upstream sprints 19–21)

## Context

`macos-port.md` left four decisions open: architectures, the oldest macOS, the Qt
version for macOS, and where development happens. The owner answered on 2026-12-27.

Facts verified on the build Mac (`loctran@192.168.1.174`, an Intel MacBook Pro):

- macOS 14.8.10, Xcode 15.4, `uname -m` = `x86_64`, Rust 1.95 installed, 424 GB free.
- Qt 6.10.3 (`clang_64`) installed with aqtinstall 3.3.0; `qtsvg` and `qttools` are
  no longer separate aqt modules — they ship in the base install, `macdeployqt`
  included.
- The app, the CLI, the RDP helper and its test server all build for
  `x86_64-apple-darwin`; the offscreen smoke test passes (658 steps), and
  `cargo clippy --workspace --all-targets -- -D warnings` is clean.
- Qt 6.10 supports macOS 13 and newer; Qt 6.8 is the last series with macOS 12.
- Apple has said macOS 26 is the last release for Intel Macs.

## Decision

- **Architecture: `x86_64-apple-darwin` only.** No `aarch64-apple-darwin`, no
  universal binary. Qt's macOS binaries are universal, so `lipo` can combine both
  later without reworking the bundle.
- **Minimum macOS: 13 Ventura** (`LSMinimumSystemVersion` = 13.0). macOS 12 would
  pin the port to Qt 6.8 for marginal reach on a dying platform.
- **Qt: 6.10.3** — the same reference version Windows CI uses (ADR 0003). Minimum
  supported stays 6.8.
- **Development host: the owner's Intel Mac over SSH** (it also signs SCO HOS
  releases: Developer ID `SCO VIETNAM COMPANY LIMITED (3XV4RW8S36)`, a notary API
  key, and `sign_notarize.sh` already exist there). CI uses GitHub's `macos-15-intel`
  runner as the independent build check.
- **Signing:** the release workflow builds an unsigned `.app`; the Mac signs and
  notarizes with the existing SCO VIETNAM assets — no GitHub signing secrets, no
  second Developer ID certificate.

## Consequences

- `platform::import_login_shell_env` runs once at startup (single-threaded): a
  Finder/Dock launch gets launchd's minimal `PATH` and no locale, so
  `$SHELL -l -c env` is read with a 2 s cap and `PATH`, missing locale variables and
  `SSH_AUTH_SOCK` are adopted; `/usr/local/bin` and `/opt/homebrew/bin` are appended
  as the Homebrew fallback.
- The user's shell runs as a login shell on macOS (portable-pty's default-program
  convention, argv[0] `-zsh`), like Terminal.app — Linux keeps its non-login shell.
- `windowDecorations: auto` resolves to `native` on macOS (traffic lights) and
  `DesktopInfo` reports `macOS`.
- `resident_memory` reads Mach `task_info` (`mach_task_basic_info.resident_size`);
  `libc` is a macOS-only dependency — it was already in the lockfile transitively.
- The single-instance socket lives in `$TMPDIR` (short, per-user), with a 100-byte
  `sun_path` guard falling back to `/tmp`.
- Tests that assumed Linux (`/proc` process counting in `local_shell.rs`, the
  monitor's `read_once`) are gated or use `pgrep` on macOS.
- Still open for sprints 20/21: the Mac keyboard model, menu bar, native window
  chrome, IME, VoiceOver, `.app` bundle + `macdeployqt`, signing/notarization, and
  the Homebrew cask (out of scope this round).

## Sprint 20 — keyboard model (added during implementation)

- `OsAction` gains `macDefaultShortcut` + `platformDefault`: the Mac default is
  written in portable notation ("Ctrl" is Command on macOS), so Cmd+T/Cmd+W/Cmd+D
  etc. read naturally and user overrides still win via `Keybindings`.
- The Mac defaults put app shortcuts on Command (which the terminal never sees):
  Cmd+T new tab, Cmd+W close, Cmd+D/Cmd+Shift+D splits, Cmd+C/V/F copy/paste/find,
  Cmd+Q quit, Cmd+Ctrl+F fullscreen, Cmd+1-9 tabs, Cmd+Opt+Arrows panes.
- Physical Control stays with the terminal (SIGINT etc.): sequences that need it
  use `Meta` (Meta+Tab next tab, Meta+F6 the ADR 0011 focus escape).
- `takes_terminal_key` swaps Ctrl/Meta roles on macOS — the terminal-stealing
  modifier there is `Meta`, and "Ctrl" (Command) is always app-safe.

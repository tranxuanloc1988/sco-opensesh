# Plan: OpenSesh macOS Intel port

**Status:** approved decisions, ready for Phase 0. Written 2026-12-27.
**Supersedes:** nothing — this is the Intel-specific execution plan for
`docs/plans/macos-port.md` (upstream sprints 19/20/21, which assumed
Apple Silicon first).

## Locked decisions (owner, 2026-12-27)

| Decision | Choice |
|---|---|
| Architecture | `x86_64-apple-darwin` only. No universal binary, no aarch64 this round. |
| Minimum macOS | **13 Ventura** (LSMinimumSystemVersion 13.0). Qt 6.10.3 everywhere. |
| UX scope | **Full upstream Sprint 20** — shortcuts, menu bar, native titlebar, IME, VoiceOver, RDP keycodes. |
| Signing | CI builds unsigned `.app`; **sign on the owner's Mac** via existing `sign_notarize.sh` pipeline. No GitHub signing secrets. |
| Homebrew | **Out of scope** — `.dmg` + `SHA256SUMS.txt` only. |
| Distribution | `OpenSesh-<ver>-macos-intel.dmg`, signed + notarized + stapled. |
| Dev topology | **Build/develop on the real Mac via SSH** (`loctran@192.168.1.174`, Intel, macOS 14.8.10, Xcode 15.4, Qt 6.10.3 at `~/Qt`, repo at `~/opensesh`) — owner redirected from the earlier VM idea. CI `macos-15-intel` as independent build check. |

## Build topology

```
Windows host (code edits)
└── ssh → Mac 192.168.1.174 (~/opensesh)
    ├── Xcode 15.4 + Qt 6.10.3 (~/Qt), rustup x86_64-apple-darwin
    └── Phase 0–3: compile, unit tests, offscreen smoke, GUI checks,
        sign + notarize + staple + dmg

GitHub CI (macos-15-intel)
└── Independent compile/test check per push
```

**What the SSH session cannot prove** — needs a person at the Mac's GUI:
Metal/Retina rendering on screen, IME behavior, Option accents, VoiceOver,
menu-bar feel, Gatekeeper prompts. Offscreen smoke covers the rest.

**No native Windows cross-compile:** `x86_64-apple-darwin` needs Apple SDK +
`ld64`. osxcross works only on Linux (WSL possible but cxx-qt+qmake cross is
fragile — rejected). The VM is the build host; Windows edits code over a
shared folder or by pushing to the fork and pulling in the VM.

## Existing assets to reuse (do not rebuild)

| Asset | Where |
|---|---|
| Signing Mac | `loctran@192.168.1.174`, macOS 14.8.10, Xcode 15.4, Rust 1.95.0, SSH key `~/.ssh/devin-mac` |
| Developer ID cert | `Developer ID Application: SCO VIETNAM COMPANY LIMITED (3XV4RW8S36)`, login.keychain on that Mac, valid to 2028-01-18 |
| Notary API key | `~/scohos/AuthKey_956BW695HX.p8` on Mac; key-id `956BW695HX`, issuer `88e08ee5-ba3e-4e2f-a117-89d7a5d3c801` |
| Sign+notarize script | `~/scohos-sign/sign_notarize.sh <in.zip> <out.zip>` — inside-out sign, hardened runtime, notarytool --wait, staple, rezip |
| Upstream port plan | `docs/plans/macos-port.md` — full scope notes + checklists |

## Already works on macOS (upstream survey, verified)

- PTY (`portable-pty` unix path), file permissions/atomic writes, `SSH_AUTH_SOCK`
  agent, single-instance socket, local SFTP, recordings, remote monitor.
- `Platform::MacOs` paths (`~/Library/Application Support/OpenSesh`).
- FSEvents file watcher (`notify` `macos_fsevent`).
- Keychain: `apple-native-keyring-store` already in `Cargo.lock` via keyring 4.2.0.
- `ShortcutHost.qml` Mac shortcut notation; About page knows platform.

## Phase 0 — Environment in the macOS VM on Windows (P0)

VM requirements: macOS ≥13 Intel guest, ≥4 vCPU, ≥8 GB RAM, ≥80 GB free disk
(Xcode ~40 GB + Qt ~5 GB + target/). Inside the VM:

```bash
uname -m                          # expect x86_64
xcode-select --install            # CLT; Xcode itself already present per owner
rustup-init / rustup toolchain install stable
rustup target add x86_64-apple-darwin
python3 -m pip install --user aqtinstall   # or pipx
aqt install-qt mac desktop 6.10.3 clang_64 \
  --archives qtbase qtdeclarative qtsvg qttools
export QMAKE=~/Qt/6.10.3/macos/bin/qmake   # persist in ~/.zprofile
git clone https://github.com/tranxuanloc1988/opensesh ~/opensesh
cd ~/opensesh && cargo build --release -p opensesh-app
```

Workflow: edit on Windows (shared folder or git push/pull), build in VM.
Slow builds expected — software rendering, no GPU accel; `cargo` parallelism
is fine, QML rendering is the slow part.

**Done when:** `opensesh-app` builds and `--smoke-test` +
`--gallery --smoke-test` pass in the VM. First compile errors become the
real task list.

## Phase 1 — Sprint 19: builds, runs, tested (P0)

Status 2026-12-28 — DONE on the real Mac, pending commit:

- [x] ADR 0042: x86_64-only, min macOS 13, Qt 6.10.3, no universal binary
- [x] GUI-app environment: `platform::import_login_shell_env` reads
      `$SHELL -l -c env` (2 s cap), adopts PATH + missing locale/agent vars,
      Homebrew prefixes fallback — called in `main` while single-threaded
- [x] Local shells: user shell = login shell via portable-pty default-prog
      (`-zsh` argv0), `/etc/shells` discovery already existed, UTF-8 `LANG`
      fallback added, `TERM_PROGRAM=OpenSesh` already existed
- [x] Keychain: `apple-native-keyring-store` already linked via keyring 4.2 —
      locked-keychain/master-password fallback is upstream vault design
- [x] Platform layer: `resident_memory` via Mach `task_info`
      (`mach_task_basic_info`), decorations auto→native on macOS, socket path
      prefers `$TMPDIR` with a 100-byte `sun_path` guard, serial via
      `serialport` crate (`/dev/cu.*` built-in), `open` handled by Qt side
- [x] RDP helper + test server build clean on Intel (`cargo xtask rdp`)
- [x] CI job `macos` on `macos-15-intel` added to ci.yml (clippy -D warnings,
      tests, build, RDP helper, offscreen smoke ×3) — untested until pushed
- [x] Verified: `cargo clippy --locked --workspace --all-targets -- -D warnings`
      clean; `cargo test -p opensesh-core -p opensesh-term` green; offscreen
      smoke PASS incl. stripped-env (`env -i`) launch; gallery smoke PASS
- [ ] Full `cargo test --workspace` on the Mac (running at write time)
- [ ] Keychain + serial + `/dev/cu.*` runtime checks — need real Mac GUI/hardware

## Phase 2 — Sprint 20: full Mac UX (P0 per owner)

- [x] ADR: Mac keyboard — appended to ADR 0042. `OsAction.macDefaultShortcut`
      + `platformDefault` (19 actions + pane dirs + tab.goto 1-9 get Mac
      defaults: Cmd+T/W/D/C/V/F/Q, Cmd+Ctrl+F, Cmd+Opt+Arrows, Meta+Tab/
      Meta+F6 = physical Control); `takes_terminal_key` swaps Ctrl/Meta on
      macOS; TabSwitcher follows physical Ctrl; user overrides still win
- [x] Physical Control → terminal Ctrl: `modifiers_from_qt` swaps the
      Ctrl/Meta bits on macOS (Command→xterm meta bit, never sent for
      unbound keys since Cocoa gives empty text for Cmd+key)
- [x] Menu bar from action registry — `Qt.labs.platform.MenuBar`
      (`MacMenuBar.qml`, Loader-gated to macOS in Main.qml): File/Edit/View/
      Terminal/Window menus cover every shortcut-bearing action;
      Preferences/Quit roles migrate to the app menu; ShortcutHost disabled
      on macOS (native menus own the keys — avoids QShortcutMap ambiguity)
- [x] Native titlebar: `auto`→`native` already gives traffic lights;
      native fullscreen = Cmd+Ctrl+F. Dock: app exits on window close so
      reopen is N/A; Qt has no Dock-menu API (deferred/out of scope)
- [ ] Metal/RHI rendering, Retina glyph atlas, font fallback (emoji/CJK)
      — real-Mac manual check
- [ ] Input methods (ja/zh/ko), dead keys, Option accents, emoji picker
      — real-Mac manual check (IME plumbing already in terminal_item.cpp)
- [x] RDP keyboard: `Platform::MacOs` + `kVK_*`→set-1 table in
      opensesh-rdp-protocol keys.rs; framebuffer_item uses
      `nativeVirtualKey()` on macOS (nativeScanCode is vk+1); VNC keysyms
      verified platform-agnostic (Qt key + text)
- [x] XQuartz `DISPLAY`: parser already accepts launchd socket paths
      (`/private/tmp/launch-*/...:0`); Waypipe row hidden on macOS
      (HostEditorDialog); `UseKeychain` already silently accepted by the
      ssh_config importer (`_ => {}`); `~/.putty/sessions` fallback works
      (xdg dir missing → `~/.putty/sessions`)
- [ ] VoiceOver pass; Increase Contrast / Reduce Motion honored
      — real-Mac manual check
- [ ] **Done when:** real-Mac manual matrix passes — shortcuts, menus,
      window controls, one IME, VoiceOver

## Phase 3 — Sprint 21: `.app` + `.dmg` + sign + release (P0)

New files:

```
packaging/macos/Info.plist          # id cc.caixa.OpenSesh (or owner-chosen),
                                    # LSMinimumSystemVersion=13.0,
                                    # NSHighResolutionCapable=true
packaging/macos/build-app.sh        # .app skeleton + binaries into Contents/MacOS
packaging/macos/README.md
xtask: extend `cargo xtask dist` with `macos` target
```

Steps:

1. `macdeployqt` into bundle + **add offscreen platform plugin back**
   (macdeployqt drops it, same trap as windeployqt Sprint 18).
2. `.icns` via existing `cargo xtask icons` pipeline.
3. RDP helper + CLI inside `Contents/MacOS`; helper lookup path taught.
4. `otool -L` verify: no `@executable_path`-external Qt deps left.
5. Ship unsigned `.app` zip → Mac: `sign_notarize.sh` → stapled `.app`
   → `hdiutil` `.dmg` (app + Applications link) → sha256 into
   `SHA256SUMS.txt`.
6. `release.yml` `macos-intel` job on `macos-15-intel`: build + bundle +
   upload `opensesh-macos-intel-unsigned` artifact. Signing stays manual
   step on the Mac (documented in packaging/macos/README.md).
7. `install-macos` verify job (clean runner or the Mac itself): mount dmg,
   copy to /Applications, `spctl -a -vv` → `Notarized Developer ID`,
   `--version`, CLI, offscreen smoke.
8. README + dev-setup + manual matrix macOS column.

## Phase 4 — E2E matrix on the real Mac (P0)

| Check | Pass |
|---|---|
| Install | dmg mounts, drag to Applications, launches |
| Gatekeeper | `spctl -a -vv` accepted, no warning dialog |
| Arch | `lipo -info` / `file` → x86_64, no Rosetta |
| Finder env | PATH includes Homebrew dirs in spawned shells |
| Terminal | zsh + bash login shells, resize/SIGWINCH, UTF-8, Cmd+C/V |
| SSH | password, private key, agent forwarding |
| SFTP | up/download |
| Tunnels | local/remote/SOCKS |
| Keychain | vault key persist, locked-keychain fallback |
| RDP/VNC | helper connects, keyboard layout correct |
| IME | one input method end-to-end |
| Uninstall | app removal keeps user config |

## Out of scope

- aarch64 / universal binary (revisit if Apple Silicon port ordered)
- Homebrew cask, Sparkle/in-place updater, App Store, iOS
- macOS 12 (requires Qt 6.8 for macOS — rejected 2026-12-27)

//! Small operating-system integrations outside Qt.
//!
//! Release builds on Windows use the GUI subsystem (no console window), so stdout and stderr go
//! nowhere. These helpers keep command-line output and fatal startup errors visible there; on
//! every other build they do nothing.

/// Removes the current directory from the DLL search order (Windows). ConPTY is loaded by bare
/// name (`conpty.dll`): without the copy bundled next to the executable (ADR 0014), a DLL
/// planted in the folder the app was started from would otherwise be loaded.
pub fn harden_dll_search() {
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::LibraryLoader::SetDllDirectoryW;
        let empty = [0_u16];
        // SAFETY: `empty` is a valid NUL-terminated wide string that outlives the call; an
        // empty string only removes the current directory from the search order.
        unsafe {
            SetDllDirectoryW(empty.as_ptr());
        }
    }
}

/// Attaches to the console of the parent process, if there is one, so `--help`, `--version` and
/// early errors are visible when a Windows release build is started from a terminal.
pub fn attach_parent_console() {
    #[cfg(all(windows, not(debug_assertions)))]
    {
        use windows_sys::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole};
        // SAFETY: AttachConsole has no memory-safety preconditions. It fails harmlessly when
        // there is no parent console (e.g. started from Explorer), which is the normal case.
        unsafe {
            AttachConsole(ATTACH_PARENT_PROCESS);
        }
    }
}

/// Shows an error that stops the app. On Windows release builds a message box is the only
/// visible output; elsewhere the error has already been written to stderr.
pub fn show_fatal_error(message: &str) {
    #[cfg(all(windows, not(debug_assertions)))]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};

        let text = wide(&format!("OpenSesh could not start.\n\n{message}"));
        let title = wide(opensesh_core::identity::APP_NAME);
        // SAFETY: both buffers are NUL-terminated UTF-16 strings that outlive the call, and a
        // null owner window is allowed.
        unsafe {
            MessageBoxW(
                std::ptr::null_mut(),
                text.as_ptr(),
                title.as_ptr(),
                MB_OK | MB_ICONERROR,
            );
        }
    }
    #[cfg(not(all(windows, not(debug_assertions))))]
    let _ = message;
}

/// NUL-terminated UTF-16 copy of `text` for Win32 APIs.
#[cfg(all(windows, not(debug_assertions)))]
fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

/// This process's resident memory in bytes: the working set on Windows, `VmRSS` on Linux; `None`
/// elsewhere or when it can't be read (Sprint 17's leak check).
#[must_use]
pub fn resident_memory() -> Option<u64> {
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::ProcessStatus::{
            K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS,
        };
        use windows_sys::Win32::System::Threading::GetCurrentProcess;

        let size = u32::try_from(std::mem::size_of::<PROCESS_MEMORY_COUNTERS>()).ok()?;
        let mut counters = PROCESS_MEMORY_COUNTERS {
            cb: size,
            ..PROCESS_MEMORY_COUNTERS::default()
        };
        // SAFETY: the pseudo-handle of this process, and a counters struct of the size given.
        let ok = unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &raw mut counters, size) };
        (ok != 0).then(|| u64::try_from(counters.WorkingSetSize).unwrap_or(u64::MAX))
    }
    #[cfg(target_os = "linux")]
    {
        let status = std::fs::read_to_string("/proc/self/status").ok()?;
        let kilobytes: u64 = status
            .lines()
            .find_map(|line| line.strip_prefix("VmRSS:"))?
            .trim()
            .trim_end_matches("kB")
            .trim()
            .parse()
            .ok()?;
        Some(kilobytes * 1024)
    }
    #[cfg(target_os = "macos")]
    {
        // SAFETY: an all-zero `mach_task_basic_info` is a valid output buffer for task_info.
        let mut info: libc::mach_task_basic_info = unsafe { std::mem::zeroed() };
        let mut count = libc::MACH_TASK_BASIC_INFO_COUNT;
        // SAFETY: `mach_task_self()` is this process's task port, `info` is a valid
        // `mach_task_basic_info` buffer and `count` names its size in natural_t units.
        let result = unsafe {
            libc::task_info(
                mach_task_self(),
                libc::MACH_TASK_BASIC_INFO,
                (&raw mut info).cast::<libc::integer_t>(),
                &raw mut count,
            )
        };
        (result == libc::KERN_SUCCESS).then_some(info.resident_size)
    }
    #[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
    {
        None
    }
}

/// This process's Mach task port. libc deprecates both `mach_task_self()` and the
/// `mach_task_self_` static in favor of the `mach2` crate, which OpenSesh does not otherwise
/// need — the deprecation is allowed locally.
#[cfg(target_os = "macos")]
#[allow(deprecated)]
fn mach_task_self() -> libc::mach_port_t {
    // SAFETY: reads the task-self port, a per-process static initialized before `main`.
    unsafe { libc::mach_task_self() }
}

/// Adopts the login shell's environment into this process (macOS only; a no-op elsewhere).
///
/// An app started from the Finder or the Dock gets launchd's minimal environment: `PATH` is
/// `/usr/bin:/bin:/usr/sbin:/sbin` and there is no locale. Programs OpenSesh starts — shells,
/// `ssh`, `mosh-client`, `git`, containers, the RDP helper — would then miss everything the
/// user's shell setup provides (Homebrew first of all). The login shell's `env` output is read
/// once, with a timeout, and applied to this process so every child inherits it; the Homebrew
/// prefixes are appended as a fallback. `PATH` always wins; the locale and agent variables only
/// fill in missing ones.
///
/// Call while the process is still single-threaded: this uses `std::env::set_var`.
pub fn import_login_shell_env() {
    #[cfg(target_os = "macos")]
    {
        if let Some(env) = std::env::var_os("SHELL")
            .filter(|shell| !shell.is_empty())
            .and_then(|shell| read_login_env(&shell))
        {
            for (name, value) in env {
                let adopt = match name.as_str() {
                    "PATH" => true,
                    "LANG" | "LC_ALL" | "LC_CTYPE" | "LC_MESSAGES" | "SSH_AUTH_SOCK" => {
                        std::env::var_os(&name).is_none()
                    }
                    _ => false,
                };
                if adopt {
                    // SAFETY: called from main before any thread is spawned.
                    unsafe { std::env::set_var(&name, &value) };
                }
            }
        }
        // Homebrew: /usr/local on Intel, /opt/homebrew on Apple Silicon. Both are appended when
        // present — a wrong prefix that exists is harmless and Intel machines can have neither.
        let current = std::env::var_os("PATH").unwrap_or_default();
        let mut parts: Vec<std::path::PathBuf> = std::env::split_paths(&current).collect();
        for prefix in ["/usr/local/bin", "/opt/homebrew/bin"] {
            let dir = std::path::Path::new(prefix);
            if dir.is_dir() && !parts.iter().any(|part| part == dir) {
                parts.push(dir.to_path_buf());
            }
        }
        if let Ok(merged) = std::env::join_paths(parts) {
            // SAFETY: called from main before any thread is spawned.
            unsafe { std::env::set_var("PATH", merged) };
        }
    }
}

/// `$SHELL -l -c env`, parsed into name/value pairs, with a two-second cap so a slow or noisy
/// profile can't hold startup hostage. `None` on any failure — the fallback paths still apply.
#[cfg(target_os = "macos")]
fn read_login_env(shell: &std::ffi::OsStr) -> Option<Vec<(String, std::ffi::OsString)>> {
    use std::io::Read;
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};

    let mut child = Command::new(shell)
        .args(["-l", "-c", "env"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let deadline = Instant::now() + Duration::from_secs(2);
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(10));
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    };
    if !status.success() {
        return None;
    }
    let mut output = Vec::new();
    child.stdout.take()?.read_to_end(&mut output).ok()?;
    let text = String::from_utf8_lossy(&output);
    Some(
        text.lines()
            .filter_map(|line| line.split_once('='))
            .map(|(name, value)| (name.to_owned(), std::ffi::OsString::from(value)))
            .collect(),
    )
}

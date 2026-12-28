//! Keyboard input for RDP (ADR 0034): Qt key events become PC scancodes (set 1, with the
//! extended flag). The server turns them into characters with its own keyboard layout, as
//! Windows' client does, so a key sends what its position means on the remote side.
//!
//! The native scan code is used where the platform gives one: Windows' is the scancode itself
//! (bit 8 is the extended flag), X11's and Wayland's are XKB keycodes (evdev codes plus 8) and
//! macOS' is the `kVK_*` virtual keycode. Elsewhere, or for a synthesized event, Qt's key is
//! mapped to its position on a US keyboard.

/// Where a key event's native scan code comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    /// Windows: the scancode, with the extended flag in bit 8.
    Windows,
    /// X11 and Wayland: an XKB keycode (an evdev code plus 8).
    Xkb,
    /// macOS: the Carbon-era virtual keycode (`QKeyEvent::nativeVirtualKey`, `kVK_*`).
    MacOs,
    /// No usable native scan code (synthesized events).
    Other,
}

/// A key's scancode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Key {
    /// The set 1 code.
    pub code: u8,
    /// Whether it has the `E0` prefix.
    pub extended: bool,
}

const fn key(code: u8) -> Option<Key> {
    Some(Key {
        code,
        extended: false,
    })
}

const fn extended(code: u8) -> Option<Key> {
    Some(Key {
        code,
        extended: true,
    })
}

/// The scancode of a key event: from its native scan code when the platform has one, else from
/// Qt's key (`Qt::Key`). `None` for keys without one (the event may still carry text, which can
/// go as a Unicode key).
#[must_use]
pub fn scancode(platform: Platform, native: u32, qt_key: i32) -> Option<Key> {
    let native = match platform {
        Platform::Windows => windows(native),
        Platform::Xkb => native.checked_sub(8).and_then(evdev),
        // A zero code is "no native code" (synthesized events), not kVK_ANSI_A.
        Platform::MacOs => if native == 0 { None } else { macos(native) },
        Platform::Other => None,
    };
    native.or_else(|| from_qt_key(qt_key))
}

fn windows(native: u32) -> Option<Key> {
    let code = u8::try_from(native & 0xFF).ok().filter(|code| *code != 0)?;
    Some(Key {
        code,
        extended: native & 0x100 != 0,
    })
}

/// Linux input event codes (`KEY_*`) to set 1 scancodes.
fn evdev(code: u32) -> Option<Key> {
    match code {
        // KEY_ESC (1) to KEY_KPDOT (83) are the set 1 codes themselves.
        1..=83 => u8::try_from(code).ok().and_then(key),
        86 => key(0x56),       // KEY_102ND
        87 => key(0x57),       // KEY_F11
        88 => key(0x58),       // KEY_F12
        89 => key(0x73),       // KEY_RO
        92 => key(0x79),       // KEY_HENKAN
        93 => key(0x70),       // KEY_KATAKANAHIRAGANA
        94 => key(0x7B),       // KEY_MUHENKAN
        96 => extended(0x1C),  // KEY_KPENTER
        97 => extended(0x1D),  // KEY_RIGHTCTRL
        98 => extended(0x35),  // KEY_KPSLASH
        99 => extended(0x37),  // KEY_SYSRQ (Print Screen)
        100 => extended(0x38), // KEY_RIGHTALT (AltGr)
        102 => extended(0x47), // KEY_HOME
        103 => extended(0x48), // KEY_UP
        104 => extended(0x49), // KEY_PAGEUP
        105 => extended(0x4B), // KEY_LEFT
        106 => extended(0x4D), // KEY_RIGHT
        107 => extended(0x4F), // KEY_END
        108 => extended(0x50), // KEY_DOWN
        109 => extended(0x51), // KEY_PAGEDOWN
        110 => extended(0x52), // KEY_INSERT
        111 => extended(0x53), // KEY_DELETE
        113 => extended(0x20), // KEY_MUTE
        114 => extended(0x2E), // KEY_VOLUMEDOWN
        115 => extended(0x30), // KEY_VOLUMEUP
        117 => key(0x59),      // KEY_KPEQUAL
        121 => key(0x7E),      // KEY_KPCOMMA
        124 => key(0x7D),      // KEY_YEN
        125 => extended(0x5B), // KEY_LEFTMETA
        126 => extended(0x5C), // KEY_RIGHTMETA
        127 => extended(0x5D), // KEY_COMPOSE (the menu key)
        _ => None,
    }
}

/// macOS virtual keycodes (`kVK_*`, in `QKeyEvent::nativeVirtualKey`) to set 1 scancodes.
/// Position-based, so the remote Windows layout decides the characters.
fn macos(code: u32) -> Option<Key> {
    match code {
        0x00 => key(0x1E),        // kVK_ANSI_A
        0x01 => key(0x1F),        // S
        0x02 => key(0x20),        // D
        0x03 => key(0x21),        // F
        0x04 => key(0x23),        // H
        0x05 => key(0x22),        // G
        0x06 => key(0x2C),        // Z
        0x07 => key(0x2D),        // X
        0x08 => key(0x2E),        // C
        0x09 => key(0x2F),        // V
        0x0A => key(0x56),        // kVK_ISO_Section (the 102nd key)
        0x0B => key(0x30),        // B
        0x0C => key(0x10),        // Q
        0x0D => key(0x11),        // W
        0x0E => key(0x12),        // E
        0x0F => key(0x13),        // R
        0x10 => key(0x15),        // Y
        0x11 => key(0x14),        // T
        0x12 => key(0x02),        // 1
        0x13 => key(0x03),        // 2
        0x14 => key(0x04),        // 3
        0x15 => key(0x05),        // 4
        0x16 => key(0x07),        // 6
        0x17 => key(0x06),        // 5
        0x18 => key(0x0D),        // =
        0x19 => key(0x0A),        // 9
        0x1A => key(0x08),        // 7
        0x1B => key(0x0C),        // -
        0x1C => key(0x09),        // 8
        0x1D => key(0x0B),        // 0
        0x1E => key(0x1B),        // ]
        0x1F => key(0x18),        // O
        0x20 => key(0x16),        // U
        0x21 => key(0x1A),        // [
        0x22 => key(0x17),        // I
        0x23 => key(0x19),        // P
        0x24 => key(0x1C),        // Return
        0x25 => key(0x26),        // L
        0x26 => key(0x24),        // J
        0x27 => key(0x28),        // '
        0x28 => key(0x25),        // K
        0x29 => key(0x27),        // ;
        0x2A => key(0x2B),        // \
        0x2B => key(0x33),        // ,
        0x2C => key(0x35),        // /
        0x2D => key(0x31),        // N
        0x2E => key(0x32),        // M
        0x2F => key(0x34),        // .
        0x30 => key(0x0F),        // Tab
        0x31 => key(0x39),        // Space
        0x32 => key(0x29),        // ` (also 0x6E on some JIS)
        0x33 => key(0x0E),        // Backspace
        0x35 => key(0x01),        // Escape
        0x36 => extended(0x5C),   // Right Command
        0x37 => extended(0x5B),   // Command
        0x38 => key(0x2A),        // Shift
        0x39 => key(0x3A),        // CapsLock
        0x3A => key(0x38),        // Option
        0x3B => key(0x1D),        // Control
        0x3C => key(0x36),        // Right Shift
        0x3D => extended(0x38),   // Right Option
        0x3E => extended(0x1D),   // Right Control
        0x41 => key(0x53),        // Keypad .
        0x43 => key(0x37),        // Keypad *
        0x45 => key(0x4E),        // Keypad +
        0x47 => key(0x45),        // Keypad Clear (Num Lock)
        0x48 => extended(0x30),   // Volume Up
        0x49 => extended(0x2E),   // Volume Down
        0x4A => extended(0x20),   // Mute
        0x4B => extended(0x35),   // Keypad /
        0x4C => extended(0x1C),   // Keypad Enter
        0x4E => key(0x4A),        // Keypad -
        0x51 => key(0x59),        // Keypad =
        0x52 => key(0x52),        // Keypad 0
        0x53 => key(0x4F),        // Keypad 1
        0x54 => key(0x50),        // Keypad 2
        0x55 => key(0x51),        // Keypad 3
        0x56 => key(0x4B),        // Keypad 4
        0x57 => key(0x4C),        // Keypad 5
        0x58 => key(0x4D),        // Keypad 6
        0x59 => key(0x47),        // Keypad 7
        0x5B => key(0x48),        // Keypad 8
        0x5C => key(0x49),        // Keypad 9
        0x5D => key(0x7D),        // JIS Yen
        0x5E => key(0x73),        // JIS _ (RO)
        0x5F => key(0x7E),        // JIS Keypad ,
        0x60 => key(0x3F),        // F5
        0x61 => key(0x40),        // F6
        0x62 => key(0x41),        // F7
        0x63 => key(0x3D),        // F3
        0x64 => key(0x42),        // F8
        0x65 => key(0x43),        // F9
        0x66 => key(0x7B),        // JIS Eisu
        0x67 => key(0x57),        // F11
        0x68 => key(0x70),        // JIS Kana
        0x6D => key(0x44),        // F10
        0x6F => key(0x58),        // F12
        0x72 => extended(0x52),   // Help/Insert
        0x73 => extended(0x47),   // Home
        0x74 => extended(0x49),   // Page Up
        0x75 => extended(0x53),   // Forward Delete
        0x76 => key(0x3E),        // F4
        0x77 => extended(0x4F),   // End
        0x78 => key(0x3C),        // F2
        0x79 => extended(0x51),   // Page Down
        0x7A => key(0x3B),        // F1
        0x7B => extended(0x4B),   // Left
        0x7C => extended(0x4D),   // Right
        0x7D => extended(0x50),   // Down
        0x7E => extended(0x48),   // Up
        _ => None,
    }
}

/// Qt's key to its position on a US keyboard.
fn from_qt_key(key_value: i32) -> Option<Key> {
    // Printable keys are their (upper case) character.
    if let Ok(byte) = u8::try_from(key_value)
        && byte.is_ascii()
    {
        let row = |keys: &[u8], first: u8, byte: u8| {
            keys.iter()
                .position(|k| *k == byte)
                .and_then(|i| u8::try_from(i).ok())
                .and_then(|i| key(first + i))
        };
        return match byte {
            b'1'..=b'9' => key(0x02 + (byte - b'1')),
            b'0' => key(0x0B),
            b'Q' | b'W' | b'E' | b'R' | b'T' | b'Y' | b'U' | b'I' | b'O' | b'P' => {
                row(b"QWERTYUIOP", 0x10, byte)
            }
            b'A' | b'S' | b'D' | b'F' | b'G' | b'H' | b'J' | b'K' | b'L' => {
                row(b"ASDFGHJKL", 0x1E, byte)
            }
            b'Z' | b'X' | b'C' | b'V' | b'B' | b'N' | b'M' => row(b"ZXCVBNM", 0x2C, byte),
            b' ' => key(0x39),
            b'-' => key(0x0C),
            b'=' => key(0x0D),
            b'[' => key(0x1A),
            b']' => key(0x1B),
            b';' => key(0x27),
            b'\'' => key(0x28),
            b'`' => key(0x29),
            b'\\' => key(0x2B),
            b',' => key(0x33),
            b'.' => key(0x34),
            b'/' => key(0x35),
            _ => None,
        };
    }
    // Qt::Key_* values from 0x01000000.
    match key_value {
        0x0100_0000 => key(0x01),               // Escape
        0x0100_0001 | 0x0100_0002 => key(0x0F), // Tab, Backtab
        0x0100_0003 => key(0x0E),               // Backspace
        0x0100_0004 => key(0x1C),               // Return
        0x0100_0005 => extended(0x1C),          // Enter (keypad)
        0x0100_0006 => extended(0x52),          // Insert
        0x0100_0007 => extended(0x53),          // Delete
        0x0100_0009 => extended(0x37),          // Print
        0x0100_0010 => extended(0x47),          // Home
        0x0100_0011 => extended(0x4F),          // End
        0x0100_0012 => extended(0x4B),          // Left
        0x0100_0013 => extended(0x48),          // Up
        0x0100_0014 => extended(0x4D),          // Right
        0x0100_0015 => extended(0x50),          // Down
        0x0100_0016 => extended(0x49),          // PageUp
        0x0100_0017 => extended(0x51),          // PageDown
        0x0100_0020 => key(0x2A),               // Shift
        0x0100_0021 => key(0x1D),               // Control
        0x0100_0022 => extended(0x5B),          // Meta
        0x0100_0023 => key(0x38),               // Alt
        0x0100_0024 => key(0x3A),               // CapsLock
        0x0100_0025 => key(0x45),               // NumLock
        0x0100_0026 => key(0x46),               // ScrollLock
        0x0100_0030..=0x0100_0039 => {
            // F1 to F10
            u8::try_from(key_value - 0x0100_0030)
                .ok()
                .and_then(|n| key(0x3B + n))
        }
        0x0100_003A => key(0x57),      // F11
        0x0100_003B => key(0x58),      // F12
        0x0100_0055 => extended(0x5D), // Menu
        0x0100_1103 => extended(0x38), // AltGr
        _ => None,
    }
}

/// Left Control, Left Alt and Delete: what "Send Ctrl+Alt+Del" presses, in order.
pub const CTRL_ALT_DEL: [Key; 3] = [
    Key {
        code: 0x1D,
        extended: false,
    },
    Key {
        code: 0x38,
        extended: false,
    },
    Key {
        code: 0x53,
        extended: true,
    },
];

/// The keyboard layout id (a Windows locale id) for a locale name as Qt writes it (`es_ES`,
/// `en-GB`), told to the server at connection time; US English when unknown.
#[must_use]
pub fn layout_id(locale: &str) -> u32 {
    let name = locale.replace('-', "_");
    let (language, territory) = name.split_once('_').unwrap_or((name.as_str(), ""));
    match (language, territory) {
        ("en", "GB") => 0x0809,
        ("en", _) => 0x0409,
        ("es", "MX" | "AR" | "CO" | "CL" | "PE" | "VE") => 0x080A,
        ("es", _) => 0x040A,
        ("ca", _) => 0x0403,
        ("gl", _) => 0x0456,
        ("eu", _) => 0x042D,
        ("pt", "BR") => 0x0416,
        ("pt", _) => 0x0816,
        ("fr", "CA") => 0x0C0C,
        ("fr", "BE") => 0x080C,
        ("fr", "CH") => 0x100C,
        ("fr", _) => 0x040C,
        ("de", "CH") => 0x0807,
        ("de", _) => 0x0407,
        ("it", _) => 0x0410,
        ("nl", "BE") => 0x0813,
        ("nl", _) => 0x0413,
        ("sv", _) => 0x041D,
        ("nb" | "no", _) => 0x0414,
        ("da", _) => 0x0406,
        ("fi", _) => 0x040B,
        ("pl", _) => 0x0415,
        ("cs", _) => 0x0405,
        ("sk", _) => 0x041B,
        ("hu", _) => 0x040E,
        ("ro", _) => 0x0418,
        ("tr", _) => 0x041F,
        ("el", _) => 0x0408,
        ("ru", _) => 0x0419,
        ("uk", _) => 0x0422,
        ("ja", _) => 0x0411,
        ("ko", _) => 0x0412,
        ("zh", "TW" | "HK") => 0x0404,
        ("zh", _) => 0x0804,
        _ => 0x0409,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_scan_codes() {
        // 'A', and Delete with its extended bit.
        assert_eq!(scancode(Platform::Windows, 0x1E, 0x41), key(0x1E));
        assert_eq!(scancode(Platform::Windows, 0x153, 0), extended(0x53));
        // A synthesized event (no scan code) falls back to the key.
        assert_eq!(scancode(Platform::Windows, 0, 0x5A), key(0x2C));
    }

    #[test]
    fn xkb_keycodes() {
        // 'A' is evdev 30, XKB 38; Right Alt (AltGr) is evdev 100; the arrows are extended.
        assert_eq!(scancode(Platform::Xkb, 38, 0), key(0x1E));
        assert_eq!(scancode(Platform::Xkb, 108, 0), extended(0x38));
        assert_eq!(scancode(Platform::Xkb, 111 + 8, 0), extended(0x53));
        assert_eq!(scancode(Platform::Xkb, 9, 0), key(0x01));
        assert_eq!(scancode(Platform::Xkb, 0, 0), None);
    }

    #[test]
    fn macos_virtual_keycodes() {
        // kVK_ANSI_Q, Command (the Windows key), Forward Delete, the left arrow (extended).
        assert_eq!(scancode(Platform::MacOs, 0x0C, 0), key(0x10));
        assert_eq!(scancode(Platform::MacOs, 0x37, 0), extended(0x5B));
        assert_eq!(scancode(Platform::MacOs, 0x75, 0), extended(0x53));
        assert_eq!(scancode(Platform::MacOs, 0x7B, 0), extended(0x4B));
        // A zero code (synthesized events) or an unknown one falls back to the Qt key.
        assert_eq!(scancode(Platform::MacOs, 0, 0x51), key(0x10));
        assert_eq!(scancode(Platform::MacOs, 0x7F, 0x41), key(0x1E));
    }

    #[test]
    fn qt_keys_on_a_us_keyboard() {
        assert_eq!(scancode(Platform::Other, 0, 0x51), key(0x10)); // Q
        assert_eq!(scancode(Platform::Other, 0, 0x4C), key(0x26)); // L
        assert_eq!(scancode(Platform::Other, 0, 0x4D), key(0x32)); // M
        assert_eq!(scancode(Platform::Other, 0, 0x31), key(0x02)); // 1
        assert_eq!(scancode(Platform::Other, 0, 0x30), key(0x0B)); // 0
        assert_eq!(scancode(Platform::Other, 0, 0x0100_0013), extended(0x48)); // Up
        assert_eq!(scancode(Platform::Other, 0, 0x0100_0039), key(0x44)); // F10
        assert_eq!(scancode(Platform::Other, 0, 0x0100_003B), key(0x58)); // F12
        assert_eq!(scancode(Platform::Other, 0, 0xE9), None); // é: sent as Unicode
    }

    #[test]
    fn layouts() {
        assert_eq!(layout_id("es_ES"), 0x040A);
        assert_eq!(layout_id("en-GB"), 0x0809);
        assert_eq!(layout_id("pt_BR"), 0x0416);
        assert_eq!(layout_id("C"), 0x0409);
    }
}

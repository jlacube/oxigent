//! The line editor of the Windows console reader (C001-T-139 step 3, D-052; C001-ADR-010 as
//! amended by Q-adr010-01): builds one line from console key events, in place of the cooked
//! console read, which could miss input that arrived while it was pending.
//!
//! It does what the cooked read did for the CLI's line-based input (C001-IF-004 "Terminal
//! input"): it echoes the typed characters, Backspace removes the last character, Enter ends the
//! line, and Ctrl+Z at the start of a line followed by Enter is the end of input. The cooked
//! editor's extras (arrow-key line editing, F7 history, Insert/overtype) are not offered
//! (`docs/parity-notes.md`). Ctrl+C never reaches it: the console mode keeps processed input, so
//! the console raises CTRL_C_EVENT instead of queuing the key.
//!
//! Platform-neutral, so its tests run on every platform; only the Windows reader uses it.

use std::io::Write;

/// The virtual-key code of Enter.
const VK_RETURN: u16 = 0x0D;
/// The virtual-key code of Backspace.
const VK_BACK: u16 = 0x08;
/// The virtual-key code of Alt.
const VK_MENU: u16 = 0x12;
/// The character Ctrl+Z gives.
const CTRL_Z: u16 = 0x1A;

/// One console key event, as the editor needs it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Key {
    /// A key press (true) or release (false); releases are ignored.
    pub down: bool,
    /// How many times the press repeats.
    pub repeat: u16,
    /// The virtual-key code.
    pub virtual_key: u16,
    /// The UTF-16 code unit the key gives, 0 for none (modifiers, arrows, function keys).
    pub unit: u16,
}

impl Key {
    /// A single press of a key that gives `unit`.
    #[cfg(test)]
    fn press(virtual_key: u16, unit: u16) -> Self {
        Self {
            down: true,
            repeat: 1,
            virtual_key,
            unit,
        }
    }
}

/// What a key event completed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// The line is not complete yet.
    Pending,
    /// A complete line, without its line end.
    Line(String),
    /// The end of input: Ctrl+Z at the start of a line, then Enter.
    End,
}

/// The line being typed.
#[derive(Debug, Default)]
pub struct LineEditor {
    /// The UTF-16 code units typed so far.
    units: Vec<u16>,
    /// A high surrogate waiting for its low half before it is echoed.
    high: Option<u16>,
    /// Ctrl+Z was typed at the start of the line; Enter ends the input.
    end: bool,
}

impl LineEditor {
    /// Applies one key event; the echo goes to `echo`, whose failures are ignored (the console
    /// screen may be gone while the input still works).
    pub fn key(&mut self, key: Key, echo: &mut impl Write) -> Step {
        // Alt+numpad entry: the console delivers the composed character on the release of Alt.
        if !key.down && key.virtual_key == VK_MENU && key.unit != 0 {
            self.unit(key, echo);
            let _ = echo.flush();
            return Step::Pending;
        }
        if !key.down {
            return Step::Pending;
        }
        if key.virtual_key == VK_RETURN || key.unit == u16::from(b'\r') {
            let _ = echo.write_all(b"\r\n");
            let _ = echo.flush();
            let end = std::mem::take(&mut self.end);
            let units = std::mem::take(&mut self.units);
            self.high = None;
            return if end {
                Step::End
            } else {
                Step::Line(String::from_utf16_lossy(&units))
            };
        }
        for _ in 0..key.repeat.max(1) {
            self.unit(key, echo);
        }
        let _ = echo.flush();
        Step::Pending
    }

    /// One repetition of a key press that is not Enter.
    fn unit(&mut self, key: Key, echo: &mut impl Write) {
        if key.virtual_key == VK_BACK || key.unit == 0x08 {
            self.back(echo);
            return;
        }
        if self.end {
            // After Ctrl+Z only Enter or Backspace counts, as the line is the end of input.
            return;
        }
        match key.unit {
            CTRL_Z if self.units.is_empty() => {
                self.end = true;
                let _ = echo.write_all(b"^Z");
            }
            // No character (modifiers, arrows, function keys) or another C0 control character.
            0 => {}
            unit if unit < 0x20 && unit != u16::from(b'\t') => {}
            // DEL and the C1 range: never added or echoed, so no raw C1 control such as U+009B
            // reaches a VT console (C001-IF-004, cnd-0044).
            0x7F..=0x9F => {}
            unit => self.push(unit, echo),
        }
    }

    /// Adds one code unit and echoes it once its character is complete.
    fn push(&mut self, unit: u16, echo: &mut impl Write) {
        if (0xD800..0xDC00).contains(&unit) {
            self.high = Some(unit);
            return;
        }
        let pair = match self.high.take() {
            Some(high) if (0xDC00..0xE000).contains(&unit) => vec![high, unit],
            _ => vec![unit],
        };
        if let Some(Ok(c)) = char::decode_utf16(pair.iter().copied()).next() {
            self.units.extend_from_slice(&pair);
            let mut bytes = [0; 4];
            let _ = echo.write_all(c.encode_utf8(&mut bytes).as_bytes());
        }
    }

    /// Backspace: removes the last character (a surrogate pair as one) and its echo, or the
    /// Ctrl+Z mark.
    fn back(&mut self, echo: &mut impl Write) {
        self.high = None;
        if self.end {
            self.end = false;
            let _ = echo.write_all(b"\x08\x08  \x08\x08");
            return;
        }
        let Some(last) = self.units.pop() else {
            return;
        };
        if (0xDC00..0xE000).contains(&last)
            && self
                .units
                .last()
                .is_some_and(|u| (0xD800..0xDC00).contains(u))
        {
            self.units.pop();
        }
        let _ = echo.write_all(b"\x08 \x08");
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

    use super::*;

    /// Types `text` (each character one press), then returns the last step and the echo.
    fn type_text(editor: &mut LineEditor, text: &str, echo: &mut Vec<u8>) -> Step {
        let mut step = Step::Pending;
        for unit in text.encode_utf16() {
            let virtual_key = match unit {
                0x0D => VK_RETURN,
                0x08 => VK_BACK,
                _ => 0x41,
            };
            step = editor.key(Key::press(virtual_key, unit), echo);
            // The release of each key changes nothing.
            let mut release = Key::press(virtual_key, unit);
            release.down = false;
            assert_eq!(editor.key(release, echo), Step::Pending);
        }
        step
    }

    #[test]
    fn line_editor_enter_completes_the_typed_line_with_its_echo() {
        let mut editor = LineEditor::default();
        let mut echo = Vec::new();
        assert_eq!(type_text(&mut editor, "Hello", &mut echo), Step::Pending);
        assert_eq!(
            type_text(&mut editor, "\r", &mut echo),
            Step::Line("Hello".to_owned())
        );
        assert_eq!(echo, b"Hello\r\n");
        // The next line starts empty.
        assert_eq!(
            type_text(&mut editor, "\r", &mut echo),
            Step::Line(String::new())
        );
    }

    #[test]
    fn line_editor_ctrl_z_then_enter_at_the_start_of_a_line_is_the_end_of_input() {
        let mut editor = LineEditor::default();
        let mut echo = Vec::new();
        assert_eq!(type_text(&mut editor, "\x1a", &mut echo), Step::Pending);
        assert_eq!(type_text(&mut editor, "x\r", &mut echo), Step::End);
        assert_eq!(echo, b"^Z\r\n", "characters after Ctrl+Z are ignored");
    }

    #[test]
    fn line_editor_ctrl_z_inside_a_line_is_ignored() {
        let mut editor = LineEditor::default();
        let mut echo = Vec::new();
        assert_eq!(
            type_text(&mut editor, "ab\x1ac\r", &mut echo),
            Step::Line("abc".to_owned())
        );
    }

    #[test]
    fn line_editor_backspace_removes_the_last_character_and_its_echo() {
        let mut editor = LineEditor::default();
        let mut echo = Vec::new();
        assert_eq!(
            type_text(&mut editor, "Hellp\x08o\r", &mut echo),
            Step::Line("Hello".to_owned())
        );
        assert_eq!(echo, b"Hellp\x08 \x08o\r\n");
        // Backspace on an empty line does nothing; after Ctrl+Z it removes the mark.
        let mut echo = Vec::new();
        assert_eq!(
            type_text(&mut editor, "\x08\x1a\x08ok\r", &mut echo),
            Step::Line("ok".to_owned())
        );
        assert_eq!(echo, b"^Z\x08\x08  \x08\x08ok\r\n");
    }

    #[test]
    fn line_editor_keys_without_a_character_and_control_characters_are_ignored() {
        let mut editor = LineEditor::default();
        let mut echo = Vec::new();
        // Shift (0x10) and the left arrow (0x25) give no character; Ctrl+A gives 0x01.
        editor.key(Key::press(0x10, 0), &mut echo);
        editor.key(Key::press(0x25, 0), &mut echo);
        editor.key(Key::press(0x41, 0x01), &mut echo);
        assert_eq!(
            type_text(&mut editor, "a\tb\r", &mut echo),
            Step::Line("a\tb".to_owned())
        );
    }

    #[test]
    fn line_editor_del_and_c1_controls_add_nothing_and_are_not_echoed() {
        let mut editor = LineEditor::default();
        let mut echo = Vec::new();
        for unit in [0x7F, 0x80, 0x9B, 0x9F] {
            editor.key(Key::press(0x41, unit), &mut echo);
        }
        // U+00A0, right after the C1 range, is a character.
        assert_eq!(
            type_text(&mut editor, "a\u{a0}\r", &mut echo),
            Step::Line("a\u{a0}".to_owned())
        );
        assert_eq!(echo, "a\u{a0}\r\n".as_bytes());
    }

    #[test]
    fn line_editor_alt_numpad_character_arrives_on_the_release_of_alt() {
        let mut editor = LineEditor::default();
        let mut echo = Vec::new();
        // Alt down, numpad 1, 3, 0 (no character), then the release of Alt with "é" (Alt+130).
        editor.key(Key::press(VK_MENU, 0), &mut echo);
        for numpad in [0x61, 0x63, 0x60] {
            editor.key(Key::press(numpad, 0), &mut echo);
        }
        let mut release = Key::press(VK_MENU, u16::from(b'\xe9'));
        release.down = false;
        editor.key(release, &mut echo);
        // Any other key release, even with a character, adds nothing.
        let mut other = Key::press(0x41, u16::from(b'a'));
        other.down = false;
        editor.key(other, &mut echo);
        assert_eq!(
            type_text(&mut editor, "\r", &mut echo),
            Step::Line("é".to_owned())
        );
    }

    #[test]
    fn line_editor_repeat_count_and_non_ascii_characters() {
        let mut editor = LineEditor::default();
        let mut echo = Vec::new();
        let mut key = Key::press(0x41, u16::from(b'z'));
        key.repeat = 3;
        editor.key(key, &mut echo);
        // é (one unit) and 😀 (a surrogate pair, echoed once complete), then one Backspace
        // removes the whole pair.
        assert_eq!(
            type_text(&mut editor, "é😀😀\x08\r", &mut echo),
            Step::Line("zzzé😀".to_owned())
        );
        assert_eq!(echo, "zzzé😀😀\x08 \x08\r\n".as_bytes());
    }
}

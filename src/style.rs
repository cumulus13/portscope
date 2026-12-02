//! Tiny ANSI styling layer.
//!
//! It is intentionally dependency-free: 256-color escape codes work in
//! Windows Terminal, conhost (after VT mode is enabled), macOS Terminal,
//! iTerm2 and every common Linux terminal.

/// A foreground color plus text attributes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Style {
    fg: Option<u8>,
    bold: bool,
    dim: bool,
    underline: bool,
}

impl Style {
    /// Plain text.
    pub const fn new() -> Self {
        Style { fg: None, bold: false, dim: false, underline: false }
    }
    /// Set a 256-color foreground.
    pub const fn fg(mut self, color: u8) -> Self {
        self.fg = Some(color);
        self
    }
    /// Bold.
    pub const fn bold(mut self) -> Self {
        self.bold = true;
        self
    }
    /// Dim / faint.
    pub const fn dim(mut self) -> Self {
        self.dim = true;
        self
    }
    /// Underline.
    pub const fn underline(mut self) -> Self {
        self.underline = true;
        self
    }

    fn codes(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        if self.bold {
            parts.push("1".into());
        }
        if self.dim {
            parts.push("2".into());
        }
        if self.underline {
            parts.push("4".into());
        }
        if let Some(c) = self.fg {
            parts.push(format!("38;5;{c}"));
        }
        parts.join(";")
    }
}

/// The color palette used across the whole program.
pub mod palette {
    use super::Style;

    /// Banner / headings.
    pub const TITLE: Style = Style::new().fg(81).bold();
    /// Labels in the detail cards.
    pub const LABEL: Style = Style::new().fg(245);
    /// Frame lines.
    pub const FRAME: Style = Style::new().fg(240);
    /// TCP protocol tag.
    pub const TCP: Style = Style::new().fg(39).bold();
    /// UDP protocol tag.
    pub const UDP: Style = Style::new().fg(171).bold();
    /// Port numbers.
    pub const PORT: Style = Style::new().fg(220).bold();
    /// IP addresses.
    pub const ADDR: Style = Style::new().fg(255);
    /// Process ids.
    pub const PID: Style = Style::new().fg(213).bold();
    /// Process names.
    pub const PROC: Style = Style::new().fg(120).bold();
    /// File system paths.
    pub const PATH: Style = Style::new().fg(110);
    /// Command lines.
    pub const CMD: Style = Style::new().fg(180);
    /// User names.
    pub const USER: Style = Style::new().fg(147);
    /// Memory figures.
    pub const MEM: Style = Style::new().fg(209);
    /// Time figures.
    pub const TIME: Style = Style::new().fg(79);
    /// Service names.
    pub const SERVICE: Style = Style::new().fg(222);
    /// Good / safe.
    pub const GOOD: Style = Style::new().fg(46);
    /// Caution.
    pub const WARN: Style = Style::new().fg(214).bold();
    /// Danger.
    pub const BAD: Style = Style::new().fg(196).bold();
    /// Informational blue.
    pub const INFO: Style = Style::new().fg(33);
    /// Muted text.
    pub const MUTED: Style = Style::new().fg(244);
    /// Table header cells.
    pub const HEADER: Style = Style::new().fg(255).bold().underline();
}

/// Applies [`Style`]s (or not) and picks emoji or ASCII icons.
#[derive(Debug, Clone, Copy)]
pub struct Painter {
    color: bool,
    emoji: bool,
}

impl Painter {
    /// Create a painter.
    pub fn new(color: bool, emoji: bool) -> Self {
        Painter { color, emoji }
    }

    /// Whether ANSI colors are emitted.
    pub fn color_enabled(&self) -> bool {
        self.color
    }

    /// Wrap `text` in the escape sequences for `style`.
    pub fn paint(&self, text: &str, style: Style) -> String {
        if !self.color || style == Style::new() {
            return text.to_string();
        }
        format!("\x1b[{}m{}\x1b[0m", style.codes(), text)
    }

    /// Emoji when enabled, ASCII fallback otherwise.
    pub fn icon(&self, emoji: &'static str, ascii: &'static str) -> &'static str {
        if self.emoji {
            emoji
        } else {
            ascii
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_when_disabled() {
        let p = Painter::new(false, true);
        assert_eq!(p.paint("x", palette::PORT), "x");
    }

    #[test]
    fn escapes_when_enabled() {
        let p = Painter::new(true, true);
        assert_eq!(p.paint("x", Style::new().fg(46)), "\x1b[38;5;46mx\x1b[0m");
        assert_eq!(p.paint("x", Style::new().bold().fg(1)), "\x1b[1;38;5;1mx\x1b[0m");
        assert_eq!(p.paint("x", Style::new()), "x");
    }

    #[test]
    fn icon_fallback() {
        assert_eq!(Painter::new(false, true).icon("🔌", "*"), "🔌");
        assert_eq!(Painter::new(false, false).icon("🔌", "*"), "*");
    }
}

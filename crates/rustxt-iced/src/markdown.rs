//! Native Markdown modes and safe external-link handling.

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Source,
    Split,
    Preview,
}

impl Mode {
    pub const ALL: [Mode; 3] = [Mode::Source, Mode::Split, Mode::Preview];

    pub fn name(self) -> &'static str {
        match self {
            Self::Source => "Source",
            Self::Split => "Split",
            Self::Preview => "Preview",
        }
    }

    /// Stable identifier for the recovery database.
    pub fn id(self) -> &'static str {
        match self {
            Self::Source => "source",
            Self::Split => "split",
            Self::Preview => "preview",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|mode| mode.id() == id)
    }

    pub fn next(self) -> Self {
        match self {
            Self::Source => Self::Split,
            Self::Split => Self::Preview,
            Self::Preview => Self::Source,
        }
    }

    pub fn shows_source(self) -> bool {
        self != Self::Preview
    }
}

/// Open only conventional external links. Preview never passes local files,
/// script schemes, or application-specific URLs to a desktop opener.
pub fn open_link(url: &str) -> Result<(), String> {
    if ["https://", "http://", "mailto:"]
        .iter()
        .any(|scheme| url.starts_with(scheme))
    {
        webbrowser::open(url).map_err(|e| e.to_string())
    } else {
        Err("This Markdown link is not an HTTP, HTTPS, or mailto link.".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mode_cycles_source_split_preview() {
        assert_eq!(Mode::Source.next(), Mode::Split);
        assert_eq!(Mode::Split.next(), Mode::Preview);
        assert_eq!(Mode::Preview.next(), Mode::Source);
        assert!(Mode::Split.shows_source());
        for mode in Mode::ALL {
            assert_eq!(Mode::from_id(mode.id()), Some(mode));
        }
        assert_eq!(Mode::from_id("bogus"), None);
    }

    #[test]
    fn native_parser_handles_common_markdown() {
        let items: Vec<_> = iced::widget::markdown::parse(
            "# Notes\n\n**bold** and [a link](https://example.com)\n\n```rust\nfn main() {}\n```",
        )
        .collect();
        assert!(items.len() >= 3);
        assert!(matches!(
            items[0],
            iced::widget::markdown::Item::Heading(..)
        ));
        assert!(items
            .iter()
            .any(|item| matches!(item, iced::widget::markdown::Item::CodeBlock { .. })));
    }

    #[test]
    fn rejects_non_web_markdown_links() {
        for url in ["file:///etc/passwd", "javascript:alert(1)", "../secret", ""] {
            assert!(open_link(url).is_err());
        }
    }
}

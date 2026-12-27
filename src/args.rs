//! The Windows screen saver control panel uses both /p HWND and /c:HWND.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Gallery(Option<usize>),
    Saver,
    Preview(usize),
}

impl Mode {
    pub fn parse(args: &[String]) -> Option<Self> {
        let Some(first) = args.first() else {
            return Some(Self::Gallery(None));
        };
        let first = first.to_ascii_lowercase();
        let (flag, inline) = first.split_once(':').unwrap_or((&first, ""));
        let value = if inline.is_empty() {
            args.get(1).map(String::as_str).unwrap_or("")
        } else {
            inline
        };
        let handle = value
            .strip_prefix("0x")
            .or_else(|| value.strip_prefix("0X"))
            .map_or_else(
                || value.parse().ok(),
                |hex| usize::from_str_radix(hex, 16).ok(),
            )
            .filter(|id| *id != 0);
        match flag {
            "/c" | "-c" | "--gallery" => Some(Self::Gallery(handle)),
            "/s" | "-s" | "--fullscreen" => Some(Self::Saver),
            "/p" | "-p" => handle.map(Self::Preview),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(text: &str) -> Option<Mode> {
        Mode::parse(
            &text
                .split_whitespace()
                .map(str::to_owned)
                .collect::<Vec<_>>(),
        )
    }

    #[test]
    fn screensaver_protocol() {
        assert_eq!(parse(""), Some(Mode::Gallery(None)));
        assert_eq!(parse("/C:345"), Some(Mode::Gallery(Some(345))));
        assert_eq!(parse("/c"), Some(Mode::Gallery(None)));
        assert_eq!(parse("/s"), Some(Mode::Saver));
        assert_eq!(parse("-S"), Some(Mode::Saver));
        assert_eq!(parse("/P 123"), Some(Mode::Preview(123)));
        assert_eq!(parse("/p:0x1ff"), Some(Mode::Preview(511)));
        assert_eq!(parse("/p"), None);
        assert_eq!(parse("/p:0"), None);
        assert_eq!(parse("/p nope"), None);
        assert_eq!(parse("/a"), None);
    }
}

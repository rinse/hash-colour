use regex::Regex;
use crate::colour;

pub fn colourize(text: &str) -> String {
    let regex = colourlike_regex();
    let mut result = String::new();
    let mut index = 0;
    // 色を付けられるところ全部につける
    for hash_match in regex.find_iter(text) {
        // 色をつけない部分
        result.push_str(&text[index..hash_match.start()]);
        let hash = hash_match.as_str();
        let hex6 = &hash[0..6];
        if let Some((r, g, b)) = colour::rgb::parse_rgb_from_hex6(hex6) {
            // 24bit色でハッシュを色付け
            result.push_str(&format!("\x1b[38;2;{};{};{}m{}\x1b[39m", r, g, b, hash));
        } else {
            result.push_str(hash);
        }
        index = hash_match.end();
    }
    // 残りの部分を追加
    result.push_str(&text[index..]);
    result
}

fn colourlike_regex() -> Regex {
    Regex::new(r"\b[0-9a-fA-f]{6,}\b").unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_colourlike_regex() {
        let _: Regex = colourlike_regex();
        assert!(true, "Instantiating colourlike regex throws error.");
    }

    #[test]
    fn colourlize_single() {
        let actual = colourize("FFFFFF");
        assert_eq!("\u{1b}[38;2;255;255;255mFFFFFF\u{1b}[39m", actual);
    }

    #[test]
    fn colourlize_single_leading() {
        let actual = colourize("Hello, FFFFFF");
        assert_eq!("Hello, \u{1b}[38;2;255;255;255mFFFFFF\u{1b}[39m", actual);
    }

    #[test]
    fn colourlize_single_trailing() {
        let actual = colourize("FFFFFF, World");
        assert_eq!("\u{1b}[38;2;255;255;255mFFFFFF\u{1b}[39m, World", actual);
    }

    #[test]
    fn colourlize_multiple() {
        let actual = colourize("FFFFFF 000000");
        assert_eq!("\u{1b}[38;2;255;255;255mFFFFFF\u{1b}[39m \u{1b}[38;2;0;0;0m000000\u{1b}[39m", actual);
    }

    #[test]
    fn colourlize_multiple_surrounding() {
        let actual = colourize("Hello, FFFFFF 000000 World");
        assert_eq!("Hello, \u{1b}[38;2;255;255;255mFFFFFF\u{1b}[39m \u{1b}[38;2;0;0;0m000000\u{1b}[39m World", actual);
    }
}

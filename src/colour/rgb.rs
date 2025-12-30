
pub fn parse_rgb_from_hex6(hex6: &str) -> Option<(u8, u8, u8)> {
    if hex6.len() != 6 || !hex6.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let r = u8::from_str_radix(&hex6[0..2], 16).ok()?;
    let g = u8::from_str_radix(&hex6[2..4], 16).ok()?;
    let b = u8::from_str_radix(&hex6[4..6], 16).ok()?;
    Some((r, g, b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_rgb_from_hex6_valid_colors() {
        assert_eq!(parse_rgb_from_hex6("ff0000"), Some((255, 0, 0)));
        assert_eq!(parse_rgb_from_hex6("00ff00"), Some((0, 255, 0)));
        assert_eq!(parse_rgb_from_hex6("0000ff"), Some((0, 0, 255)));
        assert_eq!(parse_rgb_from_hex6("ffffff"), Some((255, 255, 255)));
        assert_eq!(parse_rgb_from_hex6("000000"), Some((0, 0, 0)));
        assert_eq!(parse_rgb_from_hex6("123abc"), Some((18, 58, 188)));
        assert_eq!(parse_rgb_from_hex6("FF0000"), Some((255, 0, 0))); // 大文字も有効
        assert_eq!(parse_rgb_from_hex6("AbCdEf"), Some((171, 205, 239)));
    }

    #[test]
    fn test_parse_rgb_from_hex6_invalid_input() {
        assert_eq!(parse_rgb_from_hex6(""), None);
        assert_eq!(parse_rgb_from_hex6("ff00"), None);
        assert_eq!(parse_rgb_from_hex6("ff0000ff"), None);
        assert_eq!(parse_rgb_from_hex6("gggggg"), None);
        assert_eq!(parse_rgb_from_hex6("ff00g0"), None);
    }
}

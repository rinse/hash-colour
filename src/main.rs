use regex::Regex;
use std::io::{self, BufRead, Write};

fn parse_rgb_from_hex6(hex6: &str) -> Option<(u8, u8, u8)> {
    if hex6.len() != 6 || !hex6.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let r = u8::from_str_radix(&hex6[0..2], 16).ok()?;
    let g = u8::from_str_radix(&hex6[2..4], 16).ok()?;
    let b = u8::from_str_radix(&hex6[4..6], 16).ok()?;
    Some((r, g, b))
}

fn process_line_with_color(line: &str, last_sgr: &mut String) -> String {
    let sgr_re = Regex::new(r"\x1b\[[0-9;]*m").unwrap();
    
    let mut out = String::with_capacity(line.len() + 64);
    
    // まず、SGRシーケンスを保持しながらハッシュを色付け
    let mut current_pos = 0;
    
    // SGRシーケンスを追跡
    for sgr_match in sgr_re.find_iter(line) {
        // SGRの前の部分を処理
        let before_sgr = &line[current_pos..sgr_match.start()];
        out.push_str(&colorize_hashes(before_sgr));
        
        // SGRシーケンスを追加し、last_sgrを更新
        let sgr = sgr_match.as_str();
        out.push_str(sgr);
        *last_sgr = sgr.to_string();
        
        current_pos = sgr_match.end();
    }
    
    // 残りの部分を処理
    let remaining = &line[current_pos..];
    out.push_str(&colorize_hashes(remaining));
    
    out
}

fn colorize_hashes(text: &str) -> String {
    let hash_re = Regex::new(r"\b[0-9a-f]{6,40}\b").unwrap();
    let mut result = String::new();
    let mut last_end = 0;
    
    for hash_match in hash_re.find_iter(text) {
        // ハッシュの前の部分を追加
        result.push_str(&text[last_end..hash_match.start()]);
        
        let hash = hash_match.as_str();
        let hex6 = &hash[0..6];
        if let Some((r, g, b)) = parse_rgb_from_hex6(hex6) {
            // 24bit色でハッシュを色付け
            result.push_str(&format!("\x1b[38;2;{};{};{}m{}\x1b[39m", r, g, b, hash));
        } else {
            result.push_str(hash);
        }
        
        last_end = hash_match.end();
    }
    
    // 残りの部分を追加
    result.push_str(&text[last_end..]);
    result
}

fn main() -> io::Result<()> {
    let stdin = io::stdin();
    let mut stdout = io::BufWriter::new(io::stdout());
    let mut last_sgr = String::new();

    for line in stdin.lock().lines() {
        let line = line?;
        let processed_line = process_line_with_color(&line, &mut last_sgr);
        
        stdout.write_all(processed_line.as_bytes())?;
        stdout.write_all(b"\n")?;
        stdout.flush()?;
    }

    Ok(())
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

    #[test]
    fn test_process_line_with_color_simple_hash() {
        let mut last_sgr = String::new();
        let result = process_line_with_color("commit ff0000", &mut last_sgr);
        assert!(result.contains("\x1b[38;2;255;0;0m"));
        assert!(result.contains("ff0000"));
    }

    #[test]
    fn test_process_line_with_color_multiple_hashes() {
        let mut last_sgr = String::new();
        let result = process_line_with_color("ff0000 and 00ff00", &mut last_sgr);
        assert!(result.contains("\x1b[38;2;255;0;0m"));
        assert!(result.contains("\x1b[38;2;0;255;0m"));
    }

    #[test]
    fn test_process_line_with_color_long_hash() {
        let mut last_sgr = String::new();
        let result = process_line_with_color("commit ff0000abcdef1234567890", &mut last_sgr);
        assert!(result.contains("\x1b[38;2;255;0;0m"));
        assert!(result.contains("ff0000abcdef1234567890"));
    }

    #[test]
    fn test_process_line_with_color_no_hash() {
        let mut last_sgr = String::new();
        let input = "no hash here";
        let result = process_line_with_color(input, &mut last_sgr);
        assert_eq!(result, input);
    }

    #[test]
    fn test_process_line_with_color_invalid_hash() {
        let mut last_sgr = String::new();
        let input = "invalid gggggg hash";
        let result = process_line_with_color(input, &mut last_sgr);
        assert_eq!(result, input);
        assert!(!result.contains("\x1b["));
    }

    #[test]
    fn test_process_line_with_color_with_existing_sgr() {
        let mut last_sgr = String::new();
        let result = process_line_with_color("\x1b[33mff0000\x1b[m", &mut last_sgr);
        assert!(result.contains("\x1b[33m")); // 元のSGR
        assert!(result.contains("\x1b[38;2;255;0;0m")); // 色付け
        assert!(result.contains("ff0000"));
        assert!(result.contains("\x1b[m")); // リセット
        assert_eq!(last_sgr, "\x1b[m");
    }

    #[test]
    fn test_process_line_with_color_sgr_update() {
        let mut last_sgr = String::new();
        let result = process_line_with_color("\x1b[1mbold text with ff0000", &mut last_sgr);
        assert_eq!(last_sgr, "\x1b[1m");
        assert!(result.contains("\x1b[1m"));
        assert!(result.contains("\x1b[38;2;255;0;0m"));
    }

    #[test]
    fn test_process_line_with_color_boundary_cases() {
        let mut last_sgr = String::new();
        
        // 行の開始にハッシュ
        let result = process_line_with_color("ff0000 at start", &mut last_sgr);
        assert!(result.contains("\x1b[38;2;255;0;0m"));
        
        // 行の終端にハッシュ
        let result = process_line_with_color("hash at end ff0000", &mut last_sgr);
        assert!(result.contains("\x1b[38;2;255;0;0m"));
    }
}

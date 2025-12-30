use std::io::{self, BufRead, Write};
use regex::Regex;

mod colour;

fn main() -> std::result::Result<(), std::io::Error> {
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

fn process_line_with_color(line: &str, last_sgr: &mut String) -> String {
    let sgr_re = Regex::new(r"\x1b\[[0-9;]*m").unwrap();
    let mut out = String::with_capacity(line.len() + 64);
    let mut index = 0;
    
    // SGRシーケンスを追跡
    for sgr_match in sgr_re.find_iter(line) {
        // SGRの前の部分を処理
        let before_sgr = &line[index..sgr_match.start()];
        out.push_str(&colour::colourize(before_sgr));
        
        // SGRシーケンスを追加し、last_sgrを更新
        let sgr = sgr_match.as_str();
        out.push_str(sgr);
        *last_sgr = sgr.to_string();
        index = sgr_match.end();
    }
    
    // 残りの部分を処理
    let remaining = &line[index..];
    out.push_str(&colour::colourize(remaining));
    out
}


#[cfg(test)]
mod tests {
    use super::*;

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

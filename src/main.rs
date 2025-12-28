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

/// 行内を左から走査し、「直近の SGR（ESC[ ... m）列」を覚えます。
/// ここでは最小実装として「最後に出現した SGR 全体」をそのまま保持します。
fn update_last_sgr(line: &str, last_sgr: &mut String, sgr_re: &Regex) {
    for m in sgr_re.find_iter(line) {
        // 例: "\x1b[31m" や "\x1b[38;2;1;2;3m" 等を丸ごと保存
        *last_sgr = m.as_str().to_string();
    }
}

fn main() -> io::Result<()> {
    // 色として解釈できるハッシュ候補（6〜40桁）
    let hash_re = Regex::new(r"\b[0-9a-f]{6,40}\b").unwrap();
    // SGR（Select Graphic Rendition）: ESC [ ... m
    let sgr_re = Regex::new(r"\x1b\[[0-9;]*m").unwrap();

    let stdin = io::stdin();
    let mut stdout = io::BufWriter::new(io::stdout());

    // 「現在の SGR」を保持（行をまたいで継承されるケースがあるため）
    let mut last_sgr = String::new();

    for line in stdin.lock().lines() {
        let mut line = line?;

        // まず行内の SGR を走査し、末尾時点の SGR を更新しておく
        // （置換後の復元用に使うのは「置換開始位置時点の SGR」なので、
        //  ここでは後段の走査で都度更新しますが、先に全体更新しても害は少ない）
        // ※ ただし厳密さを上げるなら、下のスキャンで位置に応じて更新します。
        //update_last_sgr(&line, &mut last_sgr, &sgr_re);

        let mut out = String::with_capacity(line.len() + 64);

        // 置換対象と SGR を同時に正しく扱うため、行を左からスキャンします
        let bytes = line.as_bytes();
        let mut i = 0;

        while i < bytes.len() {
            // 1) ここから SGR が始まるなら、それをコピーして last_sgr 更新
            if let Some(m) = sgr_re.find_at(&line, i) {
                if m.start() == i {
                    let sgr = m.as_str();
                    out.push_str(sgr);
                    last_sgr = sgr.to_string();
                    i = m.end();
                    continue;
                }
            }

            // 2) ここからハッシュが始まるなら、色付けして last_sgr を復元
            if let Some(m) = hash_re.find_at(&line, i) {
                if m.start() == i {
                    let hash = m.as_str();
                    let hex6 = &hash[0..6];
                    if let Some((r, g, b)) = parse_rgb_from_hex6(hex6) {
                        // 前景色を 24bit で指定
                        out.push_str(&format!("\x1b[38;2;{};{};{}m", r, g, b));
                        out.push_str(hash);
                        // 直前の SGR に戻す（なければ何もしない）
                        if !last_sgr.is_empty() {
                            out.push_str(&last_sgr);
                        } else {
                            // last_sgr が空でも、色リークを防ぐならここで明示 reset したいが、
                            // 上流の色を壊すので「何もしない」を選択。
                            // 必要なら `\x1b[39m`（前景色だけデフォルト）等に変更可能。
                        }
                    } else {
                        out.push_str(hash);
                    }
                    i = m.end();
                    continue;
                }
            }

            // 3) どちらでもないなら 1 文字コピー
            // UTF-8 を考えると bytes 単位で進めるのは危険なので、
            // 実運用では char_indices が無難ですが、ここでは簡潔さ優先で
            // 「ASCII中心の git log」を想定しています。
            out.push(bytes[i] as char);
            i += 1;
        }

        out.push('\n');
        stdout.write_all(out.as_bytes())?;
        stdout.flush()?;
    }

    Ok(())
}

//! Tích hợp terminal: chuỗi OSC (thư mục hiện tại, đánh dấu prompt / output,
//! tiêu đề tab), prompt bên phải và prompt thu gọn.
//!
//!   - OSC 7   `file://host/cwd`  → tab / split mới mở đúng thư mục.
//!   - OSC 133 `A` (đầu prompt) · `B` (hết prompt) · `C` (bắt đầu output) ·
//!     `D;code` (lệnh xong) → VSCode / iTerm2 / kitty / WezTerm / Ghostty hiện
//!     ✓/✗ từng lệnh và nhảy giữa các lệnh.
//!   - OSC 0   tiêu đề tab: thư mục ở prompt, tên lệnh khi đang chạy.
//!
//! Mọi chuỗi chỉ được in khi stdout là terminal thật (không phải `dumb`).

use std::borrow::Cow;
use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering};
use unicode_width::UnicodeWidthChar;

use crate::shell::Shell;

// ───────────────────────────────── màu ─────────────────────────────────

static COLOR: AtomicBool = AtomicBool::new(true);

/// Tính lại việc có tô màu hay không: `[theme] use_color = false`, biến
/// `NO_COLOR` khác rỗng (no-color.org) hoặc `TERM=dumb` đều tắt màu. Gọi sau khi
/// nạp cấu hình, đổi theme và trước mỗi prompt (bắt được `export NO_COLOR=1`).
pub fn refresh_color(shell: &Shell) {
    let no_color = shell.get_var("NO_COLOR").is_some_and(|v| !v.is_empty());
    let dumb = shell.get_var("TERM").is_some_and(|t| t == "dumb");
    COLOR.store(shell.theme.use_color && !no_color && !dumb, Ordering::Relaxed);
}

/// Màu đang bật (theo cấu hình + môi trường, chưa xét fd có phải terminal).
pub fn color_on() -> bool {
    COLOR.load(Ordering::Relaxed)
}

/// `code` khi màu bật, rỗng khi tắt — cho chỗ tự ghép chuỗi màu.
pub fn sgr(code: &'static str) -> &'static str {
    if color_on() { code } else { "" }
}

/// Bỏ chuỗi màu SGR (`ESC [ … m`); `all_csi` bỏ luôn mọi chuỗi CSI khác (xoá
/// dòng, dời con trỏ) — dùng khi output không phải terminal.
pub fn strip_ansi(s: &str, all_csi: bool) -> Cow<'_, str> {
    if !s.contains('\x1b') {
        return Cow::Borrowed(s);
    }
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('\x1b') {
        out.push_str(&rest[..i]);
        let after = &rest[i + 1..];
        if let Some(body) = after.strip_prefix('[') {
            // Tham số CSI: 0x30–0x3F, trung gian 0x20–0x2F, kết thúc 0x40–0x7E.
            let end = body.find(|c: char| ('\x40'..='\x7e').contains(&c));
            if let Some(end) = end {
                let fin = body.as_bytes()[end];
                let params_ok = body[..end].chars().all(|c| ('\x20'..='\x3f').contains(&c));
                if params_ok && (fin == b'm' || all_csi) {
                    rest = &body[end + 1..];
                    continue;
                }
            }
        }
        out.push('\x1b');
        rest = after;
    }
    out.push_str(rest);
    Cow::Owned(out)
}

fn paint_fd(fd: i32, s: &str) -> Cow<'_, str> {
    let tty = unsafe { libc::isatty(fd) } == 1;
    if tty && color_on() {
        Cow::Borrowed(s)
    } else {
        strip_ansi(s, !tty)
    }
}

/// Chuỗi giao diện sắp in ra stdout: bỏ màu khi màu tắt hoặc stdout không phải
/// terminal (pipe, file). Dùng qua macro `cprintln!` / `cprint!`.
pub fn paint_out(s: &str) -> Cow<'_, str> {
    paint_fd(libc::STDOUT_FILENO, s)
}

/// Như [`paint_out`] cho stderr (`ceprintln!` / `ceprint!`).
pub fn paint_err(s: &str) -> Cow<'_, str> {
    paint_fd(libc::STDERR_FILENO, s)
}

/// Chuỗi vẽ trong lúc gõ (gợi ý, danh sách Tab): chỉ bỏ màu khi màu tắt.
pub fn paint_live(s: &str) -> Cow<'_, str> {
    if color_on() { Cow::Borrowed(s) } else { strip_ansi(s, false) }
}

fn enabled(shell: &Shell) -> bool {
    shell.ui.terminal_integration && is_capable()
}

/// stdout là terminal hiểu được chuỗi escape.
pub fn is_capable() -> bool {
    (unsafe { libc::isatty(libc::STDOUT_FILENO) } == 1) && std::env::var("TERM").map_or(true, |t| t != "dumb" && t != "linux")
}

fn emit(seq: &str) {
    let mut out = std::io::stdout();
    let _ = out.write_all(seq.as_bytes());
    let _ = out.flush();
}

/// Mã hoá đường dẫn cho URL `file://` (giữ `/`, chữ, số, `-._~`).
fn percent_encode(path: &str) -> String {
    let mut out = String::with_capacity(path.len());
    for b in path.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'/' | b'-' | b'.' | b'_' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}

/// Chuỗi OSC 7 cho thư mục `cwd`.
pub fn osc7(host: &str, cwd: &str) -> String {
    format!("\x1b]7;file://{}{}\x1b\\", host, percent_encode(cwd))
}

/// Bỏ ký tự điều khiển khỏi tiêu đề (không cho lệnh chèn chuỗi escape).
fn clean_title(s: &str) -> String {
    s.chars().filter(|c| !c.is_control()).take(80).collect()
}

fn title_seq(text: &str) -> String {
    format!("\x1b]0;{}\x07", clean_title(text))
}

/// Ngay trước khi vẽ prompt: kết quả lệnh trước, thư mục, tiêu đề, đầu prompt.
pub fn before_prompt(shell: &Shell) {
    let mut seq = String::new();
    if enabled(shell) {
        let host = shell.get_var("HOSTNAME").unwrap_or_default();
        seq.push_str(&osc7(&host, &shell.cwd.display().to_string()));
        seq.push_str("\x1b]133;A\x07");
    }
    if shell.ui.title && is_capable() {
        seq.push_str(&title_seq(&crate::prompt::shorten_cwd(&shell.cwd.display().to_string())));
    }
    if !seq.is_empty() {
        emit(&seq);
    }
}

/// Đánh dấu hết prompt — chèn vào cuối prompt khi vẽ (không tính vào độ rộng).
pub fn prompt_end(shell: &Shell) -> &'static str {
    if enabled(shell) {
        "\x1b]133;B\x07"
    } else {
        ""
    }
}

/// Ngay trước khi chạy lệnh: bắt đầu output + tiêu đề = lệnh.
pub fn before_exec(shell: &Shell, line: &str) {
    let mut seq = String::new();
    if enabled(shell) {
        seq.push_str("\x1b]133;C\x07");
    }
    if shell.ui.title && is_capable() {
        seq.push_str(&title_seq(line.lines().next().unwrap_or("")));
    }
    if !seq.is_empty() {
        emit(&seq);
    }
}

/// Ngay sau khi lệnh chạy xong: kết thúc output + exit code.
pub fn after_exec(shell: &Shell, code: i32) {
    if enabled(shell) {
        emit(&format!("\x1b]133;D;{}\x07", code));
    }
}

/// Độ rộng hiển thị của chuỗi có thể chứa chuỗi escape ANSI (CSI / OSC).
pub fn visible_width(s: &str) -> usize {
    let mut width = 0;
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            match chars.next() {
                // CSI: tới byte kết thúc 0x40–0x7E.
                Some('[') => {
                    for d in chars.by_ref() {
                        if ('\x40'..='\x7e').contains(&d) {
                            break;
                        }
                    }
                }
                // OSC: tới BEL hoặc ESC \.
                Some(']') => {
                    while let Some(d) = chars.next() {
                        if d == '\x07' {
                            break;
                        }
                        if d == '\x1b' {
                            chars.next();
                            break;
                        }
                    }
                }
                _ => {}
            }
            continue;
        }
        width += c.width().unwrap_or(0);
    }
    width
}

/// Số cột của terminal.
pub fn columns() -> usize {
    crossterm::terminal::size().map(|(w, _)| w as usize).unwrap_or(80)
}

/// Chuỗi vẽ prompt phải ở mép phải dòng hiện tại rồi trả con trỏ về chỗ cũ.
/// `used` = số cột prompt trái + dòng đang gõ đã chiếm. Rỗng nếu không đủ chỗ.
pub fn rprompt_overlay(rprompt: &str, used: usize, cols: usize) -> String {
    let w = visible_width(rprompt);
    if w == 0 || used + w + 2 > cols {
        return String::new();
    }
    // ESC 7 / ESC 8: lưu / trả vị trí con trỏ; CSI n G: tới cột n.
    format!("\x1b7\x1b[{}G{}\x1b[0m\x1b8", cols - w + 1, rprompt)
}

/// Số dòng màn hình mà `prompt` + `line` chiếm (tính cả tự xuống dòng).
pub fn rows_used(prompt: &str, line: &str, cols: usize) -> usize {
    let cols = cols.max(1);
    let mut rows = 1;
    let mut col = 0;
    let feed = |text: &str, rows: &mut usize, col: &mut usize| {
        for (i, seg) in text.split('\n').enumerate() {
            if i > 0 {
                *rows += 1;
                *col = 0;
            }
            let w = visible_width(seg);
            *col += w;
            // Dòng đầy đúng mép thì con trỏ đã nhảy xuống dòng kế.
            if *col >= cols {
                *rows += *col / cols;
                *col %= cols;
            }
        }
    };
    feed(prompt, &mut rows, &mut col);
    feed(line, &mut rows, &mut col);
    rows
}

/// Sau khi Enter: xoá prompt đầy đủ vừa vẽ, in lại bản thu gọn + lệnh.
pub fn redraw_transient(full_prompt: &str, transient: &str, line: &str, shown: &str) {
    let rows = rows_used(full_prompt, line, columns());
    // Con trỏ đang ở đầu dòng ngay dưới khối prompt + lệnh.
    emit(&format!("\x1b[{}A\r\x1b[J{}{}\n", rows, transient, shown));
}

#[cfg(test)]
mod tests {
    #[test]
    fn strip_ansi_keeps_text() {
        use super::strip_ansi;
        assert_eq!(strip_ansi("\x1b[1;36mjak\x1b[0m ok", false), "jak ok");
        // Chỉ bỏ SGR: xoá dòng giữ nguyên trừ khi all_csi.
        assert_eq!(strip_ansi("\r\x1b[Kxong", false), "\r\x1b[Kxong");
        assert_eq!(strip_ansi("\r\x1b[Kxong", true), "\rxong");
        // OSC và ESC lẻ không đụng tới.
        assert_eq!(strip_ansi("\x1b]0;t\x07a", true), "\x1b]0;t\x07a");
        assert_eq!(strip_ansi("a\x1b", true), "a\x1b");
        assert_eq!(strip_ansi("tiếng Việt", true), "tiếng Việt");
    }

    use super::*;

    #[test]
    fn width_ignores_escapes() {
        assert_eq!(visible_width("\x1b[1;36m~/code\x1b[0m ❯ "), 9);
        assert_eq!(visible_width("a\x1b]133;B\x07b"), 2);
        assert_eq!(visible_width("a\x1b]7;file://h/x\x1b\\b"), 2);
        assert_eq!(visible_width("日本"), 4);
    }

    #[test]
    fn osc7_encodes_path() {
        assert_eq!(osc7("box", "/home/a b/dự án"), "\x1b]7;file://box/home/a%20b/d%E1%BB%B1%20%C3%A1n\x1b\\");
    }

    #[test]
    fn title_strips_controls() {
        assert_eq!(title_seq("ls\x1b]0;evil\x07"), "\x1b]0;ls]0;evil\x07");
    }

    #[test]
    fn rprompt_fits_or_hides() {
        let s = rprompt_overlay("\x1b[2m12:00\x1b[0m", 10, 80);
        assert!(s.contains("\x1b[76G"), "{s:?}");
        assert!(rprompt_overlay("12:00", 75, 80).is_empty());
        assert!(rprompt_overlay("", 0, 80).is_empty());
    }

    #[test]
    fn counts_rows() {
        assert_eq!(rows_used("~ ❯ ", "ls", 80), 1);
        assert_eq!(rows_used("~ ❯ ", "for x in 1\ndo :\ndone", 80), 3);
        assert_eq!(rows_used("top\n❯ ", "ls", 80), 2);
        assert_eq!(rows_used("> ", &"x".repeat(100), 40), 3);
        assert_eq!(rows_used("> ", &"x".repeat(38), 40), 2);
    }
}

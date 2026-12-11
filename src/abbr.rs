//! Abbreviation kiểu fish: gõ `gs` rồi dấu cách (hoặc Enter) ở vị trí tên lệnh
//! → dòng đang gõ đổi thành `git status`. Khác alias: người dùng nhìn thấy lệnh
//! thật, lịch sử lưu lệnh thật.

#[allow(unused_imports)]
use crate::{ceprint as eprint, ceprintln as eprintln, cprint as print, cprintln as println};
use std::collections::BTreeMap;
use std::sync::Mutex;

/// Bản sao bảng abbr cho handler phím của rustyline (phải Send + Sync nên không
/// giữ được `Rc<RefCell<Shell>>`). Đồng bộ trước mỗi prompt.
static TABLE: Mutex<BTreeMap<String, String>> = Mutex::new(BTreeMap::new());

/// Yêu cầu bung abbr đang chờ `Completer` thực hiện: (vị trí bắt đầu, text thay).
static PENDING: Mutex<Option<(usize, String)>> = Mutex::new(None);

pub fn take_pending() -> Option<(usize, String)> {
    PENDING.lock().ok()?.take()
}

pub fn sync(abbrs: &BTreeMap<String, String>) {
    if let Ok(mut t) = TABLE.lock() {
        if *t != *abbrs {
            *t = abbrs.clone();
        }
    }
}

/// Đang ở trong nháy chưa đóng?
fn in_quote(text: &str) -> bool {
    let mut quote: Option<char> = None;
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        match quote {
            Some(q) if c == q => quote = None,
            Some('"') if c == '\\' => {
                chars.next();
            }
            Some(_) => {}
            None => match c {
                '\\' => {
                    chars.next();
                }
                '\'' | '"' => quote = Some(c),
                _ => {}
            },
        }
    }
    quote.is_some()
}

/// Từ cuối của `before` (phần dòng trước con trỏ) là abbr ở vị trí tên lệnh?
/// Trả về (vị trí byte bắt đầu từ đó, lệnh đầy đủ).
pub fn at_end(before: &str, abbrs: &BTreeMap<String, String>) -> Option<(usize, String)> {
    let start = before.rfind(|c: char| c.is_whitespace() || matches!(c, '|' | ';' | '&' | '(')).map_or(0, |p| {
        p + before[p..].chars().next().map_or(1, char::len_utf8)
    });
    let word = &before[start..];
    let expansion = abbrs.get(word)?;
    let head = before[..start].trim_end();
    let command_position = head.is_empty() || head.ends_with(['|', ';', '&', '(']);
    if !command_position || in_quote(&before[..start]) {
        return None;
    }
    Some((start, expansion.clone()))
}

/// Enter: bung abbr đứng cuối dòng (vd gõ `gs⏎`).
pub fn expand_line(line: &str, abbrs: &BTreeMap<String, String>) -> Option<String> {
    if line.ends_with(char::is_whitespace) || line.contains('\n') {
        return None;
    }
    let (start, expansion) = at_end(line, abbrs)?;
    Some(format!("{}{}", &line[..start], expansion))
}

/// Handler cho phím cách.
pub struct SpaceExpander;

impl rustyline::ConditionalEventHandler for SpaceExpander {
    fn handle(
        &self,
        _evt: &rustyline::Event,
        _n: rustyline::RepeatCount,
        _positive: bool,
        ctx: &rustyline::EventContext,
    ) -> Option<rustyline::Cmd> {
        if ctx.mode() == rustyline::EditMode::Vi && ctx.input_mode() != rustyline::InputMode::Insert {
            return None;
        }
        let before = &ctx.line()[..ctx.pos()];
        let table = TABLE.lock().ok()?;
        if table.is_empty() {
            return None;
        }
        let (start, expansion) = at_end(before, &table)?;
        // `Cmd::Replace` để con trỏ đứng TRƯỚC đoạn vừa chèn, nên mượn đường
        // completion: 1 ứng viên duy nhất → rustyline thay `start..pos` và đặt
        // con trỏ ngay sau.
        *PENDING.lock().ok()? = Some((start, format!("{} ", expansion)));
        Some(rustyline::Cmd::Complete)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table() -> BTreeMap<String, String> {
        [("gs", "git status"), ("ll", "ls -la")].iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }

    #[test]
    fn expands_only_in_command_position() {
        let t = table();
        assert_eq!(at_end("gs", &t), Some((0, "git status".into())));
        assert_eq!(at_end("cd x && gs", &t), Some((8, "git status".into())));
        assert_eq!(at_end("ls |gs", &t), Some((4, "git status".into())));
        assert_eq!(at_end("echo gs", &t), None);
        assert_eq!(at_end("echo 'a; gs", &t), None);
        assert_eq!(at_end("g", &t), None);
        assert_eq!(at_end("", &t), None);
    }

    #[test]
    fn enter_expands_trailing_abbr_once() {
        let t = table();
        assert_eq!(expand_line("gs", &t), Some("git status".into()));
        assert_eq!(expand_line("true; ll", &t), Some("true; ls -la".into()));
        // đã bung bằng dấu cách rồi → không bung lần nữa
        assert_eq!(expand_line("ls -la", &t), None);
        assert_eq!(expand_line("gs ", &t), None);
        assert_eq!(expand_line("gs --short", &t), None);
    }
}

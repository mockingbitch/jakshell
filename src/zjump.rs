//! `z <từ khoá…>` / `jak go` — nhảy tới thư mục hay dùng.
//!
//! Không cần cơ sở dữ liệu riêng: lịch sử lệnh đã ghi thư mục + thời điểm của
//! mọi lệnh, nên "thư mục hay dùng + gần đây" tính thẳng từ đó (frecency như
//! `z` / zoxide: mỗi lệnh chạy ở thư mục cộng điểm, lệnh càng mới điểm càng cao).

#[allow(unused_imports)]
use crate::{ceprint as eprint, ceprintln as eprintln, cprint as print, cprintln as println};
use anyhow::{anyhow, Result};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use crate::histstore::Entry;
use crate::shell::Shell;

/// Trọng số theo tuổi của 1 lần dùng thư mục.
fn weight(age_secs: i64) -> f64 {
    match age_secs {
        i64::MIN..=3_600 => 4.0,
        3_601..=86_400 => 2.0,
        86_401..=604_800 => 1.0,
        _ => 0.25,
    }
}

/// Điểm của từng thư mục, cao trước.
pub fn scores(entries: &[Entry], now: i64) -> Vec<(String, f64)> {
    let mut map: HashMap<&str, f64> = HashMap::new();
    for e in entries {
        if e.cwd.is_empty() {
            continue;
        }
        // Lịch sử nhập từ bản cũ không có thời điểm → coi như rất cũ.
        let age = if e.ts > 0 { now - e.ts } else { i64::MAX };
        *map.entry(e.cwd.as_str()).or_insert(0.0) += weight(age);
    }
    let mut out: Vec<(String, f64)> = map.into_iter().map(|(d, s)| (d.to_string(), s)).collect();
    out.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal).then(a.0.cmp(&b.0)));
    out
}

/// Mọi từ khoá xuất hiện theo thứ tự trong đường dẫn; từ khoá cuối phải nằm ở
/// thành phần cuối (như zoxide: `z src` không nhảy tới `~/src/foo`). Không
/// phân biệt hoa thường trừ khi từ khoá có chữ hoa.
pub fn matches(path: &str, keywords: &[&str]) -> bool {
    let smart = keywords.iter().any(|k| k.chars().any(char::is_uppercase));
    let fold = |s: &str| if smart { s.to_string() } else { s.to_lowercase() };
    let hay = fold(path);
    let mut from = 0;
    for (i, kw) in keywords.iter().enumerate() {
        let kw = fold(kw);
        let pos = if i + 1 == keywords.len() {
            // Lần xuất hiện cuối cùng phải nằm sau dấu `/` cuối.
            let Some(p) = hay.rfind(&kw) else { return false };
            let last_sep = hay.trim_end_matches('/').rfind('/').unwrap_or(0);
            if p < from || (p + kw.len() <= last_sep && !kw.contains('/')) {
                return false;
            }
            p
        } else {
            match hay[from..].find(&kw) {
                Some(p) => from + p,
                None => return false,
            }
        };
        from = pos + kw.len();
    }
    true
}

/// Các thư mục khớp (còn tồn tại, khác `cwd`), điểm cao trước.
pub fn candidates(entries: &[Entry], keywords: &[&str], cwd: &str) -> Vec<(String, f64)> {
    let now = chrono::Utc::now().timestamp();
    scores(entries, now)
        .into_iter()
        .filter(|(d, _)| d != cwd && matches(d, keywords))
        .filter(|(d, _)| std::path::Path::new(d).is_dir())
        .collect()
}

fn tilde(path: &str) -> String {
    match dirs::home_dir().map(|h| h.display().to_string()) {
        Some(h) if path == h => "~".into(),
        Some(h) if path.starts_with(&format!("{}/", h)) => format!("~{}", &path[h.len()..]),
        _ => path.to_string(),
    }
}

fn help() {
    println!("\x1b[1mz\x1b[0m — nhảy tới thư mục hay dùng (tính từ lịch sử lệnh)\n");
    println!("  z <từ khoá…>     tới thư mục khớp, hay dùng + gần đây nhất   (vd: z jak, z proj api)");
    println!("  z -l [từ khoá…]  liệt kê các thư mục khớp kèm điểm");
    println!("  z -              về thư mục trước đó (như cd -)");
    println!("  z <đường dẫn>    thư mục có thật thì cd thẳng tới đó");
    println!("\n\x1b[2mTab sau `z ` để chọn. `jak go` là tên khác của `z`.\x1b[0m");
}

pub fn run(shell: &Rc<RefCell<Shell>>, args: &[&str]) -> Result<i32> {
    let list = matches!(args.first(), Some(&"-l" | &"--list"));
    let kw: Vec<&str> = args.iter().skip(list as usize).copied().collect();
    match args.first() {
        Some(&"-h" | &"--help" | &"help") => {
            help();
            return Ok(0);
        }
        None | Some(&"-") => return crate::builtins::cd(shell, args),
        _ => {}
    }
    if !list && kw.len() == 1 {
        let p = shellexpand::tilde(kw[0]).to_string();
        let abs = if std::path::Path::new(&p).is_absolute() { p.clone().into() } else { shell.borrow().cwd.join(&p) };
        if abs.is_dir() {
            return crate::builtins::cd(shell, &[p.as_str()]);
        }
    }
    let cwd = shell.borrow().cwd.display().to_string();
    let found = candidates(&shell.borrow().history, &kw, if list { "" } else { &cwd });
    if list {
        for (dir, score) in found.iter().take(30) {
            println!("{:>7.1}  {}", score, tilde(dir));
        }
        return Ok(if found.is_empty() { 1 } else { 0 });
    }
    let Some((dir, _)) = found.first() else {
        return Err(anyhow!("z: chưa từng chạy lệnh ở thư mục nào khớp `{}`", kw.join(" ")));
    };
    let code = crate::builtins::cd(shell, &[dir.as_str()])?;
    println!("\x1b[2m→ {}\x1b[0m", tilde(dir));
    Ok(code)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn e(cwd: &str, ts: i64) -> Entry {
        Entry { cmd: "x".into(), ts, cwd: cwd.into(), code: Some(0), ms: None, sid: 1 }
    }

    #[test]
    fn keyword_matching() {
        assert!(matches("/home/a/Desktop/jakshell", &["jak"]));
        assert!(matches("/home/a/Desktop/jakshell", &["desk", "shell"]));
        assert!(matches("/home/a/Desktop/JakShell", &["jakshell"]));
        // từ khoá cuối phải ở thành phần cuối
        assert!(!matches("/home/a/src/foo", &["src"]));
        assert!(matches("/home/a/src/foo", &["src", "foo"]));
        // sai thứ tự
        assert!(!matches("/home/a/proj/api", &["api", "proj"]));
        // có chữ hoa → phân biệt hoa thường
        assert!(!matches("/home/a/desktop", &["Desktop"]));
        // từ khoá chứa `/` được phép vắt qua thành phần
        assert!(matches("/home/a/proj/api", &["proj/api"]));
    }

    #[test]
    fn frecency_prefers_recent_and_frequent() {
        let now = 1_000_000;
        let entries =
            vec![e("/old", now - 30 * 86_400), e("/old", now - 31 * 86_400), e("/old", now - 32 * 86_400), e("/new", now - 60), e("", now)];
        let s = scores(&entries, now);
        assert_eq!(s[0].0, "/new");
        assert_eq!(s.len(), 2);
        // nhiều lần gần đây thắng 1 lần gần đây
        let entries = vec![e("/a", now - 10), e("/b", now - 10), e("/b", now - 20)];
        assert_eq!(scores(&entries, now)[0].0, "/b");
    }
}

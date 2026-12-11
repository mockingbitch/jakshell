//! Tự nạp biến môi trường theo thư mục: vào thư mục có `.jakenv` / `.env`
//! (hoặc thư mục con của nó) thì nạp, ra khỏi thì trả lại giá trị cũ.
//!
//! An toàn:
//!   - File chỉ được ĐỌC như dữ liệu `KEY=VALUE` — không chạy lệnh nào trong đó
//!     (`$(…)` và backtick giữ nguyên văn).
//!   - Mỗi file phải được cho phép 1 lần bằng `jak trust`; nội dung đổi (SHA-256
//!     khác) thì phải cho phép lại. Biến như `PATH` / `LD_PRELOAD` vì thế không
//!     thể bị 1 repo lạ âm thầm đặt.

#[allow(unused_imports)]
use crate::{ceprint as eprint, ceprintln as eprintln, cprint as print, cprintln as println};
use anyhow::{anyhow, Result};
use std::cell::RefCell;
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use crate::shell::Shell;

#[derive(Default)]
pub struct State {
    loaded: Option<Loaded>,
    /// File chưa được tin đã nhắc trong phiên này (mỗi file nhắc 1 lần).
    hinted: HashSet<PathBuf>,
}

struct Loaded {
    file: PathBuf,
    stamp: Stamp,
    /// (tên, giá trị cũ, trước đó có export không) — để trả lại khi rời thư mục.
    saved: Vec<(String, Option<String>, bool)>,
}

/// Dấu vết thay đổi của file (kích thước + thời điểm sửa).
type Stamp = (u64, Option<std::time::SystemTime>);

fn stamp(path: &Path) -> Stamp {
    std::fs::metadata(path).map(|m| (m.len(), m.modified().ok())).unwrap_or((0, None))
}

// ── SHA-256 (không thêm crate) ──────────────────────────────────────────────

pub fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98, 0x12835b01,
        0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc,
        0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147,
        0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
        0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116, 0x1e376c08,
        0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208,
        0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];
    let mut h: [u32; 8] =
        [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&((data.len() as u64) * 8).to_be_bytes());
    for chunk in msg.chunks(64) {
        let mut w = [0u32; 64];
        for (i, word) in chunk.chunks(4).enumerate() {
            w[i] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let mut v = h;
        for i in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let ch = (v[4] & v[5]) ^ (!v[4] & v[6]);
            let t1 = v[7].wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
            let t2 = s0.wrapping_add(maj);
            v = [t1.wrapping_add(t2), v[0], v[1], v[2], v[3].wrapping_add(t1), v[4], v[5], v[6]];
        }
        for i in 0..8 {
            h[i] = h[i].wrapping_add(v[i]);
        }
    }
    h.iter().map(|x| format!("{:08x}", x)).collect()
}

// ── Kho file đã cho phép ────────────────────────────────────────────────────

fn trust_path(shell: &Shell) -> PathBuf {
    shell.config_dir().join("trusted-env.json")
}

fn read_trust(shell: &Shell) -> BTreeMap<String, String> {
    std::fs::read_to_string(trust_path(shell)).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}

fn write_trust(shell: &Shell, map: &BTreeMap<String, String>) -> Result<()> {
    let path = trust_path(shell);
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_string_pretty(map)?)?;
    std::fs::rename(&tmp, &path)?;
    Ok(())
}

fn is_trusted(shell: &Shell, file: &Path, content: &str) -> bool {
    read_trust(shell).get(&file.display().to_string()).is_some_and(|h| *h == sha256_hex(content.as_bytes()))
}

// ── Đọc file ────────────────────────────────────────────────────────────────

fn valid_name(k: &str) -> bool {
    !k.is_empty()
        && !k.starts_with(|c: char| c.is_ascii_digit())
        && k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// Thay `$VAR` / `${VAR}` bằng giá trị (biến trong file trước, rồi biến shell).
fn interpolate(s: &str, lookup: &dyn Fn(&str) -> Option<String>) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '\\' && chars.get(i + 1) == Some(&'$') {
            out.push('$');
            i += 2;
            continue;
        }
        if chars[i] == '$' {
            let braced = chars.get(i + 1) == Some(&'{');
            let start = i + 1 + braced as usize;
            let mut end = start;
            while end < chars.len() && (chars[end].is_ascii_alphanumeric() || chars[end] == '_') {
                end += 1;
            }
            let name: String = chars[start..end].iter().collect();
            let closed = !braced || chars.get(end) == Some(&'}');
            if valid_name(&name) && closed {
                out.push_str(&lookup(&name).unwrap_or_default());
                i = end + braced as usize;
                continue;
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

/// Parse nội dung `.env` → danh sách (tên, giá trị) theo thứ tự xuất hiện.
pub fn parse(content: &str, env: &dyn Fn(&str) -> Option<String>) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for raw in content.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let line = line.strip_prefix("export ").map_or(line, str::trim_start);
        let Some((key, value)) = line.split_once('=') else { continue };
        let key = key.trim();
        if !valid_name(key) {
            continue;
        }
        let value = value.trim();
        let lookup = |name: &str| out.iter().rev().find(|(k, _)| k == name).map(|(_, v)| v.clone()).or_else(|| env(name));
        let parsed = if let Some(rest) = value.strip_prefix('\'') {
            // Nháy đơn: nguyên văn.
            rest.split('\'').next().unwrap_or("").to_string()
        } else if let Some(rest) = value.strip_prefix('"') {
            let mut text = String::new();
            let mut chars = rest.chars();
            while let Some(c) = chars.next() {
                match c {
                    '"' => break,
                    '\\' => match chars.next() {
                        Some('n') => text.push('\n'),
                        Some('t') => text.push('\t'),
                        Some('"') => text.push('"'),
                        Some('\\') => text.push('\\'),
                        // `\$` để interpolate xử lý (giữ `$` nguyên văn).
                        Some(o) => {
                            text.push('\\');
                            text.push(o);
                        }
                        None => text.push('\\'),
                    },
                    c => text.push(c),
                }
            }
            interpolate(&text, &lookup)
        } else {
            // Không nháy: bỏ ghi chú ` # …` cuối dòng.
            let bare = value.split(" #").next().unwrap_or("").trim_end();
            interpolate(bare, &lookup)
        };
        out.push((key.to_string(), parsed));
    }
    out
}

// ── Nạp / gỡ ────────────────────────────────────────────────────────────────

/// File env gần nhất: thư mục hiện tại rồi lần lượt các thư mục cha.
fn find_file(cwd: &Path, names: &[String]) -> Option<PathBuf> {
    let home = dirs::home_dir();
    let mut dir = Some(cwd);
    while let Some(d) = dir {
        // `~/.env` chỉ áp khi đang đứng ngay tại $HOME, không cho mọi thư mục con.
        if home.as_deref() == Some(d) && d != cwd {
            break;
        }
        for n in names {
            let p = d.join(n);
            if p.is_file() {
                return Some(p);
            }
        }
        dir = d.parent();
    }
    None
}

fn display(p: &Path) -> String {
    crate::prompt::shorten_cwd(&p.display().to_string())
}

fn unload(shell: &Rc<RefCell<Shell>>, quiet: bool) {
    let Some(loaded) = shell.borrow_mut().autoenv_state.loaded.take() else { return };
    let mut sh = shell.borrow_mut();
    for (name, old, exported) in loaded.saved.iter().rev() {
        let _ = match old {
            Some(v) if *exported => sh.export_var(name, Some(v)),
            Some(v) => {
                sh.unexport_var(name);
                sh.set_var(name, v)
            }
            None => sh.unset_var(name),
        };
    }
    if !quiet {
        eprintln!("\x1b[2m🌱 đã gỡ {} biến của {}\x1b[0m", loaded.saved.len(), display(&loaded.file));
    }
}

fn load(shell: &Rc<RefCell<Shell>>, file: &Path, content: &str) {
    let vars = {
        let sh = shell.borrow();
        parse(content, &|n| sh.get_var(n))
    };
    let mut saved = Vec::new();
    {
        let mut sh = shell.borrow_mut();
        for (k, v) in &vars {
            let old = sh.env.get(k).cloned();
            let exported = sh.exported.contains(k);
            if sh.export_var(k, Some(v)).is_ok() && !saved.iter().any(|(n, _, _): &(String, _, _)| n == k) {
                saved.push((k.clone(), old, exported));
            }
        }
    }
    eprintln!("\x1b[2m🌱 nạp {} biến từ {}\x1b[0m", saved.len(), display(file));
    shell.borrow_mut().autoenv_state.loaded = Some(Loaded { file: file.to_path_buf(), stamp: stamp(file), saved });
}

/// Gọi trước mỗi prompt: đồng bộ biến với thư mục hiện tại.
pub fn sync(shell: &Rc<RefCell<Shell>>) {
    let (enabled, cwd, names) = {
        let sh = shell.borrow();
        (sh.autoenv.enabled, sh.cwd.clone(), sh.autoenv.files.clone())
    };
    if !enabled {
        if shell.borrow().autoenv_state.loaded.is_some() {
            unload(shell, true);
        }
        return;
    }
    let found = find_file(&cwd, &names);
    // Vẫn file đó, chưa đổi → không làm gì (đường nhanh: chỉ vài lần stat).
    {
        let sh = shell.borrow();
        match (&sh.autoenv_state.loaded, &found) {
            (Some(l), Some(f)) if l.file == *f && l.stamp == stamp(f) => return,
            (None, None) => return,
            _ => {}
        }
    }
    unload(shell, false);
    let Some(file) = found else { return };
    let Ok(content) = std::fs::read_to_string(&file) else { return };
    if is_trusted(&shell.borrow(), &file, &content) {
        load(shell, &file, &content);
    } else if shell.borrow_mut().autoenv_state.hinted.insert(file.clone()) {
        eprintln!(
            "\x1b[2m🌱 {} chưa được cho phép — gõ \x1b[0m\x1b[36mjak trust\x1b[0m\x1b[2m để tự nạp biến khi vào thư mục này.\x1b[0m",
            display(&file)
        );
    }
}

fn target_file(shell: &Shell, arg: Option<&str>) -> Result<PathBuf> {
    let names = &shell.autoenv.files;
    let found = match arg {
        Some(a) => {
            let p = PathBuf::from(shellexpand::tilde(a).to_string());
            let p = if p.is_absolute() { p } else { shell.cwd.join(p) };
            if p.is_dir() {
                names.iter().map(|n| p.join(n)).find(|f| f.is_file())
            } else {
                p.is_file().then_some(p)
            }
        }
        None => find_file(&shell.cwd, names),
    };
    found.ok_or_else(|| anyhow!("không tìm thấy file env ({}) ở đây hoặc thư mục cha", names.join(", ")))
}

/// `jak trust [file|thư_mục]`
pub fn trust(shell: &Rc<RefCell<Shell>>, args: &[&str]) -> Result<i32> {
    let file = target_file(&shell.borrow(), args.first().copied())?;
    let content = std::fs::read_to_string(&file)?;
    let names: Vec<String> = parse(&content, &|_| None).into_iter().map(|(k, _)| k).collect();
    let mut map = read_trust(&shell.borrow());
    map.insert(file.display().to_string(), sha256_hex(content.as_bytes()));
    write_trust(&shell.borrow(), &map)?;
    println!("✓ Đã cho phép {} ({} biến: {})", display(&file), names.len(), names.join(", "));
    println!("\x1b[2m  File đổi nội dung thì cần `jak trust` lại. Bỏ cho phép: `jak untrust`.\x1b[0m");
    // Nạp ngay nếu file áp cho thư mục hiện tại.
    shell.borrow_mut().autoenv_state.loaded.as_mut().map(|l| l.stamp = (0, None));
    sync(shell);
    Ok(0)
}

/// `jak untrust [file|thư_mục]`
pub fn untrust(shell: &Rc<RefCell<Shell>>, args: &[&str]) -> Result<i32> {
    let file = target_file(&shell.borrow(), args.first().copied())?;
    let mut map = read_trust(&shell.borrow());
    if map.remove(&file.display().to_string()).is_none() {
        println!("{} vốn chưa được cho phép.", display(&file));
        return Ok(0);
    }
    write_trust(&shell.borrow(), &map)?;
    if shell.borrow().autoenv_state.loaded.as_ref().is_some_and(|l| l.file == file) {
        unload(shell, false);
    }
    shell.borrow_mut().autoenv_state.hinted.insert(file.clone());
    println!("✓ Đã bỏ cho phép {}", display(&file));
    Ok(0)
}

/// `jak env` — trạng thái tự nạp (chỉ in TÊN biến, không in giá trị).
pub fn status(shell: &Rc<RefCell<Shell>>) -> Result<i32> {
    let sh = shell.borrow();
    if !sh.autoenv.enabled {
        println!("Tự nạp env đang tắt (`[autoenv] enabled = false`).");
        return Ok(0);
    }
    println!("\x1b[1mTự nạp env\x1b[0m \x1b[2m(tìm: {})\x1b[0m", sh.autoenv.files.join(", "));
    match &sh.autoenv_state.loaded {
        Some(l) => {
            println!("  Đang nạp: {}", display(&l.file));
            let names: Vec<&str> = l.saved.iter().map(|(n, _, _)| n.as_str()).collect();
            println!("  Biến:     {}", names.join(", "));
        }
        None => match find_file(&sh.cwd, &sh.autoenv.files) {
            Some(f) => println!("  {} chưa được cho phép — gõ `jak trust`.", display(&f)),
            None => println!("  Thư mục này không có file env."),
        },
    }
    let trusted = read_trust(&sh);
    if !trusted.is_empty() {
        println!("  Đã cho phép:");
        for path in trusted.keys() {
            println!("    {}", display(Path::new(path)));
        }
    }
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_known_vectors() {
        assert_eq!(sha256_hex(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert_eq!(sha256_hex(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        // > 1 khối
        assert_eq!(
            sha256_hex(&[b'a'; 200]),
            "c2a908d98f5df987ade41b5fce213067efbcc21ef2240212a41e54b5e7c28ae5"
        );
    }

    #[test]
    fn parses_dotenv() {
        let env = |n: &str| (n == "HOME").then(|| "/home/u".to_string());
        let src = "# ghi chú\nexport A=1\nB = hai ba  # chú thích\nC='$A nguyên văn'\nD=\"x${A}y\\n$HOME\"\nE=$B/$MISSING\n1BAD=x\nkhông hợp lệ\nF=\"a\\$A\"\nG=$(rm -rf /)\n";
        let got = parse(src, &env);
        let expect = [
            ("A", "1"),
            ("B", "hai ba"),
            ("C", "$A nguyên văn"),
            ("D", "x1y\n/home/u"),
            ("E", "hai ba/"),
            ("F", "a$A"),
            ("G", "$(rm -rf /)"),
        ];
        let got: Vec<(&str, &str)> = got.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
        assert_eq!(got, expect);
    }

    #[test]
    fn finds_nearest_ancestor() {
        let root = std::env::temp_dir().join(format!("jaksh-autoenv-{}", std::process::id()));
        let deep = root.join("a/b");
        std::fs::create_dir_all(&deep).unwrap();
        std::fs::write(root.join(".env"), "X=1\n").unwrap();
        let names = vec![".jakenv".to_string(), ".env".to_string()];
        assert_eq!(find_file(&deep, &names), Some(root.join(".env")));
        std::fs::write(deep.join(".jakenv"), "X=2\n").unwrap();
        assert_eq!(find_file(&deep, &names), Some(deep.join(".jakenv")));
        std::fs::remove_dir_all(&root).ok();
    }
}

//! Tab completion theo lệnh: bộ dựng sẵn (ssh, make, npm/pnpm/yarn/bun, cargo,
//! kill, systemctl) + completion do người dùng khai báo bằng TOML.
//!
//! Khai báo: `~/.config/jaksh/completions/<lệnh>.toml`
//!
//! ```toml
//! flags = ["--env", "--dry-run"]            # gợi ý khi đang gõ `-…`
//! args  = ["staging", { value = "production", desc = "máy thật" }]
//! dynamic = "ls ~/apps"                      # mỗi dòng stdout là 1 gợi ý
//!
//! [sub.start]                                 # subcommand (lồng được nhiều cấp)
//! desc = "Khởi động dịch vụ"
//! flags = ["--force"]
//! dynamic = "docker ps --format '{{.Names}}'"
//! ```
//!
//! File của người dùng được ưu tiên hơn bộ dựng sẵn cùng tên lệnh.

#[allow(unused_imports)]
use crate::{ceprint as eprint, ceprintln as eprintln, cprint as print, cprintln as println};
use rustyline::completion::Pair;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const ICON: &str = "◆ ";
/// Lệnh `dynamic` chạy quá lâu thì bỏ (Tab không được treo).
const DYNAMIC_TIMEOUT_MS: u64 = 1500;

#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(untagged)]
enum Item {
    Plain(String),
    Detailed { value: String, #[serde(default)] desc: String },
}

impl Item {
    fn parts(&self) -> (&str, &str) {
        match self {
            Item::Plain(v) => (v, ""),
            Item::Detailed { value, desc } => (value, desc),
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(default)]
struct Spec {
    desc: String,
    flags: Vec<Item>,
    args: Vec<Item>,
    /// Lệnh shell — mỗi dòng stdout là 1 gợi ý (`giá_trị<TAB>mô tả` tuỳ chọn).
    dynamic: String,
    sub: BTreeMap<String, Spec>,
}

fn pair(value: &str, desc: &str) -> Pair {
    let display = if desc.is_empty() { format!("{}{}", ICON, value) } else { format!("{}{:<22}  \x1b[2m{}\x1b[0m", ICON, value, desc) };
    Pair { display, replacement: value.to_string() }
}

fn pairs<'a>(items: impl IntoIterator<Item = (&'a str, &'a str)>, frag: &str) -> Vec<Pair> {
    items.into_iter().filter(|(v, _)| v.starts_with(frag)).map(|(v, d)| pair(v, d)).collect()
}

fn names(list: &[String], frag: &str, desc: &str) -> Vec<Pair> {
    pairs(list.iter().map(|s| (s.as_str(), desc)), frag)
}

fn statics(list: &[&str], frag: &str, desc: &str) -> Vec<Pair> {
    pairs(list.iter().map(|s| (*s, desc)), frag)
}

/// Chạy lệnh, trả các dòng stdout; rỗng nếu lỗi hoặc quá thời gian.
fn run_lines(mut cmd: Command, cwd: &Path) -> Vec<String> {
    let Ok(mut child) = cmd.current_dir(cwd).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn() else {
        return Vec::new();
    };
    let Some(mut out) = child.stdout.take() else { return Vec::new() };
    let reader = std::thread::spawn(move || {
        let mut s = String::new();
        let _ = std::io::Read::read_to_string(&mut out, &mut s);
        s
    });
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(DYNAMIC_TIMEOUT_MS);
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if std::time::Instant::now() >= deadline => {
                let _ = child.kill();
                let _ = child.wait();
                return Vec::new();
            }
            Ok(None) => std::thread::sleep(std::time::Duration::from_millis(10)),
            Err(_) => return Vec::new(),
        }
    }
    reader.join().unwrap_or_default().lines().map(|l| l.trim_end().to_string()).filter(|l| !l.trim().is_empty()).collect()
}

fn sh_lines(script: &str, cwd: &Path) -> Vec<String> {
    let mut c = Command::new("sh");
    c.arg("-c").arg(script);
    run_lines(c, cwd)
}

fn prog_lines(prog: &str, args: &[&str], cwd: &Path) -> Vec<String> {
    let mut c = Command::new(prog);
    c.args(args);
    run_lines(c, cwd)
}

// ── Khai báo TOML của người dùng ────────────────────────────────────────────

fn spec_dir() -> Option<PathBuf> {
    dirs::home_dir().map(|h| h.join(".config/jaksh/completions"))
}

fn load_spec(cmd: &str) -> Option<Spec> {
    if cmd.is_empty() || cmd.contains('/') {
        return None;
    }
    let text = std::fs::read_to_string(spec_dir()?.join(format!("{}.toml", cmd))).ok()?;
    match toml::from_str(&text) {
        Ok(spec) => Some(spec),
        Err(_) => None,
    }
}

/// Tên các lệnh có file completion (cho `jak completions`).
pub fn user_specs() -> Vec<(String, Result<usize, String>)> {
    let Some(dir) = spec_dir() else { return Vec::new() };
    let Ok(rd) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut out: Vec<(String, Result<usize, String>)> = rd
        .flatten()
        .filter_map(|e| {
            let path = e.path();
            if path.extension()? != "toml" {
                return None;
            }
            let name = path.file_stem()?.to_string_lossy().into_owned();
            let parsed = std::fs::read_to_string(&path)
                .map_err(|e| e.to_string())
                .and_then(|t| toml::from_str::<Spec>(&t).map_err(|e| e.message().to_string()))
                .map(|s| s.sub.len());
            Some((name, parsed))
        })
        .collect();
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

fn complete_spec(spec: &Spec, words: &[String], frag: &str, cwd: &Path) -> Vec<Pair> {
    // Đi xuống theo các subcommand đã gõ.
    let mut node = spec;
    let mut positional_after = 0;
    for w in words.iter().skip(1).filter(|w| !w.starts_with('-')) {
        match node.sub.get(w.as_str()) {
            Some(next) if positional_after == 0 => node = next,
            _ => positional_after += 1,
        }
    }
    if frag.starts_with('-') {
        return pairs(node.flags.iter().map(Item::parts), frag);
    }
    let mut out = Vec::new();
    if positional_after == 0 {
        out.extend(pairs(node.sub.iter().map(|(k, s)| (k.as_str(), s.desc.as_str())), frag));
    }
    out.extend(pairs(node.args.iter().map(Item::parts), frag));
    if !node.dynamic.trim().is_empty() {
        for line in sh_lines(&node.dynamic, cwd) {
            let (value, desc) = line.split_once('\t').unwrap_or((&line, ""));
            if value.starts_with(frag) {
                out.push(pair(value.trim(), desc.trim()));
            }
        }
    }
    out
}

// ── Bộ dựng sẵn ─────────────────────────────────────────────────────────────

/// Host trong `~/.ssh/config` (+ file `Include` cùng thư mục) và `known_hosts`.
pub fn ssh_hosts(home: &Path) -> Vec<String> {
    let mut hosts: Vec<String> = Vec::new();
    let ssh = home.join(".ssh");
    let mut files = vec![ssh.join("config")];
    if let Ok(rd) = std::fs::read_dir(ssh.join("config.d")) {
        files.extend(rd.flatten().map(|e| e.path()));
    }
    for f in files {
        let Ok(text) = std::fs::read_to_string(&f) else { continue };
        for line in text.lines() {
            let mut it = line.split_whitespace();
            if !it.next().is_some_and(|k| k.eq_ignore_ascii_case("host")) {
                continue;
            }
            hosts.extend(it.filter(|h| !h.contains(['*', '?', '!'])).map(str::to_string));
        }
    }
    if let Ok(text) = std::fs::read_to_string(ssh.join("known_hosts")) {
        for line in text.lines() {
            let Some(field) = line.split_whitespace().next() else { continue };
            // Bỏ dòng đã băm (`|1|…`) và marker (`@cert-authority`).
            if field.starts_with('|') || field.starts_with('@') || field.starts_with('#') {
                continue;
            }
            for h in field.split(',') {
                let h = h.trim_start_matches('[').split(']').next().unwrap_or(h);
                if !h.is_empty() {
                    hosts.push(h.to_string());
                }
            }
        }
    }
    hosts.sort();
    hosts.dedup();
    hosts
}

/// Target trong Makefile (bỏ target đặc biệt `.PHONY`, pattern `%`, biến).
pub fn make_targets(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for line in text.lines() {
        if line.starts_with(['\t', ' ', '#', '.']) {
            continue;
        }
        let Some((head, rest)) = line.split_once(':') else { continue };
        // `VAR := x` / `VAR ::= x` không phải target.
        if rest.starts_with('=') || rest.starts_with(":=") || head.contains(['=', '$', '%']) {
            continue;
        }
        out.extend(
            head.split_whitespace()
                .filter(|t| t.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | '/')))
                .map(str::to_string),
        );
    }
    out.sort();
    out.dedup();
    out
}

fn find_up(cwd: &Path, name: &str) -> Option<PathBuf> {
    let mut dir = Some(cwd);
    while let Some(d) = dir {
        let p = d.join(name);
        if p.is_file() {
            return Some(p);
        }
        dir = d.parent();
    }
    None
}

/// `scripts` trong package.json gần nhất: (tên, lệnh).
fn npm_scripts(cwd: &Path) -> Vec<(String, String)> {
    let Some(path) = find_up(cwd, "package.json") else { return Vec::new() };
    let Ok(text) = std::fs::read_to_string(path) else { return Vec::new() };
    let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) else { return Vec::new() };
    v.get("scripts")
        .and_then(|s| s.as_object())
        .map(|m| m.iter().map(|(k, v)| (k.clone(), v.as_str().unwrap_or("").chars().take(50).collect())).collect())
        .unwrap_or_default()
}

fn node_pm(cmd: &str, words: &[String], frag: &str, cwd: &Path) -> Vec<Pair> {
    const SUBS: &[&str] = &[
        "install", "run", "test", "start", "build", "add", "remove", "update", "init", "exec", "publish", "link", "outdated",
        "audit", "ci", "uninstall", "dlx", "create",
    ];
    let positionals: Vec<&str> = words.iter().skip(1).map(String::as_str).filter(|w| !w.starts_with('-')).collect();
    let scripts = || -> Vec<Pair> {
        npm_scripts(cwd).iter().filter(|(k, _)| k.starts_with(frag)).map(|(k, v)| pair(k, v)).collect()
    };
    match positionals.as_slice() {
        [] => {
            let mut out = statics(SUBS, frag, cmd);
            // yarn / pnpm / bun chạy script trực tiếp: `yarn dev`.
            if cmd != "npm" {
                out.extend(scripts());
            }
            out
        }
        ["run" | "run-script"] => scripts(),
        _ => Vec::new(),
    }
}

fn cargo(words: &[String], frag: &str, cwd: &Path) -> Vec<Pair> {
    const SUBS: &[&str] = &[
        "build", "run", "test", "check", "clippy", "fmt", "doc", "bench", "clean", "update", "add", "remove", "install",
        "uninstall", "publish", "new", "init", "search", "tree", "fix", "metadata", "package", "login", "vendor",
    ];
    let prev = words.last().map(String::as_str).unwrap_or("");
    let stems = |dir: &str| -> Vec<String> {
        let root = find_up(cwd, "Cargo.toml").and_then(|p| p.parent().map(Path::to_path_buf));
        let Some(rd) = root.and_then(|r| std::fs::read_dir(r.join(dir)).ok()) else { return Vec::new() };
        let mut v: Vec<String> = rd
            .flatten()
            .filter_map(|e| {
                let p = e.path();
                (p.is_dir() || p.extension().is_some_and(|x| x == "rs")).then(|| p.file_stem().unwrap_or_default().to_string_lossy().into_owned())
            })
            .collect();
        v.sort();
        v
    };
    match prev {
        "--example" => return names(&stems("examples"), frag, "example"),
        "--bin" => return names(&stems("src/bin"), frag, "bin"),
        "--test" => return names(&stems("tests"), frag, "test"),
        "--bench" => return names(&stems("benches"), frag, "bench"),
        _ => {}
    }
    if words.iter().skip(1).all(|w| w.starts_with('-') || w.starts_with('+')) {
        return statics(SUBS, frag, "cargo");
    }
    Vec::new()
}

fn kill(cmd: &str, frag: &str, cwd: &Path) -> Vec<Pair> {
    if frag.starts_with('-') {
        const SIGS: &[&str] = &["-TERM", "-KILL", "-INT", "-HUP", "-STOP", "-CONT", "-USR1", "-USR2", "-QUIT", "-9", "-15"];
        return statics(SIGS, frag, "tín hiệu");
    }
    let user = std::env::var("USER").unwrap_or_default();
    let lines = prog_lines("ps", &["-u", &user, "-o", "pid=,comm="], cwd);
    let procs = lines.iter().filter_map(|l| l.trim().split_once(char::is_whitespace)).map(|(p, c)| (p.trim(), c.trim()));
    if cmd == "kill" {
        return pairs(procs, frag);
    }
    // pkill / killall nhận tên tiến trình.
    let mut list: Vec<String> = procs.map(|(_, c)| c.rsplit('/').next().unwrap_or(c).to_string()).collect();
    list.sort();
    list.dedup();
    names(&list, frag, "tiến trình")
}

fn systemctl(words: &[String], frag: &str, cwd: &Path) -> Vec<Pair> {
    const SUBS: &[&str] = &[
        "status", "start", "stop", "restart", "reload", "enable", "disable", "is-active", "is-enabled", "list-units",
        "list-unit-files", "daemon-reload", "cat", "edit", "show", "mask", "unmask", "list-timers", "reset-failed",
    ];
    const UNIT_SUBS: &[&str] = &[
        "status", "start", "stop", "restart", "reload", "enable", "disable", "is-active", "is-enabled", "cat", "edit", "show",
        "mask", "unmask", "reset-failed",
    ];
    if frag.starts_with('-') {
        return statics(&["--user", "--now", "--no-pager", "--failed", "--all", "--type=service"], frag, "systemctl");
    }
    let Some(sub) = words.iter().skip(1).find(|w| !w.starts_with('-')) else {
        return statics(SUBS, frag, "systemctl");
    };
    if !UNIT_SUBS.contains(&sub.as_str()) {
        return Vec::new();
    }
    let mut args = vec!["list-unit-files", "--no-legend", "--no-pager"];
    if words.iter().any(|w| w == "--user") {
        args.insert(0, "--user");
    }
    let units: Vec<String> =
        prog_lines("systemctl", &args, cwd).iter().filter_map(|l| l.split_whitespace().next().map(str::to_string)).collect();
    names(&units, frag, "unit")
}

/// Completion theo lệnh. Rỗng = không áp dụng (rơi về completion đường dẫn).
pub fn complete(words: &[String], frag: &str, cwd: &Path) -> Vec<Pair> {
    let Some(cmd) = words.first().map(String::as_str) else { return Vec::new() };
    if let Some(spec) = load_spec(cmd) {
        let out = complete_spec(&spec, words, frag, cwd);
        if !out.is_empty() {
            return out;
        }
    }
    match cmd {
        "ssh" | "sftp" | "mosh" | "ssh-copy-id" if !frag.starts_with('-') => {
            // Đã có host rồi thì phần còn lại là lệnh chạy từ xa.
            if words.iter().skip(1).any(|w| !w.starts_with('-')) && cmd != "ssh-copy-id" {
                return Vec::new();
            }
            let home = dirs::home_dir().unwrap_or_default();
            // `user@<Tab>` → giữ phần `user@`.
            let (prefix, host_frag) = frag.rsplit_once('@').map_or(("", frag), |(u, h)| (u, h));
            ssh_hosts(&home)
                .into_iter()
                .filter(|h| h.starts_with(host_frag))
                .map(|h| {
                    let full = if prefix.is_empty() { h } else { format!("{}@{}", prefix, h) };
                    pair(&full, "ssh host")
                })
                .collect()
        }
        "make" | "gmake" if !frag.starts_with('-') => ["GNUmakefile", "makefile", "Makefile"]
            .iter()
            .find_map(|n| std::fs::read_to_string(cwd.join(n)).ok())
            .map(|text| names(&make_targets(&text), frag, "target"))
            .unwrap_or_default(),
        "npm" | "pnpm" | "yarn" | "bun" if !frag.starts_with('-') => node_pm(cmd, words, frag, cwd),
        "cargo" if !frag.starts_with('-') => cargo(words, frag, cwd),
        "kill" | "pkill" | "killall" => kill(cmd, frag, cwd),
        "systemctl" => systemctl(words, frag, cwd),
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w(s: &str) -> Vec<String> {
        s.split_whitespace().map(str::to_string).collect()
    }

    fn values(p: Vec<Pair>) -> Vec<String> {
        p.into_iter().map(|p| p.replacement).collect()
    }

    fn tmp(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("jaksh-comp-{}-{}", std::process::id(), tag));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn makefile_targets() {
        let mk = "CC := gcc\nFLAGS = -O2\n.PHONY: all clean\nall: build test\nbuild:\n\tcc main.c\nclean test-unit:\n\trm -f x\n%.o: %.c\n$(OBJ): x\n# c: d\n";
        assert_eq!(make_targets(mk), vec!["all", "build", "clean", "test-unit"]);
    }

    #[test]
    fn ssh_config_hosts() {
        let home = tmp("ssh");
        std::fs::create_dir_all(home.join(".ssh")).unwrap();
        std::fs::write(home.join(".ssh/config"), "Host prod staging\n  User a\nhost *.internal !bad\nHost db-1\n").unwrap();
        std::fs::write(home.join(".ssh/known_hosts"), "|1|abc= ssh-rsa AAA\n[git.example.com]:2222,10.0.0.5 ssh-ed25519 AAA\n").unwrap();
        assert_eq!(ssh_hosts(&home), vec!["10.0.0.5", "db-1", "git.example.com", "prod", "staging"]);
        std::fs::remove_dir_all(&home).ok();
    }

    #[test]
    fn npm_run_lists_scripts() {
        let dir = tmp("npm");
        std::fs::write(dir.join("package.json"), r#"{"scripts":{"dev":"vite","build":"vite build","test":"vitest"}}"#).unwrap();
        let sub = dir.join("src");
        std::fs::create_dir_all(&sub).unwrap();
        assert_eq!(values(complete(&w("npm run"), "", &sub)), vec!["dev", "build", "test"]); // giữ thứ tự package.json
        assert_eq!(values(complete(&w("npm run"), "d", &sub)), vec!["dev"]);
        assert!(values(complete(&w("npm"), "ru", &sub)).contains(&"run".to_string()));
        // yarn chạy script trực tiếp
        assert!(values(complete(&w("yarn"), "de", &sub)).contains(&"dev".to_string()));
        assert!(!values(complete(&w("npm"), "de", &sub)).contains(&"dev".to_string()));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn cargo_subcommands_and_examples() {
        let dir = tmp("cargo");
        std::fs::write(dir.join("Cargo.toml"), "[package]\n").unwrap();
        std::fs::create_dir_all(dir.join("examples")).unwrap();
        std::fs::write(dir.join("examples/demo.rs"), "").unwrap();
        assert!(values(complete(&w("cargo"), "bu", &dir)).contains(&"build".to_string()));
        assert_eq!(values(complete(&w("cargo run --example"), "", &dir)), vec!["demo"]);
        assert!(complete(&w("cargo build"), "", &dir).is_empty());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn user_spec_walks_subcommands() {
        let spec: Spec = toml::from_str(
            r#"
flags = ["--verbose"]
[sub.start]
desc = "Khởi động"
flags = ["--force"]
args = ["web", { value = "worker", desc = "hàng đợi" }]
dynamic = "printf 'db\tcơ sở dữ liệu\ncache\n'"
[sub.stop]
[sub.start.sub.all]
"#,
        )
        .unwrap();
        let cwd = Path::new(".");
        assert_eq!(values(complete_spec(&spec, &w("svc"), "", cwd)), vec!["start", "stop"]);
        assert_eq!(values(complete_spec(&spec, &w("svc"), "--v", cwd)), vec!["--verbose"]);
        assert_eq!(values(complete_spec(&spec, &w("svc start"), "--", cwd)), vec!["--force"]);
        assert_eq!(values(complete_spec(&spec, &w("svc start"), "", cwd)), vec!["all", "web", "worker", "db", "cache"]);
        assert_eq!(values(complete_spec(&spec, &w("svc start"), "w", cwd)), vec!["web", "worker"]);
        // đã có 1 đối số → không gợi ý subcommand lồng nữa
        assert_eq!(values(complete_spec(&spec, &w("svc start web"), "a", cwd)), Vec::<String>::new());
    }

    #[test]
    fn kill_offers_signals() {
        let r = values(complete(&w("kill"), "-K", Path::new(".")));
        assert_eq!(r, vec!["-KILL"]);
    }
}

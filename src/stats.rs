//! `jak stats` — thống kê thói quen dùng shell từ lịch sử lệnh (đã có sẵn
//! thời điểm, thư mục, exit code, thời lượng của từng lệnh).

#[allow(unused_imports)]
use crate::{ceprint as eprint, ceprintln as eprintln, cprint as print, cprintln as println};
use anyhow::Result;
use chrono::{Local, TimeZone, Timelike};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use crate::histstore::Entry;
use crate::shell::Shell;

/// Tên lệnh của 1 dòng: bỏ `VAR=…` / `sudo`; `git` / `docker` / `cargo`… kèm subcommand.
pub fn command_key(cmd: &str) -> String {
    let mut words = cmd
        .split_whitespace()
        .skip_while(|w| (w.contains('=') && !w.starts_with('-')) || matches!(*w, "sudo" | "time" | "command" | "exec"));
    let Some(first) = words.next() else { return String::new() };
    const WITH_SUB: &[&str] = &["git", "docker", "podman", "cargo", "npm", "pnpm", "yarn", "kubectl", "systemctl", "jak", "apt", "brew"];
    if WITH_SUB.contains(&first) {
        // Cờ toàn cục có giá trị đi kèm (`git -C dir`, `kubectl -n ns`) không phải lệnh con.
        let mut skip_value = false;
        for w in words {
            if skip_value {
                skip_value = false;
            } else if matches!(w, "-C" | "-c" | "-n" | "--namespace" | "--context" | "--git-dir" | "--work-tree" | "--manifest-path") {
                skip_value = true;
            } else if !w.starts_with('-') {
                return format!("{} {}", first, w);
            }
        }
    }
    first.to_string()
}

fn bar(value: f64, max: f64, width: usize) -> String {
    let n = if max > 0.0 { ((value / max) * width as f64).round() as usize } else { 0 };
    "█".repeat(n.clamp(usize::from(value > 0.0), width))
}

fn human_ms(ms: u64) -> String {
    match ms / 1000 {
        0 => format!("{} ms", ms),
        s @ 1..=59 => format!("{} s", s),
        s @ 60..=3599 => format!("{}m {}s", s / 60, s % 60),
        s => format!("{}h {}m", s / 3600, (s % 3600) / 60),
    }
}

fn top<K: Clone + Ord>(map: &HashMap<K, f64>, n: usize) -> Vec<(K, f64)> {
    let mut v: Vec<(K, f64)> = map.iter().map(|(k, c)| (k.clone(), *c)).collect();
    v.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal).then(a.0.cmp(&b.0)));
    v.truncate(n);
    v
}

/// Lệnh dài gõ nhiều lần mà chưa có alias / bookmark → nên đặt tên.
pub fn alias_candidates(entries: &[Entry], known: &dyn Fn(&str) -> bool) -> Vec<(String, usize)> {
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for e in entries {
        let c = e.cmd.trim();
        if c.len() >= 18 && !c.contains('\n') && c.split_whitespace().count() >= 3 {
            *counts.entry(c).or_insert(0) += 1;
        }
    }
    let mut v: Vec<(String, usize)> =
        counts.into_iter().filter(|(c, n)| *n >= 5 && !known(c)).map(|(c, n)| (c.to_string(), n)).collect();
    v.sort_by(|a, b| (b.1 * b.0.len()).cmp(&(a.1 * a.0.len())).then(a.0.cmp(&b.0)));
    v.truncate(5);
    v
}

pub fn run(shell: &Rc<RefCell<Shell>>, args: &[&str]) -> Result<i32> {
    if matches!(args.first(), Some(&"help" | &"-h" | &"--help")) {
        println!("\x1b[1mjak stats\x1b[0m — thống kê thói quen từ lịch sử lệnh\n");
        println!("  jak stats           toàn bộ lịch sử");
        println!("  jak stats 7         7 ngày gần nhất");
        println!("  jak stats --here    chỉ lệnh chạy ở thư mục hiện tại");
        return Ok(0);
    }
    let sh = shell.borrow();
    let here = args.contains(&"--here");
    let days: Option<i64> = args.iter().find_map(|a| a.parse().ok());
    let now = chrono::Utc::now().timestamp();
    let cwd = sh.cwd.display().to_string();
    let entries: Vec<Entry> = sh
        .history
        .iter()
        .filter(|e| !here || e.cwd == cwd)
        .filter(|e| days.map_or(true, |d| e.ts > 0 && now - e.ts <= d * 86_400))
        .cloned()
        .collect();
    if entries.is_empty() {
        println!("Chưa có lịch sử lệnh nào trong phạm vi này.");
        return Ok(0);
    }

    let (b, d, r, c, y, red) =
        if crate::term::color_on() { ("\x1b[1m", "\x1b[2m", "\x1b[0m", "\x1b[36m", "\x1b[33m", "\x1b[31m") } else { ("", "", "", "", "", "") };

    let total = entries.len();
    let finished: Vec<&Entry> = entries.iter().filter(|e| e.code.is_some()).collect();
    let failed = finished.iter().filter(|e| e.code != Some(0)).count();
    let total_ms: u64 = entries.iter().filter_map(|e| e.ms).sum();
    let scope = match (days, here) {
        (Some(n), true) => format!("{} ngày gần nhất · thư mục này", n),
        (Some(n), false) => format!("{} ngày gần nhất", n),
        (None, true) => "thư mục này".into(),
        (None, false) => "toàn bộ lịch sử".into(),
    };
    println!("{b}📊 Thống kê lệnh{r} {d}({scope}){r}\n");
    print!("  {b}{total}{r} lệnh");
    if !finished.is_empty() {
        print!(" · {b}{:.1}%{r} thành công", 100.0 * (finished.len() - failed) as f64 / finished.len() as f64);
    }
    if total_ms > 0 {
        print!(" · tổng thời gian chạy {b}{}{r}", human_ms(total_ms));
    }
    println!("\n");

    // Lệnh dùng nhiều nhất.
    let mut by_cmd: HashMap<String, f64> = HashMap::new();
    let mut fails: HashMap<String, f64> = HashMap::new();
    let mut time_by_cmd: HashMap<String, f64> = HashMap::new();
    for e in &entries {
        let key = command_key(&e.cmd);
        if key.is_empty() {
            continue;
        }
        *by_cmd.entry(key.clone()).or_insert(0.0) += 1.0;
        if e.code.is_some_and(|c| c != 0 && c != 130) {
            *fails.entry(key.clone()).or_insert(0.0) += 1.0;
        }
        if let Some(ms) = e.ms {
            *time_by_cmd.entry(key).or_insert(0.0) += ms as f64;
        }
    }
    println!("{b}Dùng nhiều nhất{r}");
    let most = top(&by_cmd, 10);
    let max = most.first().map_or(0.0, |m| m.1);
    for (name, n) in &most {
        println!("  {c}{:<22}{r} {:>5}  {d}{}{r}", name, *n as u64, bar(*n, max, 24));
    }

    // Hay lỗi: ít nhất 3 lần lỗi, xếp theo tỉ lệ.
    let mut flaky: Vec<(String, f64, f64)> = fails
        .iter()
        .filter(|(_, f)| **f >= 3.0)
        .map(|(k, f)| (k.clone(), *f, *f / by_cmd.get(k).copied().unwrap_or(1.0)))
        .collect();
    flaky.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap_or(std::cmp::Ordering::Equal).then(a.0.cmp(&b.0)));
    if !flaky.is_empty() {
        println!("\n{b}Hay lỗi nhất{r}");
        for (name, f, rate) in flaky.iter().take(5) {
            println!("  {c}{:<22}{r} {red}{:>3.0}%{r}  {d}{} lần lỗi{r}", name, rate * 100.0, *f as u64);
        }
    }

    let slow = top(&time_by_cmd, 5);
    if slow.first().is_some_and(|s| s.1 >= 1000.0) {
        println!("\n{b}Tốn thời gian nhất{r}");
        for (name, ms) in slow.iter().filter(|s| s.1 >= 1000.0) {
            println!("  {c}{:<22}{r} {:>9}", name, human_ms(*ms as u64));
        }
    }

    if !here {
        let mut by_dir: HashMap<String, f64> = HashMap::new();
        for e in entries.iter().filter(|e| !e.cwd.is_empty()) {
            *by_dir.entry(e.cwd.clone()).or_insert(0.0) += 1.0;
        }
        let dirs = top(&by_dir, 5);
        if !dirs.is_empty() {
            println!("\n{b}Thư mục làm việc nhiều nhất{r}");
            for (dir, n) in &dirs {
                println!("  {:>5}  {}", *n as u64, crate::prompt::shorten_cwd(dir));
            }
        }
    }

    // Phân bố theo giờ trong ngày.
    let mut hours = [0u32; 24];
    for e in entries.iter().filter(|e| e.ts > 0) {
        if let Some(t) = Local.timestamp_opt(e.ts, 0).single() {
            hours[t.hour() as usize] += 1;
        }
    }
    let peak = hours.iter().copied().max().unwrap_or(0);
    if peak > 0 {
        const LEVELS: [char; 8] = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
        let spark: String =
            hours.iter().map(|&h| if h == 0 { ' ' } else { LEVELS[((h as usize * 7) / peak as usize).min(7)] }).collect();
        let busiest = hours.iter().enumerate().max_by_key(|(_, h)| **h).map_or(0, |(i, _)| i);
        println!("\n{b}Theo giờ{r} {d}(0h → 23h, bận nhất: {busiest}h){r}\n  {c}{spark}{r}\n  {d}0     6     12    18    {r}");
    }

    let known = |cmd: &str| sh.aliases.values().any(|v| v == cmd) || crate::bookmark::list_all().iter().any(|(_, v)| v == cmd);
    let suggestions = alias_candidates(&entries, &known);
    if !suggestions.is_empty() {
        println!("\n{y}💡 Gõ nhiều nhưng chưa có tên ngắn{r} {d}— thử `bookmark <tên> <lệnh>` hoặc `abbr <tên> <lệnh>`{r}");
        for (cmd, n) in &suggestions {
            let shown: String = cmd.chars().take(70).collect();
            println!("  {d}{:>4}×{r}  {}", n, shown);
        }
    }
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn e(cmd: &str) -> Entry {
        Entry { cmd: cmd.into(), ts: 1, cwd: "/".into(), code: Some(0), ms: Some(5), sid: 1 }
    }

    #[test]
    fn keys_keep_subcommands() {
        assert_eq!(command_key("git -C /x push origin main"), "git push");
        assert_eq!(command_key("FOO=1 sudo docker run -it x"), "docker run");
        assert_eq!(command_key("ls -la"), "ls");
        assert_eq!(command_key("git"), "git");
        assert_eq!(command_key("  "), "");
    }

    #[test]
    fn suggests_repeated_long_commands() {
        let long = "docker compose -f dev.yml up -d";
        let mut entries: Vec<Entry> = (0..6).map(|_| e(long)).collect();
        entries.extend((0..9).map(|_| e("ls -la")));
        entries.extend((0..2).map(|_| e("kubectl get pods --all-namespaces")));
        let got = alias_candidates(&entries, &|_| false);
        assert_eq!(got, vec![(long.to_string(), 6)]);
        assert!(alias_candidates(&entries, &|c| c == long).is_empty());
    }

    #[test]
    fn bars_scale() {
        assert_eq!(bar(10.0, 10.0, 4), "████");
        assert_eq!(bar(1.0, 100.0, 4), "█");
        assert_eq!(bar(0.0, 10.0, 4), "");
    }
}

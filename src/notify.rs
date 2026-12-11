//! Báo khi lệnh chạy lâu vừa xong (`[ui] notify_after_secs`): thông báo
//! desktop (`notify-send` trên Linux, `osascript` trên macOS) + chuông terminal.

#[allow(unused_imports)]
use crate::{ceprint as eprint, ceprintln as eprintln, cprint as print, cprintln as println};
use std::process::{Command, Stdio};

use crate::shell::Shell;

/// Trình tương tác / chạy mãi — thời gian dài là do người dùng, không cần báo.
const INTERACTIVE: &[&str] = &[
    "vim", "nvim", "vi", "nano", "emacs", "micro", "hx", "helix", "code", "less", "more", "man", "top", "htop", "btop",
    "watch", "ssh", "mosh", "telnet", "tmux", "screen", "zellij", "bash", "zsh", "fish", "sh", "jaksh", "python",
    "python3", "ipython", "node", "irb", "psql", "mysql", "sqlite3", "redis-cli", "mongosh", "gdb", "lldb", "fzf",
    "tig", "lazygit", "ranger", "nnn", "mc", "tail", "journalctl", "fg", "claude",
];

/// Tên lệnh đầu tiên của dòng (bỏ `VAR=…`, `sudo`, đường dẫn).
fn command_name(line: &str) -> String {
    line.split_whitespace()
        .find(|w| !(w.contains('=') && !w.starts_with('-')) && !matches!(*w, "sudo" | "time" | "exec" | "command" | "nohup"))
        .map(|w| w.rsplit('/').next().unwrap_or(w).to_string())
        .unwrap_or_default()
}

/// Có nên báo cho lệnh này không.
pub fn should_notify(shell: &Shell, line: &str, secs: u64, code: i32) -> bool {
    let after = shell.ui.notify_after_secs;
    if after == 0 || secs < after || code == 130 || code == 148 {
        return false;
    }
    let name = command_name(line);
    !INTERACTIVE.contains(&name.as_str()) && !shell.ui.notify_ignore.iter().any(|n| *n == name)
}

fn human(secs: u64) -> String {
    match secs {
        0..=59 => format!("{}s", secs),
        60..=3599 => format!("{}m {}s", secs / 60, secs % 60),
        _ => format!("{}h {}m", secs / 3600, (secs % 3600) / 60),
    }
}

/// Gửi thông báo (không chặn, lỗi bỏ qua êm).
pub fn send(line: &str, secs: u64, code: i32) {
    let title = if code == 0 { format!("✓ Xong sau {}", human(secs)) } else { format!("✗ Lỗi (exit {}) sau {}", code, human(secs)) };
    let body: String = line.lines().next().unwrap_or("").chars().take(120).collect();
    // Chuông: terminal thường đánh dấu tab / nháy biểu tượng khi không được focus.
    eprint!("\x07");
    let mut cmd = if cfg!(target_os = "macos") {
        let esc = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
        let mut c = Command::new("osascript");
        c.args(["-e", &format!("display notification \"{}\" with title \"JakShell\" subtitle \"{}\"", esc(&body), esc(&title))]);
        c
    } else {
        let mut c = Command::new("notify-send");
        c.args(["--app-name=JakShell", "--", &title, &body]);
        c
    };
    if let Ok(mut child) = cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn() {
        // Thu dọn ở luồng riêng để không để lại zombie, không làm chậm prompt.
        std::thread::spawn(move || {
            let _ = child.wait();
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_command_name() {
        assert_eq!(command_name("FOO=1 sudo /usr/bin/make -j8"), "make");
        assert_eq!(command_name("cargo build"), "cargo");
        assert_eq!(command_name(""), "");
    }

    #[test]
    fn notifies_only_long_non_interactive() {
        let mut sh = Shell::new().unwrap();
        sh.ui.notify_after_secs = 30;
        assert!(should_notify(&sh, "cargo build", 45, 0));
        assert!(should_notify(&sh, "make test", 45, 2));
        assert!(!should_notify(&sh, "cargo build", 5, 0));
        assert!(!should_notify(&sh, "vim file", 300, 0));
        assert!(!should_notify(&sh, "sudo ssh host", 300, 0));
        assert!(!should_notify(&sh, "sleep 100", 60, 130)); // Ctrl-C
        sh.ui.notify_ignore = vec!["cargo".into()];
        assert!(!should_notify(&sh, "cargo build", 45, 0));
        sh.ui.notify_after_secs = 0;
        assert!(!should_notify(&sh, "make", 999, 0));
    }

    #[test]
    fn human_durations() {
        assert_eq!(human(45), "45s");
        assert_eq!(human(135), "2m 15s");
        assert_eq!(human(3720), "1h 2m");
    }
}

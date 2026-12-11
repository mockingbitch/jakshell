use anyhow::Result;
use serde::Deserialize;
use std::cell::RefCell;
use std::rc::Rc;

#[allow(unused_imports)]
use crate::{ceprint as eprint, ceprintln as eprintln, cprint as print, cprintln as println};
use crate::shell::Shell;

#[derive(Debug, Default, Deserialize)]
struct RcConfig {
    #[serde(default)]
    prompt: Option<String>,
    #[serde(default)]
    theme: Option<crate::theme::Theme>,
    #[serde(default)]
    timing: Option<crate::shell::TimingConfig>,
    #[serde(default)]
    greeting: Option<crate::shell::GreetingConfig>,
    #[serde(default)]
    ui: Option<crate::shell::UiConfig>,
    #[serde(default)]
    history: Option<crate::shell::HistoryConfig>,
    #[serde(default)]
    update: Option<crate::shell::UpdateConfig>,
    #[serde(default)]
    news: Option<crate::shell::NewsConfig>,
    #[serde(default)]
    rprompt: Option<String>,
    #[serde(default)]
    transient: Option<String>,
    #[serde(default)]
    ai: Option<crate::shell::AiConfig>,
    #[serde(default)]
    autoenv: Option<crate::shell::AutoenvConfig>,
    #[serde(default)]
    abbr: std::collections::BTreeMap<String, String>,
    #[serde(default)]
    aliases: std::collections::HashMap<String, String>,
    #[serde(default)]
    env: std::collections::HashMap<String, String>,
}

/// jaksh đang chạy làm login shell? (`argv[0]` bắt đầu bằng `-` — kiểu getty /
/// sshd / su -l — hoặc có `-l` / `--login` trước lệnh / script.)
pub fn is_login_shell() -> bool {
    let mut args = std::env::args();
    if args.next().is_some_and(|a0| a0.starts_with('-')) {
        return true;
    }
    for a in expand_short_flags(&args.collect::<Vec<_>>()) {
        match a.as_str() {
            "-l" | "--login" => return true,
            // Hết phần cờ của jaksh.
            "-c" | "--" => return false,
            other if !other.starts_with('-') => return false,
            _ => {}
        }
    }
    false
}

/// Tách cụm cờ ngắn như bash: `-lic cmd` → `-l -i -c cmd` (VSCode / Claude Code
/// gọi `$SHELL -lic '…'` để lấy PATH). Chỉ tách phần cờ đứng đầu, gồm toàn ký tự
/// `l` `i` `c`; từ sau `-c` / `--` / tham số đầu tiên trở đi giữ nguyên.
pub fn expand_short_flags(args: &[String]) -> Vec<String> {
    let mut out = Vec::with_capacity(args.len());
    let mut iter = args.iter();
    while let Some(a) = iter.next() {
        let cluster = a
            .strip_prefix('-')
            .filter(|s| s.len() > 1 && s.chars().all(|c| "lic".contains(c)));
        match cluster {
            // `-c` luôn đặt cuối để `-ci cmd` vẫn hiểu `cmd` là lệnh.
            Some(flags) => {
                out.extend(flags.chars().filter(|&c| c != 'c').map(|c| format!("-{c}")));
                if flags.contains('c') {
                    out.push("-c".into());
                }
            }
            None => out.push(a.clone()),
        }
        if out.last().is_some_and(|l| l == "-c" || l == "--" || !l.starts_with('-')) {
            break;
        }
    }
    out.extend(iter.cloned());
    out
}

/// Login shell: đọc `/etc/profile` rồi `~/.jaksh_profile` (nếu có) hoặc
/// `~/.profile` — như bash. Nhờ đó PATH do rustup / nvm / ~/.local/bin… thêm
/// vào `~/.profile` có hiệu lực cho cả phiên đăng nhập khi jaksh là shell mặc định.
fn load_login_profile(shell: &Rc<RefCell<Shell>>) {
    let home = shell.borrow().get_var("HOME").unwrap_or_default();
    let user_profile = [".jaksh_profile", ".profile"]
        .iter()
        .map(|f| std::path::Path::new(&home).join(f))
        .find(|p| p.is_file());
    let files = std::iter::once(std::path::PathBuf::from("/etc/profile")).chain(user_profile);
    for path in files.filter(|p| p.is_file()) {
        match std::fs::read_to_string(&path) {
            // Khối lỗi được bỏ qua (như .jakshrc) — profile hỏng không chặn đăng nhập.
            Ok(content) => {
                if let Err(e) = run_rc(shell, &content) {
                    eprintln!("jaksh: {}: {}", path.display(), e);
                }
            }
            Err(e) => eprintln!("jaksh: {}: {}", path.display(), e),
        }
    }
}

pub fn load(shell: &Rc<RefCell<Shell>>) -> Result<()> {
    let r = load_inner(shell);
    crate::term::refresh_color(&shell.borrow());
    r
}

fn load_inner(shell: &Rc<RefCell<Shell>>) -> Result<()> {
    if is_login_shell() {
        load_login_profile(shell);
    }
    let toml_path = shell.borrow().rc_toml_path();
    if toml_path.exists() {
        let content = std::fs::read_to_string(&toml_path)?;
        let cfg: RcConfig = toml::from_str(&content)?;
        apply_toml(shell, cfg);
    }

    let script_path = shell.borrow().rc_script_path();
    if script_path.exists() {
        let content = std::fs::read_to_string(&script_path)?;
        run_rc(shell, &content)?;
    }

    // Theme (`jak theme`) và ngôn ngữ (`jak lang`) đã lưu được áp CUỐI cùng.
    apply_saved_choices(shell);
    Ok(())
}

/// Áp `~/.jakshrc.toml` đã parse. Mục nào không có trong file → giá trị mặc
/// định (để `jak reload` sau khi xoá một mục thì mục đó trở về mặc định).
/// alias / abbr / env chỉ được thêm hoặc ghi đè, không xoá.
fn apply_toml(shell: &Rc<RefCell<Shell>>, cfg: RcConfig) {
    {
        let mut sh = shell.borrow_mut();
        sh.prompt_template = cfg.prompt.unwrap_or_else(crate::shell::default_prompt_template);
        sh.theme = cfg.theme.unwrap_or_default();
        sh.timing = cfg.timing.unwrap_or_default();
        sh.greeting = cfg.greeting.unwrap_or_default();
        sh.ui = cfg.ui.unwrap_or_default();
        sh.history_cfg = cfg.history.unwrap_or_default();
        sh.update = cfg.update.unwrap_or_default();
        sh.news = cfg.news.unwrap_or_default();
        sh.rprompt_template = cfg.rprompt.unwrap_or_default();
        sh.transient_template = cfg.transient.unwrap_or_else(|| "{arrow} ".into());
        sh.ai = cfg.ai.unwrap_or_default();
        sh.autoenv = cfg.autoenv.unwrap_or_default();
        sh.abbrs.extend(cfg.abbr);
        for (k, v) in cfg.aliases {
            sh.aliases.insert(k, v);
        }
    }
    for (k, v) in cfg.env {
        // Mục [env] là biến môi trường → export cho lệnh con.
        if let Err(e) = shell.borrow_mut().export_var(&k, Some(&v)) {
            eprintln!("jaksh: [env] {e}");
        }
    }
}

/// Theme lưu bằng `jak theme <tên>` và ngôn ngữ `jak lang` thắng file cấu hình.
fn apply_saved_choices(shell: &Rc<RefCell<Shell>>) {
    if let Some(name) = crate::jak::saved_theme_name() {
        if let Some(t) = crate::theme::by_name(&name) {
            shell.borrow_mut().theme = t;
        }
    }
    crate::i18n::load_from_disk();
}

fn tilde(path: &std::path::Path) -> String {
    let p = path.display().to_string();
    match dirs::home_dir().map(|h| h.display().to_string()) {
        Some(h) if p.starts_with(&h) => format!("~{}", &p[h.len()..]),
        _ => p,
    }
}

/// `jak reload`: đọc lại `~/.jakshrc.toml` trong phiên đang chạy. File lỗi →
/// báo lỗi và giữ nguyên cấu hình đang dùng. `~/.jakshrc` (script) không chạy lại.
pub fn reload(shell: &Rc<RefCell<Shell>>) -> i32 {
    let (toml_path, script_path) = {
        let sh = shell.borrow();
        (sh.rc_toml_path(), sh.rc_script_path())
    };
    let f = tilde(&toml_path);
    let cfg = if toml_path.exists() {
        let parsed = std::fs::read_to_string(&toml_path)
            .map_err(anyhow::Error::from)
            .and_then(|c| toml::from_str::<RcConfig>(&c).map_err(anyhow::Error::from));
        match parsed {
            Ok(cfg) => Some(cfg),
            Err(e) => {
                eprintln!("\x1b[31m{}\x1b[0m", crate::i18n::t("reload.error").replace("{F}", &f));
                eprintln!("{}", e.to_string().trim_end());
                return 1;
            }
        }
    } else {
        None
    };
    let found = cfg.is_some();
    apply_toml(shell, cfg.unwrap_or_default());
    apply_saved_choices(shell);
    crate::term::refresh_color(&shell.borrow());
    if found {
        println!("\x1b[32m{}\x1b[0m", crate::i18n::t("reload.done").replace("{F}", &f));
    } else {
        println!("{}", crate::i18n::t("reload.missing").replace("{F}", &f));
    }
    if script_path.exists() {
        println!("\x1b[2m{}\x1b[0m", crate::i18n::t("reload.script_note").replace("{F}", &tilde(&script_path)));
    }
    0
}

/// Chạy nội dung script (`source`, file script, stdin). Lỗi cú pháp: chạy các
/// khối lệnh hợp lệ TRƯỚC chỗ lỗi rồi dừng với exit 2 — như bash (chạy tiếp
/// phần sau có thể nguy hiểm, vd `if` bảo vệ `rm` bị hỏng).
pub fn run_script(shell: &Rc<RefCell<Shell>>, content: &str) -> Result<i32> {
    run_source(shell, content, false)
}

/// `.jakshrc`: khối lỗi được bỏ qua, các khối sau vẫn chạy — 1 dòng sai không
/// làm mất cả cấu hình.
fn run_rc(shell: &Rc<RefCell<Shell>>, content: &str) -> Result<i32> {
    run_source(shell, content, true)
}

fn run_source(shell: &Rc<RefCell<Shell>>, content: &str, tolerant: bool) -> Result<i32> {
    let content = crate::check::blank_shebang(content);
    // Đường nhanh: cả file hợp lệ → parse 1 lượt.
    // Số dòng tính từ đầu file này; xong thì trả lại gốc của nơi gọi.
    let saved_base = crate::lexer::set_line_base(0);
    let saved_line = shell.borrow().lineno;
    let r = run_source_inner(shell, &content, tolerant);
    crate::lexer::set_line_base(saved_base);
    shell.borrow_mut().lineno = saved_line;
    r
}

fn run_source_inner(shell: &Rc<RefCell<Shell>>, content: &str, tolerant: bool) -> Result<i32> {
    if let Ok(ast) = crate::lexer::tokenize(content).and_then(|t| crate::parser::parse(&t)) {
        return crate::executor::execute(shell, &ast);
    }
    let mut code = 0;
    for block in crate::check::blocks(content) {
        match block {
            crate::check::Block::Code(line, text) => {
                crate::lexer::set_line_base(line as u32 - 1);
                let ast = crate::lexer::tokenize(&text).and_then(|t| crate::parser::parse(&t))?;
                code = crate::executor::execute(shell, &ast)?;
                if shell.borrow().flow != crate::shell::Flow::Normal {
                    break;
                }
            }
            crate::check::Block::Error(line, msg) => {
                eprintln!("jaksh: dòng {}: lỗi cú pháp: {}", line, msg);
                if !tolerant {
                    return Ok(2);
                }
                code = 2;
            }
        }
    }
    Ok(code)
}

#[cfg(test)]
mod tests {
    use super::expand_short_flags;

    fn expand(args: &[&str]) -> Vec<String> {
        expand_short_flags(&args.iter().map(|s| s.to_string()).collect::<Vec<_>>())
    }

    #[test]
    fn splits_flag_clusters() {
        assert_eq!(expand(&["-lic", "echo -li"]), ["-l", "-i", "-c", "echo -li"]);
        assert_eq!(expand(&["-ci", "cmd"]), ["-i", "-c", "cmd"]);
        assert_eq!(expand(&["-l", "-ic", "cmd"]), ["-l", "-i", "-c", "cmd"]);
    }

    #[test]
    fn leaves_other_args_alone() {
        assert_eq!(expand(&["--login", "-V"]), ["--login", "-V"]);
        assert_eq!(expand(&["script.sh", "-lic"]), ["script.sh", "-lic"]);
        assert_eq!(expand(&["-c", "x", "-li"]), ["-c", "x", "-li"]);
        assert_eq!(expand(&["-lx"]), ["-lx"]);
    }
}

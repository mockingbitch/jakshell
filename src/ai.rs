//! `jak ask` / `jak fix` — trợ lý AI trong shell.
//!
//!   - `jak ask "<mô tả>"`: mô tả bằng lời → 1 lệnh shell + giải thích; hỏi
//!     trước khi chạy, có thể đặt lên prompt để sửa.
//!   - `jak fix`: giải thích vì sao lệnh vừa chạy bị lỗi và đề xuất lệnh sửa.
//!
//! Gọi `POST /v1/messages` qua `curl` (như `jak news`) với structured output
//! (JSON schema). API key do người dùng cung cấp: env `ANTHROPIC_API_KEY`
//! (ưu tiên) → `[ai] api_key` → `[news] api_key`. Không có key → báo cách bật,
//! không bao giờ tự gọi mạng khi người dùng không yêu cầu.

#[allow(unused_imports)]
use crate::{ceprint as eprint, ceprintln as eprintln, cprint as print, cprintln as println};
use anyhow::Result;
use serde_json::{json, Value};
use std::cell::RefCell;
use std::io::Write;
use std::process::{Command, Stdio};
use std::rc::Rc;

use crate::i18n::t;
use crate::shell::Shell;

const ANTHROPIC_URL: &str = "https://api.anthropic.com/v1/messages";
const ANTHROPIC_VERSION: &str = "2023-06-01";
/// Bật tự chuyển model khi bộ lọc an toàn từ chối (chỉ các model hỗ trợ).
const FALLBACK_BETA: &str = "server-side-fallback-2026-07-01";
/// Phần cuối output lỗi gửi cho AI (byte).
const OUTPUT_TAIL: usize = 4000;
/// Chạy lại lệnh lỗi để lấy thông báo: tối đa bấy nhiêu giây.
const RERUN_TIMEOUT_SECS: u64 = 20;

const SYSTEM_PROMPT: &str = "Bạn là trợ lý dòng lệnh nằm trong JakShell — một shell tương thích bash chạy trên macOS và Linux. \
Người dùng phần lớn không chuyên, nên lời giải thích cần ngắn, rõ, không biệt ngữ thừa.\n\n\
Nhiệm vụ: đưa ra ĐÚNG MỘT dòng lệnh shell làm được việc người dùng cần trên hệ điều hành của họ \
(thông tin hệ thống nằm trong tin nhắn). Dùng công cụ phổ biến có sẵn; nối nhiều bước bằng `&&` hoặc pipe khi cần. \
Lệnh phải chạy được ngay: không dùng chỗ giữ chỗ kiểu <tên_file> trừ khi thật sự thiếu thông tin — khi đó \
nói rõ trong phần giải thích cần thay gì.\n\n\
Trường `risk`: `safe` cho lệnh chỉ đọc; `caution` cho lệnh sửa / ghi file, cài đặt hoặc cần sudo; \
`danger` cho lệnh xoá dữ liệu, ghi đè khó hoàn tác hoặc ảnh hưởng cả hệ thống. Người dùng sẽ được hỏi \
xác nhận dựa trên trường này nên hãy đánh giá trung thực.\n\n\
Nếu không có lệnh nào phù hợp (câu hỏi không liên quan dòng lệnh, hoặc lệnh ban đầu vốn không sai), \
để `command` rỗng và trả lời ngắn trong `explanation`. Trả lời bằng ngôn ngữ người dùng đang viết.";

/// Kết quả AI trả về.
#[derive(Debug, Clone, PartialEq)]
pub struct Suggestion {
    pub command: String,
    pub explanation: String,
    pub risk: String,
}

fn schema() -> Value {
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["command", "explanation", "risk"],
        "properties": {
            "command": {"type": "string"},
            "explanation": {"type": "string"},
            "risk": {"type": "string", "enum": ["safe", "caution", "danger"]}
        }
    })
}

fn api_key(shell: &Shell) -> Option<String> {
    let env = std::env::var("ANTHROPIC_API_KEY").unwrap_or_default();
    [env.as_str(), shell.ai.api_key.as_str(), shell.news.api_key.as_str()]
        .iter()
        .map(|k| k.trim())
        .find(|k| !k.is_empty())
        .map(str::to_string)
}

/// Model có tham số `fallbacks` phía máy chủ.
fn supports_fallbacks(model: &str) -> bool {
    ["claude-opus-5", "claude-fable-5", "claude-mythos-5", "claude-sonnet-5-5"].iter().any(|p| model.starts_with(p))
}

/// Model nhận `output_config.effort`.
fn supports_effort(model: &str) -> bool {
    !(model.contains("haiku-4") || model.contains("sonnet-4-5") || model.contains("-3-"))
}

fn request_body(model: &str, effort: &str, user: &str) -> Value {
    let mut output_config = json!({"format": {"type": "json_schema", "schema": schema()}});
    if supports_effort(model) && !effort.is_empty() {
        output_config["effort"] = json!(effort);
    }
    let mut body = json!({
        "model": model,
        "max_tokens": 16000,
        "system": SYSTEM_PROMPT,
        "output_config": output_config,
        "messages": [{"role": "user", "content": user}]
    });
    if supports_fallbacks(model) {
        body["fallbacks"] = json!("default");
    }
    body
}

/// Parse phản hồi Messages API → gợi ý, hoặc thông báo lỗi cho người dùng.
fn parse_response(resp: &str) -> std::result::Result<Suggestion, String> {
    let v: Value = serde_json::from_str(resp).map_err(|_| "phản hồi không phải JSON".to_string())?;
    if let Some(err) = v.get("error") {
        let msg = err.get("message").and_then(|m| m.as_str()).unwrap_or("lỗi không rõ");
        return Err(format!("Claude API: {}", msg));
    }
    match v.get("stop_reason").and_then(|s| s.as_str()) {
        Some("refusal") => return Err("AI từ chối yêu cầu này.".into()),
        Some("max_tokens") => return Err("câu trả lời bị cắt (max_tokens) — thử mô tả ngắn gọn hơn.".into()),
        _ => {}
    }
    let text = v
        .get("content")
        .and_then(|c| c.as_array())
        .and_then(|blocks| {
            blocks.iter().find(|b| b.get("type").and_then(|t| t.as_str()) == Some("text")).and_then(|b| b.get("text"))
        })
        .and_then(|t| t.as_str())
        .ok_or_else(|| "phản hồi thiếu nội dung".to_string())?;
    let parsed: Value = serde_json::from_str(text).map_err(|_| "AI trả về sai định dạng".to_string())?;
    let field = |k: &str| parsed.get(k).and_then(|x| x.as_str()).unwrap_or("").trim().to_string();
    Ok(Suggestion { command: field("command"), explanation: field("explanation"), risk: field("risk") })
}

fn curl_post(key: &str, body: &str, fallbacks: bool) -> Option<String> {
    let mut cmd = Command::new("curl");
    cmd.args(["-s", "--max-time", "120", ANTHROPIC_URL])
        .args(["-H", "content-type: application/json"])
        .args(["-H", &format!("x-api-key: {}", key)])
        .args(["-H", &format!("anthropic-version: {}", ANTHROPIC_VERSION)]);
    if fallbacks {
        cmd.args(["-H", &format!("anthropic-beta: {}", FALLBACK_BETA)]);
    }
    let mut child = cmd.args(["-d", "@-"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    {
        let mut si = child.stdin.take()?;
        si.write_all(body.as_bytes()).ok()?;
    }
    let out = child.wait_with_output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Bối cảnh hệ thống gửi kèm mỗi câu hỏi.
fn system_context(shell: &Shell) -> String {
    let os = if cfg!(target_os = "macos") { "macOS" } else { "Linux" };
    let mut ctx = format!("Hệ điều hành: {} ({})\nShell: jaksh (tương thích bash)\nThư mục hiện tại: {}\n", os, std::env::consts::ARCH, shell.cwd.display());
    if let Ok(text) = std::fs::read_to_string("/etc/os-release") {
        if let Some(name) = text.lines().find_map(|l| l.strip_prefix("PRETTY_NAME=")) {
            ctx.push_str(&format!("Bản phân phối: {}\n", name.trim_matches('"')));
        }
    }
    // Vài tên file ở thư mục hiện tại giúp AI đoán loại dự án (không gửi nội dung).
    if let Ok(rd) = std::fs::read_dir(&shell.cwd) {
        let mut names: Vec<String> =
            rd.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).filter(|n| !n.starts_with('.')).collect();
        names.sort();
        names.truncate(40);
        if !names.is_empty() {
            ctx.push_str(&format!("File trong thư mục: {}\n", names.join(", ")));
        }
    }
    ctx
}

fn query(shell: &Rc<RefCell<Shell>>, user: &str) -> std::result::Result<Suggestion, String> {
    let (key, model, effort) = {
        let sh = shell.borrow();
        (api_key(&sh), sh.ai.model.clone(), sh.ai.effort.clone())
    };
    let Some(key) = key else {
        return Err(t("ai.no_key").into());
    };
    if which::which("curl").is_err() {
        return Err(t("ai.no_curl").into());
    }
    eprint!("\x1b[2m🤖 đang hỏi {}…\x1b[0m", model);
    let _ = std::io::stderr().flush();
    let resp = curl_post(&key, &request_body(&model, &effort, user).to_string(), supports_fallbacks(&model));
    eprint!("\r\x1b[K");
    let resp = resp.ok_or_else(|| "không gọi được Claude API (mạng / hết thời gian chờ).".to_string())?;
    parse_response(&resp)
}

/// Kiểm tra trước khi làm gì khác (chạy lại lệnh, hỏi người dùng): có API key
/// và `curl`. Thiếu thì báo ngay — không bắt người dùng trả lời câu hỏi vô ích.
fn preflight(shell: &Rc<RefCell<Shell>>) -> bool {
    let err = if api_key(&shell.borrow()).is_none() {
        Some(t("ai.no_key"))
    } else if which::which("curl").is_err() {
        Some(t("ai.no_curl"))
    } else {
        None
    };
    if let Some(e) = err {
        warn(e);
        return false;
    }
    true
}

fn warn(msg: &str) {
    eprintln!("\x1b[33m⚠ {}\x1b[0m", msg);
}

fn read_answer(prompt: &str) -> String {
    print!("{}", prompt);
    let _ = std::io::stdout().flush();
    let mut line = String::new();
    if std::io::stdin().read_line(&mut line).is_err() {
        return String::new();
    }
    line.trim().to_lowercase()
}

/// In gợi ý rồi hỏi: chạy / đặt lên prompt để sửa / bỏ.
fn present(shell: &Rc<RefCell<Shell>>, s: &Suggestion) -> Result<i32> {
    if !s.explanation.is_empty() {
        println!("\x1b[2m{}\x1b[0m", s.explanation);
    }
    if s.command.is_empty() {
        return Ok(0);
    }
    println!("\n  \x1b[1;36m{}\x1b[0m\n", s.command);
    let danger = crate::safety::danger(&s.command);
    let risky = s.risk == "danger" || danger.is_some();
    if let Some(reason) = &danger {
        println!("\x1b[1;31m⚠ Lệnh nguy hiểm: {}\x1b[0m", reason);
    } else if s.risk == "danger" {
        println!("\x1b[1;31m⚠ AI đánh giá lệnh này có thể mất dữ liệu — đọc kỹ trước khi chạy.\x1b[0m");
    } else if s.risk == "caution" {
        println!("\x1b[33m● Lệnh này thay đổi hệ thống / file.\x1b[0m");
    }
    // Không phải terminal (script, pipe) → chỉ in, không bao giờ tự chạy.
    if unsafe { libc::isatty(libc::STDIN_FILENO) } != 1 {
        return Ok(0);
    }
    let word = t("ai.confirm_word");
    let prompt = if risky { t("ai.prompt_risky").replace("{W}", word) } else { t("ai.prompt_safe").to_string() };
    let ans = read_answer(&format!("\x1b[1m{}\x1b[0m", prompt));
    // Lệnh nguy hiểm: phải gõ đúng từ xác nhận (`run` luôn được nhận, cùng từ
    // của ngôn ngữ đang chọn) — y / Enter không đủ.
    let run = if risky {
        ans == word || matches!(ans.as_str(), "run" | "chay" | "chạy")
    } else {
        matches!(ans.as_str(), "y" | "yes" | "c" | "co" | "có" | "run" | "chay" | "chạy")
    };
    if run {
        println!("\x1b[2m{} {}\x1b[0m", t("ai.running"), s.command);
        shell.borrow_mut().history_add_request.push(s.command.clone());
        let tokens = crate::lexer::tokenize(&s.command)?;
        let ast = crate::parser::parse(&tokens)?;
        return crate::executor::execute(shell, &ast);
    }
    if matches!(ans.as_str(), "e" | "edit" | "s" | "sua" | "sửa") {
        shell.borrow_mut().prefill_request = Some(s.command.clone());
        println!("\x1b[2m{}\x1b[0m", t("ai.prefilled"));
        return Ok(0);
    }
    if risky && matches!(ans.as_str(), "y" | "yes" | "c" | "co" | "có") {
        println!("\x1b[33m{}\x1b[0m", t("ai.cancelled_word").replace("{W}", word));
    } else {
        println!("\x1b[2m{}\x1b[0m", t("ai.cancelled"));
    }
    Ok(0)
}

fn disabled(shell: &Rc<RefCell<Shell>>) -> bool {
    if shell.borrow().ai.enabled {
        return false;
    }
    warn("AI đang tắt (`[ai] enabled = false` trong ~/.jakshrc.toml).");
    true
}

/// `jak ask <mô tả…>`
pub fn ask(shell: &Rc<RefCell<Shell>>, args: &[&str]) -> Result<i32> {
    if args.is_empty() || matches!(args[0], "help" | "-h" | "--help") {
        println!("\x1b[1mjak ask\x1b[0m — mô tả việc cần làm, AI đề xuất lệnh\n");
        println!("  jak ask \"tìm file log lớn hơn 100MB sửa trong tuần này\"");
        println!("  jak ask giải nén file backup.tar.gz vào thư mục out");
        println!("\n\x1b[2mLệnh luôn được in ra và hỏi trước khi chạy. Cần ANTHROPIC_API_KEY\n(hoặc `[ai] api_key`); model đặt ở `[ai] model`.\x1b[0m");
        return Ok(0);
    }
    if disabled(shell) || !preflight(shell) {
        return Ok(1);
    }
    let user = format!("{}\nViệc cần làm: {}", system_context(&shell.borrow()), args.join(" "));
    match query(shell, &user) {
        Ok(s) => present(shell, &s),
        Err(e) => {
            warn(&e);
            Ok(1)
        }
    }
}

/// Chạy lại lệnh lỗi (không tương tác, có giới hạn thời gian) để lấy output.
fn rerun(shell: &Shell, line: &str) -> Option<String> {
    let exe = std::env::current_exe().ok()?;
    let mut child = Command::new("sh")
        .arg("-c")
        .arg("exec \"$0\" -c \"$1\" 2>&1")
        .arg(&exe)
        .arg(line)
        .current_dir(&shell.cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let mut out = child.stdout.take()?;
    let reader = std::thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = std::io::Read::read_to_end(&mut out, &mut buf);
        buf
    });
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(RERUN_TIMEOUT_SECS);
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if std::time::Instant::now() >= deadline => {
                let _ = child.kill();
                let _ = child.wait();
                break;
            }
            Ok(None) => std::thread::sleep(std::time::Duration::from_millis(50)),
            Err(_) => break,
        }
    }
    let buf = reader.join().ok()?;
    Some(tail(&String::from_utf8_lossy(&buf), OUTPUT_TAIL))
}

/// `max` byte cuối của `s` (cắt ở ranh giới ký tự).
fn tail(s: &str, max: usize) -> String {
    if s.len() <= max {
        return s.to_string();
    }
    let mut start = s.len() - max;
    while !s.is_char_boundary(start) {
        start += 1;
    }
    format!("…{}", &s[start..])
}

/// `jak fix [--no-rerun]`
pub fn fix(shell: &Rc<RefCell<Shell>>, args: &[&str]) -> Result<i32> {
    if matches!(args.first(), Some(&"help" | &"-h" | &"--help")) {
        println!("\x1b[1mjak fix\x1b[0m — AI giải thích lỗi của lệnh vừa chạy và đề xuất lệnh sửa\n");
        println!("  jak fix              hỏi có chạy lại lệnh lỗi để lấy thông báo không (mặc định: không), rồi hỏi AI");
        println!("  jak fix --no-rerun   không chạy lại — chỉ gửi lệnh + mã thoát");
        println!("\n\x1b[2mThông báo lỗi chỉ được gửi đi khi bạn gõ `jak fix`. Lệnh chứa token /\nmật khẩu không được gửi.\x1b[0m");
        return Ok(0);
    }
    if disabled(shell) {
        return Ok(1);
    }
    let (line, code) = {
        let sh = shell.borrow();
        (sh.last_line.clone(), sh.last_line_status)
    };
    if line.trim().is_empty() || code == 0 {
        println!("Lệnh gần nhất không lỗi — không có gì để sửa.");
        return Ok(0);
    }
    if let Some(kind) = crate::history::secret_kind(&line) {
        warn(&format!("lệnh chứa {} — không gửi cho AI.", kind));
        return Ok(1);
    }
    if !preflight(shell) {
        return Ok(1);
    }
    println!("\x1b[2mLệnh lỗi (exit {}):\x1b[0m {}", code, line);

    let mut output = None;
    let interactive = unsafe { libc::isatty(libc::STDIN_FILENO) } == 1;
    if !args.contains(&"--no-rerun") && interactive {
        if let Some(reason) = crate::safety::danger(&line) {
            println!("\x1b[2mKhông chạy lại ({}).\x1b[0m", reason);
        } else {
            // Mặc định KHÔNG: chạy lại có thể có tác dụng phụ (push, gửi mail…).
            let ans = read_answer(t("ai.rerun_q"));
            if matches!(ans.as_str(), "y" | "yes" | "c" | "co" | "có") {
                output = rerun(&shell.borrow(), &line);
            }
        }
    }
    let mut user = format!("{}\nLệnh sau vừa chạy và bị lỗi (mã thoát {}):\n{}\n", system_context(&shell.borrow()), code, line);
    match output.as_deref().map(str::trim) {
        Some(o) if !o.is_empty() && crate::history::secret_kind(o).is_none() => {
            user.push_str(&format!("\nOutput khi chạy lại (phần cuối):\n{}\n", o))
        }
        Some(o) if !o.is_empty() => warn("output chứa token / mật khẩu — không gửi cho AI."),
        _ => {}
    }
    user.push_str("\nGiải thích ngắn gọn nguyên nhân và đưa ra lệnh đã sửa.");
    match query(shell, &user) {
        Ok(s) => present(shell, &s),
        Err(e) => {
            warn(&e);
            Ok(1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_structured_output() {
        let resp = json!({
            "stop_reason": "end_turn",
            "content": [
                {"type": "thinking", "thinking": ""},
                {"type": "text", "text": "{\"command\":\"ls -la\",\"explanation\":\"liệt kê\",\"risk\":\"safe\"}"}
            ]
        });
        let s = parse_response(&resp.to_string()).unwrap();
        assert_eq!(s, Suggestion { command: "ls -la".into(), explanation: "liệt kê".into(), risk: "safe".into() });
    }

    #[test]
    fn reports_api_errors_and_refusals() {
        let err = parse_response(r#"{"type":"error","error":{"type":"authentication_error","message":"invalid x-api-key"}}"#);
        assert!(err.unwrap_err().contains("invalid x-api-key"));
        let refusal = parse_response(r#"{"stop_reason":"refusal","content":[]}"#);
        assert!(refusal.unwrap_err().contains("từ chối"));
        assert!(parse_response("not json").is_err());
    }

    #[test]
    fn request_shape_follows_model() {
        let b = request_body("claude-opus-5-5", "low", "x");
        assert_eq!(b["fallbacks"], "default");
        assert_eq!(b["output_config"]["effort"], "low");
        assert_eq!(b["output_config"]["format"]["type"], "json_schema");
        assert!(b.get("thinking").is_none());
        let h = request_body("claude-haiku-4-5", "low", "x");
        assert!(h.get("fallbacks").is_none());
        assert!(h["output_config"].get("effort").is_none());
    }

    #[test]
    fn tail_is_char_safe() {
        let s = "ă".repeat(10);
        assert!(tail(&s, 5).starts_with('…'));
        assert_eq!(tail("abc", 10), "abc");
    }
}

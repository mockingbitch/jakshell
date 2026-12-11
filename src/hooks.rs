//! Hook của REPL — để `direnv`, prompt ngoài, công cụ theo dõi… gắn vào shell.
//!
//!   - `precmd`  : chạy trước mỗi prompt. Nguồn: `PROMPT_COMMAND` (chuỗi hoặc
//!     mảng, như bash), function `precmd`, các function trong mảng
//!     `precmd_functions` (như zsh).
//!   - `preexec` : chạy ngay trước khi thực thi 1 dòng lệnh, `$1` = dòng lệnh.
//!     Function `preexec` + mảng `preexec_functions`.
//!   - `chpwd`   : chạy khi thư mục hiện tại đổi. Function `chpwd` + mảng
//!     `chpwd_functions`.
//!
//! `$?` của lệnh người dùng được giữ nguyên qua mọi hook.

#[allow(unused_imports)]
use crate::{ceprint as eprint, ceprintln as eprintln, cprint as print, cprintln as println};
use std::cell::RefCell;
use std::rc::Rc;

use crate::shell::Shell;

/// Chạy đoạn lệnh `src`, lỗi chỉ báo — hook hỏng không được làm kẹt prompt.
fn run_source(shell: &Rc<RefCell<Shell>>, what: &str, src: &str) {
    match crate::lexer::tokenize(src).and_then(|t| crate::parser::parse(&t)) {
        Ok(prog) => {
            if let Err(e) = crate::executor::execute(shell, &prog) {
                eprintln!("jaksh: {}: {}", what, e);
            }
        }
        Err(e) => eprintln!("jaksh: {}: {}", what, e),
    }
}

/// Function `name` + các function trong mảng `<name>_functions`.
fn functions_for(shell: &Shell, name: &str) -> Vec<String> {
    let mut names = Vec::new();
    if shell.functions.contains_key(name) {
        names.push(name.to_string());
    }
    let array = format!("{}_functions", name);
    if shell.arrays.contains_key(&array) {
        for f in shell.array_values(&array) {
            if shell.functions.contains_key(&f) && !names.contains(&f) {
                names.push(f);
            }
        }
    }
    names
}

fn run_functions(shell: &Rc<RefCell<Shell>>, name: &str, args: &[String]) {
    let names = functions_for(&shell.borrow(), name);
    for f in names {
        if let Err(e) = crate::executor::call_function_by_name(shell, &f, args) {
            eprintln!("jaksh: {}: {}", f, e);
        }
    }
}

/// Giữ nguyên `$?` và trạng thái điều khiển luồng quanh hook.
fn guarded(shell: &Rc<RefCell<Shell>>, f: impl FnOnce()) {
    let status = shell.borrow().last_status();
    f();
    let mut sh = shell.borrow_mut();
    sh.flow = crate::shell::Flow::Normal;
    sh.set_last_status(status);
    drop(sh);
    crate::jobctl::take_interrupted();
}

fn has_any(shell: &Shell, name: &str) -> bool {
    shell.functions.contains_key(name) || shell.arrays.contains_key(&format!("{}_functions", name))
}

pub fn precmd(shell: &Rc<RefCell<Shell>>) {
    let commands: Vec<String> = {
        let sh = shell.borrow();
        if sh.arrays.contains_key("PROMPT_COMMAND") {
            sh.array_values("PROMPT_COMMAND")
        } else {
            sh.get_var("PROMPT_COMMAND").into_iter().collect()
        }
    };
    let commands: Vec<String> = commands.into_iter().filter(|c| !c.trim().is_empty()).collect();
    if commands.is_empty() && !has_any(&shell.borrow(), "precmd") {
        return;
    }
    guarded(shell, || {
        for c in &commands {
            run_source(shell, "PROMPT_COMMAND", c);
        }
        run_functions(shell, "precmd", &[]);
    });
}

pub fn preexec(shell: &Rc<RefCell<Shell>>, line: &str) {
    if !has_any(&shell.borrow(), "preexec") {
        return;
    }
    guarded(shell, || run_functions(shell, "preexec", &[line.to_string()]));
}

pub fn chpwd(shell: &Rc<RefCell<Shell>>) {
    if !has_any(&shell.borrow(), "chpwd") {
        return;
    }
    guarded(shell, || run_functions(shell, "chpwd", &[]));
}

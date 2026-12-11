# Bộ test tương thích bash

So sánh hành vi của `jaksh` với `bash`. Mọi kịch bản chạy với `HOME` tạm, nên không đụng tới `~/.config/jaksh` thật.

| File | Nội dung |
|---|---|
| `cases.py` + `run.py` | 255 đoạn lệnh (160 cơ bản + 55 script nâng cao + 20 trap / thư mục / hệ thống + 20 `select` / extglob / nameref / `coproc` / trap DEBUG-RETURN / `$LINENO`) chạy bằng `bash -c` và `jaksh -c`, so stdout + exit code |
| `signals.py` | Ctrl-C / Ctrl-Z / Ctrl-\ / `fg` / `bg` / `kill %N` / thoát khi còn job dừng, lái qua pty |
| `repl.py` | REPL: trap INT, Ctrl-X Ctrl-E, `fc -s`, `history -d`, Tab `$BIẾN`, `set -o vi`, `pushd` |
| `history.py` | Đợt 5: kho lịch sử (nhập `#V2`, `--long/--here/--failed`, 2 tab chia sẻ), Ctrl-R fuzzy, xác nhận lệnh nguy hiểm, tô màu |
| `features.py` | Tính năng tương tác: OSC 7/133, prompt phải, abbreviation, completion TOML, hook `precmd`/`preexec`/`chpwd`, `PROMPT_COMMAND`, `.jakenv` + `jak trust`, `z`, `jak stats`, `jak ask`/`jak fix` khi thiếu key |
| `nested.py` | jaksh chạy bên trong bash: trả terminal đúng khi thoát, `jaksh &` không tranh terminal |

```bash
cargo build
python3 tests/bash-compat/run.py target/debug/jaksh              # tóm tắt + diff case lỗi
python3 tests/bash-compat/run.py target/debug/jaksh --only if-basic,heredoc -v
python3 tests/bash-compat/signals.py target/debug/jaksh          # phải 100% PASS
python3 tests/bash-compat/nested.py target/debug/jaksh
python3 tests/bash-compat/repl.py target/debug/jaksh             # phải 100% PASS
python3 tests/bash-compat/history.py target/debug/jaksh          # phải 100% PASS
python3 tests/bash-compat/features.py target/debug/jaksh         # phải 100% PASS
python3 tests/bash-compat/run.py target/debug/jaksh --max-fail 2 # cho CI: exit 1 nếu lệch quá 2 case
```

Khi sửa một tính năng trong [docs/bash-gap-audit.md](../../docs/bash-gap-audit.md), case tương ứng trong `cases.py` phải chuyển sang PASS. `signals.py`, `nested.py`, `repl.py`, `history.py` và `features.py` không được có case FAIL nào. CI ([.github/workflows/ci.yml](../../.github/workflows/ci.yml)) chạy toàn bộ trên Linux (chặn merge) và macOS (chỉ báo cáo).

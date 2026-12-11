# JakShell

Shell viết bằng Rust cho macOS & Linux — **nhanh, gọn, thân thiện cho người dùng phổ thông**.

JakShell giữ nguyên cú pháp shell POSIX bạn đã quen, đồng thời bổ sung tiện ích để học và sử dụng terminal dễ hơn: chú thích output, lệnh tự nhiên bằng tiếng Việt, bookmark, workflow git rút gọn, prompt thông minh.

```
JakShell v0.2.0  — shell nhanh, gọn, thân thiện
🌅 Chào buổi sáng, alice!  Thứ Tư, 06/06/2026 · 09:42
💡 Thử `explain ls -la` — JakShell sẽ chú thích từng cột trên output thật.
Gõ ? hoặc help bất cứ lúc nào.

~/code (master *↑1)  ❯
```

---

## Mục lục

- [Tính năng nổi bật](#tính-năng-nổi-bật)
- [Cài đặt](#cài-đặt)
- [Bắt đầu nhanh](#bắt-đầu-nhanh)
- [Lệnh chính](#lệnh-chính)
  - [`explain` — chú thích kết quả lệnh](#explain--chú-thích-kết-quả-lệnh)
  - [`--jak` — tô màu + format output](#--jak--tô-màu--format-output)
  - [`jak <…>` — tiện ích JakShell](#jak--tiện-ích-jakshell)
  - [`jak find` — tìm kiếm tự nhiên](#jak-find--tìm-kiếm-tự-nhiên)
  - [`jak ask` / `jak fix` — trợ lý AI](#jak-ask--jak-fix--trợ-lý-ai)
  - [`z` — nhảy thư mục theo thói quen](#z--nhảy-thư-mục-theo-thói-quen)
  - [`jak stats` — thống kê thói quen gõ lệnh](#jak-stats--thống-kê-thói-quen-gõ-lệnh)
  - [`jak news` — tin tức + AI tóm tắt](#jak-news--tin-tức--ai-tóm-tắt)
  - [`jak git` — workflow git rút gọn](#jak-git--workflow-git-rút-gọn)
  - [`jak version` & `jak self-update`](#jak-version--jak-self-update)
  - [`bookmark` — đặt tên cho lệnh dài](#bookmark--đặt-tên-cho-lệnh-dài)
- [Prompt thông minh](#prompt-thông-minh)
- [Đo thời gian thực thi](#đo-thời-gian-thực-thi)
- [Did-you-mean & failure hints](#did-you-mean--failure-hints)
- [Tab completion & inline suggestions](#tab-completion--inline-suggestions)
- [Abbreviation](#abbreviation)
- [Hook & tích hợp terminal](#hook--tích-hợp-terminal)
- [Tự nạp `.env` theo thư mục](#tự-nạp-env-theo-thư-mục)
- [Thông báo khi lệnh dài chạy xong](#thông-báo-khi-lệnh-dài-chạy-xong)
- [Ngôn ngữ](#ngôn-ngữ)
- [`ls` tự tô màu](#ls-tự-tô-màu)
- [Cấu hình](#cấu-hình)
- [File & thư mục](#file--thư-mục)
- [Đặt làm shell mặc định](#đặt-làm-shell-mặc-định)
- [Versioning](#versioning)
- [Cấu trúc dự án](#cấu-trúc-dự-án)
- [License](#license)

---

## Tính năng nổi bật

- **POSIX-compatible** — pipe `|`, `&&`, `||`, `;`, `&`, `!`; mọi dạng redirect (`2>&1`, `N>&M`, `>&-`, `&>>`, `>|`, `<>`), here-doc `<<EOF` / `<<-EOF` / `<<'EOF'`, here-string `<<<`; glob, biến, tilde, quote chuẩn; `$1…$#` `$@` `$?` `$$` `$!` `$RANDOM` `${PIPESTATUS[@]}`; `set -euxa` / `-o pipefail` / `-o noclobber`.
- **Viết script như bash** — `if/elif/else`, `for … in`, `for ((;;))`, `while/until`, `case` (`;;` `;&` `;;&`), function + `local`/`return`, `break/continue N`, `{ }` / `( )` subshell, `[[ … ]]` (glob, `=~` + `BASH_REMATCH`), `$(( ))` / `(( ))` / `let`, `${x:-…}` `${#x}` `${x##*/}` `${x//a/b}` `${x:1:3}` `${x^^}`…, brace `{a,b}` `{1..10}`, mảng `a=(…)` / `declare -A`, `read -a`, `mapfile`, `getopts`, `printf`, process substitution `<(…)`, tách từ theo `$IFS`. Cả `select`, extglob `@(a|b)` `!(*.txt)`, nameref `declare -n`, `coproc`, `read -u`, trap `DEBUG`/`RETURN`, `$LINENO` / `$BASH_COMMAND`, `declare -f`. Chạy được script bash thật (đối chiếu tự động với bash: 253/255 case).
- **Gõ lệnh nhiều dòng** — `for`/`if`/function/nháy/here-doc chưa xong thì Enter xuống dòng chờ gõ tiếp; cả khối lưu thành 1 entry lịch sử.
- **`trap`** — `EXIT`, `ERR`, `INT`/`TERM`/`HUP`/`USR1`…, `trap '' SIG` bỏ qua, `trap - SIG`, `trap -p`. Cộng `pushd`/`popd`/`dirs`, `cd -P` / `CDPATH`, `umask` (cả dạng `u=rwx,g=rx`), `ulimit`, `times`.
- **✨ Vượt bash khi gõ lệnh** — tô màu cú pháp tức thì (lệnh sai **đỏ**, đúng **xanh**, chuỗi, biến, đường dẫn có thật gạch chân); **Ctrl-R tìm fuzzy** (`gpom` → `git push origin main`) ưu tiên lệnh từng chạy ở thư mục hiện tại; **hỏi xác nhận lệnh nguy hiểm** (`rm -rf /`, `chmod -R 777 /`, `dd of=/dev/sda`, `git push -f` lên `main`, fork bomb…).
- **Lịch sử có trí nhớ** — mỗi lệnh lưu kèm thời điểm, thư mục, exit code, thời lượng; chia sẻ ngay giữa các tab; `history --long` / `--here` / `--failed`, `HISTTIMEFORMAT`.
- **`jaksh --check script.sh`** (= `-n`) — kiểm tra cú pháp không chạy, báo **số dòng**, cảnh báo cú pháp bash chưa hỗ trợ (`export -f`). Script lỗi cú pháp cũng báo đúng dòng và dừng như bash.
- **Sửa lệnh trong editor** — **Ctrl-X Ctrl-E** mở dòng đang gõ trong `$EDITOR`; `fc` (sửa lệnh cũ), `fc -s cũ=mới`, `fc -l`, `history -d N`; `set -o vi` / `[ui] edit_mode = "vi"`; Tab hoàn thành `$BIẾN`.
- **Job control như bash** — Ctrl-C chỉ dừng lệnh đang chạy, **không bao giờ giết shell**; Ctrl-Z tạm dừng → `fg` / `bg` / `jobs` / `kill %1` / `wait` / `disown`.
- **🔒 Lịch sử an toàn** — lệnh chứa token / mật khẩu (GitHub, AWS, API key, `Authorization:`, `user:pass@`…) **không được lưu** vào lịch sử; `history --scrub` dọn những thứ đã lỡ lưu.
- **`explain <lệnh>`** — usage / tham số / ví dụ + chú thích từng cột output thật (ls, ps, df, du, free). 70+ lệnh.
- **`--jak`** trên `ls / ps / df / du / git status / git branch` — tô màu + format lại.
- **`jak …`** — `clean / backup / update / find / open / sysinfo / ip / weather / news / theme / git / version / self-update / lang`.
- **🤖 `jak ask` / `jak fix`** — mô tả bằng lời → ra lệnh shell (luôn hỏi trước khi chạy); lệnh vừa lỗi → AI giải thích + đề xuất lệnh sửa. Key Anthropic do bạn cung cấp.
- **`z <từ khoá>`** — nhảy tới thư mục hay dùng (xếp hạng từ lịch sử lệnh, không cần cài thêm gì); **`jak stats`** — top lệnh, tỉ lệ lỗi, gợi ý alias.
- **Abbreviation kiểu fish** — gõ `gs␣` bung thành `git status ` ngay trên dòng lệnh; lịch sử lưu lệnh thật.
- **Hook `precmd` / `preexec` / `chpwd` + `PROMPT_COMMAND`** — các công cụ dựa trên `PROMPT_COMMAND` như direnv gắn vào được. **OSC 7 / OSC 133 / tiêu đề cửa sổ** cho terminal hiện đại (tab mới mở đúng thư mục, nhảy giữa các prompt).
- **Tự nạp `.jakenv` / `.env` theo thư mục** (sau khi `jak trust`), **thông báo desktop** khi lệnh chạy lâu xong, **prompt phải** + **prompt thu gọn**.
- **`jak news`** — crawl tin từ RSS uy tín rồi dùng AI (Claude) phân loại theo chủ đề + tóm tắt ý chính. Key do bạn cung cấp; thiếu key vẫn xem được tin thô.
- **`bookmark`** — đặt tên cho lệnh dài, chạy qua `jak <name>`.
- **Smart git prompt** — branch + dirty `*` + `↑↓` ahead/behind + stash `⚑N` + state `MERGE/REBASE`.
- **Trải nghiệm gõ lệnh** — inline autosuggest, tab completion list-mode với icon, context-aware path, timing `⏱`, did-you-mean, hint khi fail, `ls` tự tô màu.
- **🌐 6 ngôn ngữ** — `vi / en / kr / jp / cn / th` (`jak lang <code>`).
- **17 theme** dựng sẵn, lưu lựa chọn vĩnh viễn.
- **CLI args** — `jaksh -c "cmd"`, `-l/--login`, `-V/--version`, script file → dùng được trong VSCode / task runner / CI.
- **`jak version`** render CHANGELOG markdown đẹp; **`jak self-update`** = tải bản dựng sẵn mới (hoặc pull + rebuild nếu cài từ source) bằng 1 lệnh.

Binary release ~1.4 MB · startup ~10 ms.

---

## Cài đặt

**Yêu cầu**: macOS hoặc Linux (x86_64 / arm64). Tuỳ chọn: `git / tar / curl / ripgrep` cho một số tiện ích `jak`.

### Cài nhanh bằng curl

```bash
curl -fsSL https://raw.githubusercontent.com/mockingbitch/jakshell/master/bootstrap.sh | bash
```

`bootstrap.sh` tải **bản dựng sẵn** của bản phát hành mới nhất từ GitHub Releases (kiểm tra SHA-256) rồi đặt vào `~/.local/bin/jaksh` — **không cần Rust**, xong trong vài giây. Nếu chưa có bản dựng sẵn cho máy của bạn (hoặc glibc quá cũ), script tự chuyển sang clone repo về `~/.jakshell` và build từ source bằng `install.sh` (cài Rust nếu thiếu, cần `git`).

Biến môi trường:

| Biến | Mặc định | Mục đích |
|------|----------|----------|
| `PREFIX` | `~/.local/bin` | Nơi cài binary |
| `JAKSH_VERSION_TAG` | bản mới nhất | Cài đúng một bản, vd `v1.2.0` |
| `JAKSH_FROM_SOURCE` | `0` | `1` = luôn build từ source |
| `JAKSH_DIR` | `~/.jakshell` | Thư mục clone (khi build từ source) |
| `JAKSH_REF` | `master` | Branch/tag để checkout (khi build từ source) |

`wget` variant:

```bash
wget -qO- https://raw.githubusercontent.com/mockingbitch/jakshell/master/bootstrap.sh | bash
```

Bản dựng sẵn có cho: `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`, `x86_64-apple-darwin`, `aarch64-apple-darwin` (file `jaksh-<target>.tar.gz` + `.sha256` trong mỗi Release).

### Cài thủ công

```bash
git clone https://github.com/mockingbitch/jakshell.git && cd jakshell
./install.sh                # hoặc: cargo build --release
~/.local/bin/jaksh
```

### Cập nhật bản mới

```bash
jak self-update             # khuyên dùng
# cài bằng bản dựng sẵn → tải binary mới, kiểm SHA-256, thay file đang dùng
# cài từ source          → git pull + rebuild + cài lại
# hoặc thủ công (bản source):
cd ~/.jakshell && git pull --rebase && ./install.sh
```

Mở terminal mới để dùng bản vừa cập nhật.

**Tự động báo bản mới:** JakShell tự kiểm tra phiên bản mới khi mở shell — việc
gọi mạng **chạy nền** nên không làm chậm khởi động, và thông báo (nếu có bản
mới) hiện ở lần mở kế tiếp dưới dạng **một dòng nhắc**, không hỏi và không chờ
bạn gõ gì. Gõ `jak self-update` để cập nhật, hoặc `jak self-update --skip` để
thôi nhắc về bản đó. Mỗi bản chỉ được nhắc lại sau `remind_hours` (mặc định
24 giờ). Tuỳ chỉnh hoặc tắt qua section `[update]` trong `~/.jakshrc.toml`
(xem [Cấu hình](#cấu-hình)).

---

## Bắt đầu nhanh

```bash
# Help
?                           # hoặc: help

# Thông tin máy
jak sysinfo

# Tìm file
jak find Cargo.toml
jak find file "*.rs" in src

# Output đẹp
ls -la --jak
git status --jak
df -h --jak

# Học một lệnh
explain ls -la              # legend + chú thích từng cột thật
explain docker exec         # cú pháp + ví dụ

# Bookmark
bookmark dexec docker exec -it payin_app sh
jak dexec                   # chạy bookmark

# Git rút gọn
jak git save "fix typo"     # add -A && commit -m
jak git sync                # pull --rebase + push
```

---

## Lệnh chính

### `explain` — chú thích kết quả lệnh

```bash
explain                     # liệt kê các lệnh đã có chú thích
explain list                # tương tự
explain ls -la              # legend + live annotate output thật
explain docker exec         # legend (không tự chạy vì interactive)
explain git stash
```

Mỗi `explain` in 4 phần:
1. **Cú pháp** — dạng usage
2. **Tham số / cờ** — bảng cờ thường dùng
3. **Ví dụ** — kèm chú thích từng ví dụ làm gì
4. **Ghi chú** — bí kíp, edge case

Với `ls -l / ps / df / du / free`: ngoài legend còn **chú thích từng giá trị trên output thật** (decode permissions, map header với row đầu, v.v.).

**70+ lệnh** đã có chú thích: điều hướng (`cd / ls / find`), file (`cp / mv / rm / chmod / chown / ln / …`), xem & filter (`cat / head / tail / grep / sort / uniq / wc / cut / tr / xargs`), process (`ps / top / kill / pkill`), đĩa (`df / du / free / stat / lsof`), mạng (`ssh* / scp / curl / wget / ping / netstat / ss / ip / ifconfig`), nén (`tar / zip`), hệ thống (`uptime / who / date / env / alias / history / which / man`), **Git** (26 sub), **Docker** (20 sub). Chạy `explain list` xem toàn bộ.

> Lệnh destructive (`rm / mv / chmod / kill / docker exec / …`) chỉ in legend, KHÔNG tự chạy.

---

### `--jak` — tô màu + format output

Thêm cờ `--jak` vào lệnh được hỗ trợ để JakShell intercept output và render đẹp hơn. Lệnh thật **không thấy** `--jak` (bị tách ra trước).

```bash
ls -la --jak                # tô màu permissions từng ký tự, icon dir/exec
ps aux --jak                # PID cyan, %CPU/%MEM theo ngưỡng (xanh/vàng/đỏ)
df -h --jak                 # Use% xanh→vàng→đỏ; size màu theo K/M/G/T
du -sh --jak                # căn cột size
git status --jak            # bố cục lại theo section với icon ✎/+/✗/⚠
git branch --jak            # ● branch hiện tại (bold green)
```

Lưu ý:
- Chỉ áp dụng cho **single command**, không pipe / không background.
- Tự tôn trọng `theme.use_color` — theme `mono` không có ANSI.

**Tắt màu:** đặt `use_color = false` trong `[theme]`, hoặc biến môi trường
`NO_COLOR=1` ([no-color.org](https://no-color.org)), hoặc `TERM=dumb`. Khi
output được chuyển vào pipe / file, chữ giao diện của JakShell cũng tự bỏ màu.

---

### `jak <…>` — tiện ích JakShell

```bash
jak help                    # hoặc: jak ?
```

| Lệnh | Mô tả |
|------|-------|
| `jak clean [--dry] [--yes]` | Liệt kê file tạm **do JakShell tạo** (`$TMPDIR/jaksh-*` không còn tiến trình dùng, `~/.cache/jaksh-tmp`) rồi hỏi trước khi xoá. Không đụng cache của ứng dụng khác. Không có terminal để hỏi thì chỉ xoá khi có `--yes` |
| `jak reload` | Nạp lại `~/.jakshrc.toml` trong phiên đang chạy (file lỗi → giữ cấu hình cũ). Đừng `source` file `.toml` — JakShell sẽ từ chối |
| `jak backup <thư_mục>` | Nén thành `.tar.gz` với tên `<thư_mục>-YYYYMMDD-HHMMSS.tar.gz` |
| `jak update` | Cập nhật **gói hệ thống**: tự dò brew / port / apt / dnf / pacman / zypper / apk và chạy update + upgrade (có thể cần sudo). Cập nhật JakShell là `jak self-update` |
| `jak find …` | Tìm file/thư mục/nội dung (xem mục [jak find](#jak-find--tìm-kiếm-tự-nhiên)) |
| `jak open <path>` | Mở bằng app mặc định (`open` trên macOS, `xdg-open` trên Linux) |
| `jak sysinfo` | OS, CPU, RAM, đĩa |
| `jak ip` | IP nội bộ + public (thử ipconfig/hostname/ip, curl/wget) |
| `jak weather [tp]` | Thời tiết qua wttr.in |
| `jak news …` | Tin tức từ RSS + AI phân loại & tóm tắt (xem [jak news](#jak-news--tin-tức--ai-tóm-tắt)) |
| `jak theme <tên>` | Đổi giao diện nóng: `ocean / forest / sunset / mono / default` |
| `jak git …` | Workflow git rút gọn (xem [jak git](#jak-git--workflow-git-rút-gọn)) |
| `jak <bookmark>` | Chạy bookmark đã đặt (xem [bookmark](#bookmark--đặt-tên-cho-lệnh-dài)) |

Mọi `jak …` đều **defensive check** — báo lỗi tiếng Việt rõ ràng nếu thiếu dependency (vd `tar`, `curl`, `xdg-open`).

---

### `jak find` — tìm kiếm tự nhiên

```bash
jak find help

jak find <tên>                              # = jak find file <tên>
jak find file <tên> [in <path>]
jak find dir  <tên> [in <path>]
jak find text "<chuỗi>" [in <path>]         # dùng ripgrep nếu có, fallback grep
jak find big  [in <path>]                   # 20 file lớn nhất
jak find recent [in <path>]                 # file sửa trong 24h
jak find empty [in <path>]                  # file rỗng
```

Quy tắc:
- Pattern có `* ? [abc]` → **glob match**; ngược lại → **substring không phân biệt hoa thường**.
- Từ khoá `in` hoặc `trong` đều được; đường dẫn hỗ trợ `~`.
- Tự bỏ qua: `.git`, `node_modules`, `target`, `venv`, `__pycache__`, `dist`, `build`, `.idea`, `.vscode`, `.gradle`, `.next`, `.nuxt`, `.venv`.
- Quote tôn trọng chuẩn POSIX: `"*.rs"` là literal, `*.rs` (không nháy) bị shell glob-expand trước.

Lệnh `find` POSIX gốc (`find . -name "*.rs"`) **vẫn dùng như bình thường** — JakShell không can thiệp.

---

### `jak ask` / `jak fix` — trợ lý AI

```bash
jak ask "tìm 10 file lớn nhất trong thư mục này"
#   du -ah . | sort -rh | head -10
#   Liệt kê dung lượng mọi file rồi lấy 10 dòng lớn nhất.
#   Chạy? [y] chạy   [e] sửa trước   [Enter] bỏ

false-command --oops
jak fix                     # giải thích vì sao lệnh vừa rồi lỗi + đề xuất lệnh sửa
```

- **Không bao giờ tự chạy**: luôn hỏi trước; chọn `e` để đặt lệnh lên prompt và sửa tay. Lệnh bị nhận diện là nguy hiểm (`rm -rf`, `dd`, `git push -f`…) phải gõ hẳn `chay` mới chạy. Khi stdout không phải terminal thì chỉ in lệnh.
- `jak fix` gửi dòng lệnh lỗi + exit code; nếu cần thông báo lỗi, nó **hỏi trước** rồi mới chạy lại lệnh để lấy output (không tự chạy lại lệnh nguy hiểm). Dòng lệnh chứa token / mật khẩu không được gửi đi.
- Cần API key Anthropic: `export ANTHROPIC_API_KEY=sk-ant-…` (ưu tiên) hoặc `[ai] api_key` trong `~/.jakshrc.toml`. Mỗi lần gọi là 1 request tính phí vào key của bạn; không có key thì lệnh chỉ báo cách bật.
- Cấu hình: `[ai] model` (mặc định `claude-opus-5-5`), `effort` (`low`), `enabled`. Request bật sẵn `fallbacks: "default"` — khi model chính từ chối vì bộ lọc an toàn, API tự chuyển sang model dự phòng.

### `z` — nhảy thư mục theo thói quen

```bash
z proj              # tới thư mục khớp "proj" bạn dùng nhiều + gần đây nhất
z work api          # nhiều từ khoá: theo thứ tự, từ cuối khớp tên thư mục cuối
z -l api            # chỉ liệt kê ứng viên kèm điểm
z -                 # về thư mục trước (như cd -)
z <Tab>             # hoàn thành từ các thư mục hay dùng
```

Điểm = số lần chạy lệnh ở thư mục đó × độ gần đây, lấy thẳng từ kho lịch sử (`history.jsonl`) — không có database riêng, dùng được ngay. `jak go` là tên khác của `z`.

### `jak stats` — thống kê thói quen gõ lệnh

```bash
jak stats           # toàn bộ lịch sử
jak stats 7         # 7 ngày gần nhất
jak stats --here    # chỉ các lệnh chạy ở thư mục hiện tại
```

In top lệnh (gộp theo lệnh con: `git push`, `docker run`…), lệnh hay lỗi nhất, lệnh tốn thời gian nhất, thư mục làm việc nhiều nhất, phân bố theo giờ trong ngày và **gợi ý đặt tên ngắn** (bookmark / abbr) cho lệnh dài gõ lặp lại.

### `jak news` — tin tức + AI tóm tắt

Crawl tin từ các nguồn **RSS** uy tín, rồi dùng **AI (Claude)** phân loại theo chủ đề và tóm tắt 2–3 ý chính mỗi bài — hiển thị gọn ngay trong terminal.

```bash
jak news                 # tin mới (tự crawl + tóm tắt nếu cache đã cũ)
jak news refresh         # ép crawl + tóm tắt lại ngay
jak news cong-nghe       # lọc theo chủ đề (bỏ dấu cũng được)
jak news 3               # chi tiết bài số 3 (ý chính + link)
jak news sources         # xem nguồn RSS + cấu hình hiện tại
jak news help
```

**Bật AI** — phần phân loại + tóm tắt cần API key Anthropic của **bạn**:

```bash
export ANTHROPIC_API_KEY=sk-ant-...      # hoặc đặt [news] api_key trong ~/.jakshrc.toml
jak news refresh
```

Thiếu key → JakShell **vẫn crawl và hiện tin thô** (tiêu đề + mô tả gốc), chỉ bỏ phần AI, không bao giờ chặn.

Cơ chế:
- **Nguồn**: danh sách RSS trong `[news] sources` — mặc định VnExpress / Tuổi Trẻ / Thanh Niên; thêm/bớt tuỳ ý (phần lớn báo VN đều có endpoint `.rss`).
- **Rẻ & ổn định**: gộp nhiều bài vào **1 request** với *structured output* (JSON schema) — model mặc định `claude-haiku-4-5`. Crawl qua `curl`, parser RSS/Atom không cần thư viện ngoài.
- **Cache** tại `~/.config/jaksh/news-cache.json`, tươi trong `ttl_minutes` (mặc định 30). Trong khoảng đó `jak news` đọc cache, **không gọi AI lại** (tránh tốn tiền). Không có tiến trình nền — AI chỉ chạy khi bạn chủ động gọi và cache đã hết hạn.
- **Chủ đề**: Thời sự / Thế giới / Kinh tế / Công nghệ / Khoa học / Thể thao / Giải trí / Sức khỏe / Giáo dục / Khác.

Cấu hình đầy đủ ở section `[news]` (xem [Cấu hình](#jakshrctoml--cấu-hình-toml)).

---

### `jak git` — workflow git rút gọn

```bash
jak git help
```

| Shortcut | Tương đương |
|----------|-------------|
| `jak git save "<msg>"` | `git add -A && git commit -m "<msg>"` |
| `jak git wip` | `git add -A && git commit -m "WIP"` |
| `jak git sync` | `git pull --rebase && git push` |
| `jak git publish [<branch>]` | `git push -u origin <branch>` (lần đầu push) |
| `jak git amend` | `git commit --amend --no-edit` |
| `jak git uncommit` | `git reset --soft HEAD~1` (huỷ commit cuối, giữ staged) |
| `jak git undo` | `git restore --staged .` |
| `jak git unstage <file>` | `git restore --staged <file>` |
| `jak git clean-branches` | Xoá branch local đã merged (có xác nhận) |

Mỗi bước in `$ git …` trước khi chạy — bạn luôn biết shortcut đang làm gì.

---

### `jak version` & `jak self-update`

**`jak version`** — in thông tin chi tiết về phiên bản đang chạy + section CHANGELOG mới nhất:

```
JakShell  v1.0.1

  Commit:      a1b2c3d
  Commit date: 2026-06-06 13:23:29 +0700
  Built:       2026-06-06 06:34:30 UTC
  Rust:        rustc 1.96.0
  Target:      aarch64-macos

  Author:      Jarvis Phong Tran
  Repo:        https://github.com/mockingbitch/jakshell
  Update:      jak self-update

──────────────────────────────────────────
📝 Có gì mới trong bản này:
## [v1.0.1] — ...
```

- `jak version` — version info + section CHANGELOG mới nhất
- `jak version all` — version info + toàn bộ CHANGELOG
- Bí danh: `jak --version`, `jak -v`, `jak changelog`, `jak whatsnew`
- CHANGELOG được **nhúng vào binary** (`include_str!`) — không cần source repo để xem.

**`jak self-update`** — cập nhật JakShell tự động:

```bash
jak self-update
```

Quy trình:
1. Đọc đường dẫn source từ `~/.config/jaksh/source-path` (do `install.sh` lưu lúc cài).
2. Chạy `git fetch --tags` → `git pull --rebase`.
3. Chạy `./install.sh --yes` để rebuild + cài lại binary.
4. In `Đã cập nhật: vX.Y.Z → vA.B.C` + section CHANGELOG mới nhất.
5. Nhắc mở terminal mới để dùng bản vừa update.

Nếu thư mục source mất hoặc chưa có file `source-path`, lệnh sẽ in hướng dẫn cập nhật thủ công.

---

### `bookmark` — đặt tên cho lệnh dài

```bash
bookmark                                       # liệt kê
bookmark help

# Tạo / cập nhật
bookmark docker_app docker exec -it payin_app sh
bookmark deploy ./scripts/deploy.sh prod
bookmark add greet echo "xin chào"             # cú pháp rõ ràng hơn

# Chạy
jak docker_app                                 # → docker exec -it payin_app sh
jak docker_app -e ENV=prod                     # tham số nối vào cuối

# Quản lý
bookmark show docker_app
bookmark del docker_app                        # = rm / remove
```

Lưu tại `~/.config/jaksh/bookmarks.toml` — sửa tay được:

```toml
docker_app = "docker exec -it payin_app sh"
deploy     = "./scripts/deploy.sh prod"
```

Bookmark sẽ hiện trong `jak help` để dễ nhớ. Hỗ trợ cú pháp shell đầy đủ (pipe, redirect, biến) vì được đẩy qua lexer/parser/executor như gõ tay.

---

## Prompt thông minh

Trong git repo, prompt sẽ hiện thêm thông tin sau tên branch:

```
~/code  master *↑2↓1 ⚑3 MERGE  ❯
```

| Ký hiệu | Ý nghĩa |
|---------|---------|
| `<branch>` | branch hiện tại (cyan); detached HEAD → màu magenta |
| `*` | dirty — có staged / modified / untracked |
| `⚠N` | N file conflict |
| `↑N` | đi trước upstream N commit |
| `↓N` | đi sau upstream N commit |
| `⚑N` | có N stash |
| `MERGE / REBASE / PICK / REVERT / BISECT` | đang dở dang |

Tốc độ: 1 lần gọi `git status --branch --porcelain=v2`, state + stash đọc từ file `.git/`.

Mã thoát hiển thị qua màu mũi tên: xanh = OK, đỏ = lỗi.

**Prompt phải** — đặt `rprompt` để hiện thông tin phụ ở mép phải dòng lệnh (tự ẩn khi dòng đang gõ chạm tới):

```toml
rprompt = "{dim}{duration} {time}{reset}"
```

**Prompt thu gọn** (transient) — sau khi Enter, prompt đầy đủ của lệnh vừa chạy được thay bằng bản ngắn, để lịch sử cuộn gọn và dễ copy:

```toml
transient = "{arrow} "

[ui]
transient_prompt = true
```

Biến dùng được trong `prompt` / `rprompt` / `transient`: `{cwd}` `{cwd_short}` `{git}` `{arrow}` `{status}` `{time}` `{date}` `{duration}` (thời lượng lệnh trước) `{jobs}` (số job nền) `{user}` `{host}` và màu `{accent}` `{success}` `{error}` `{dim}` `{reset}`.

---

## Đo thời gian thực thi

Sau mỗi lệnh, JakShell in dòng `⏱` dim:

```
⏱  25 µs                                # builtin
⏱  506 ms                               # sleep 0.5
⏱  12 ms                                # spawn external
⏱  1 ms   ✗ exit 127                    # lệnh fail (đỏ)
⏱  2m 15.4s                             # build dài
```

Format tự đổi đơn vị: `µs / ms / s / m+s / h+m+s`.

Cấu hình trong `[timing]`:
```toml
[timing]
enabled = true
threshold_ms = 1000       # chỉ hiện ⏱ khi lệnh chạy ≥ 1 giây; 0 = luôn hiện
show_status = true        # in "✗ exit N" đỏ khi exit code != 0
```

---

## Did-you-mean & failure hints

**Did-you-mean** — gõ sai → gợi ý lệnh đúng (jaro-winkler ngưỡng 0.86; bỏ qua namespace nội bộ `jak` / `explain`):

```
$ gitt status
jaksh: không tìm thấy lệnh: gitt
💡 có phải bạn muốn: git?
```

**Failure hints** — sau mỗi lệnh exit ≠ 0, in giải thích mã + gợi ý sửa:

```
$ ./noexec.sh
jaksh: Permission denied
⏱  1 ms  ✗ exit 126
💡 Mã 126: file tồn tại nhưng KHÔNG execute được (thiếu quyền x).
   Sửa: chmod +x <file>

$ ls --bogus
⏱  4 ms  ✗ exit 1
💡 Mã 1: lỗi chung — xem stderr ở trên để biết chi tiết.
   Thử: ls --help  hoặc  man ls
```

Bảng mã có giải thích: `1 / 2 / 126 / 128 / 130 / 137 / 139 / 143` + signal kill 129–191. Skip cho lệnh non-zero-by-design: `grep / test / diff / false / cmp / ...`.

Tắt bằng `[timing] show_hint = false` trong `~/.jakshrc.toml`.

---

## Tab completion & inline suggestions

**Inline autosuggest** (fish-style): khi gõ, JakShell hiện ghost text mờ ngay sau cursor. Nhấn `→ (Right Arrow)` để chấp nhận. Nguồn (theo thứ tự ưu tiên):

1. History — lệnh gần đây nhất khớp prefix
2. Builtin (`cd`, `alias`, `explain`, `bookmark`, …)
3. Alias đã đặt
4. Prefix `jak`

**Tab completion list-mode**:

| Lần | Hành vi |
|-----|---------|
| Tab 1 | In danh sách candidates + extend đến common prefix |
| Tab 2+ | Cycle qua từng option |

**Icon phân loại trong list**:

| Icon | Loại |
|------|------|
| `⚙` | Builtin |
| `↪` | Alias (kèm preview lệnh thật) |
| `🔖` | Bookmark (kèm preview) |
| `★` | Jak utility / git workflow / explain / pretty / search |
| `$` | PATH binary |
| `📁` | Directory |
| `📄` | File |
| `▶` | Executable |

**Lịch sử lệnh**: `history [N]`, `history -c`, `history | grep …`, `!!` `!$` `!*` `!N` `!-N` `!tiền_tố`. Giữ tối đa `[history] size` lệnh (mặc định 10000), ghi xuống đĩa sau mỗi lệnh.

**🔒 Không lưu bí mật**: lệnh chứa token (GitHub `ghp_…`, GitLab, Slack, OpenAI/Anthropic, AWS `AKIA…`, Google, npm, JWT), header `Authorization:` / `X-Api-Key:`, URL `user:pass@host`, `curl -u user:pass`, `mysql -pXXX` hoặc biến kiểu `GITHUB_TOKEN=…` vẫn **chạy bình thường** nhưng không vào lịch sử (in 1 dòng 🔒 báo). `history --scrub` xoá những lệnh như vậy đã lỡ nằm trong lịch sử cũ. Gõ **dấu cách đầu dòng** để chủ động bỏ qua lịch sử cho bất kỳ lệnh nào.

**Context-aware path**: `cd Ca<Tab>` → chỉ folders (lệnh `cd / pushd / popd / rmdir / chdir`); các lệnh khác hiện cả files + folders để navigation hoạt động.

**Completion theo lệnh** — dựng sẵn cho `git`, `docker`/`podman`, `ssh`/`scp`-kiểu (`Host` trong `~/.ssh/config` + `known_hosts`), `make` (target trong Makefile), `npm`/`pnpm`/`yarn`/`bun` (script trong `package.json`), `cargo`, `kill`/`pkill` (tín hiệu, tên tiến trình), `systemctl` (unit). Sau `sudo`, `man`, `which`, `time`… Tab hoàn thành tên lệnh.

**Tự khai báo completion bằng TOML** — mỗi lệnh 1 file `~/.config/jaksh/completions/<lệnh>.toml` (ưu tiên hơn bản dựng sẵn):

```toml
# ~/.config/jaksh/completions/deploy.toml
flags = ["--env", "--dry-run"]
args = ["staging", { value = "production", desc = "máy thật" }]
dynamic = "ls ~/apps"            # mỗi dòng stdout của lệnh này là 1 gợi ý

[sub.start]                      # subcommand, lồng được nhiều cấp
desc = "Khởi động dịch vụ"
flags = ["--force"]
```

`jak completions` liệt kê các file đã nạp và báo lỗi cú pháp nếu có. Lệnh trong `dynamic` bị ngắt sau 1,5 giây để Tab không bao giờ treo.

---

## Abbreviation

Giống fish: gõ từ viết tắt ở **vị trí tên lệnh** rồi nhấn dấu cách (hoặc Enter) — dòng lệnh đổi ngay thành lệnh đầy đủ. Khác alias ở chỗ bạn *nhìn thấy* lệnh thật trước khi chạy, sửa được, và lịch sử lưu lệnh thật.

```toml
# ~/.jakshrc.toml
[abbr]
gs = "git status"
gco = "git checkout"
k = "kubectl"
```

```bash
abbr                        # liệt kê
abbr gp git push            # thêm cho phiên này (hoặc: abbr gp="git push")
abbr -e gp                  # xoá
```

`echo gs` không bị bung (không ở vị trí tên lệnh); sau `|`, `;`, `&&`, `(` thì có.

---

## Hook & tích hợp terminal

| Hook | Khi nào | Khai báo |
|------|---------|----------|
| `precmd` | trước mỗi prompt | `PROMPT_COMMAND` (chuỗi hoặc mảng, như bash) · function `precmd` · mảng `precmd_functions` |
| `preexec` | ngay trước khi chạy 1 dòng lệnh (`$1` = dòng lệnh) | function `preexec` · mảng `preexec_functions` |
| `chpwd` | khi thư mục hiện tại đổi | function `chpwd` · mảng `chpwd_functions` |

```bash
# ~/.jakshrc
chpwd() { ls; }                                  # cd xong tự ls
preexec() { printf '%s %s\n' "$(date +%T)" "$1" >> ~/.cmdlog; }
eval "$(direnv hook bash)"                       # direnv dùng PROMPT_COMMAND
```

`$?` của lệnh bạn vừa chạy được giữ nguyên qua mọi hook; hook lỗi chỉ in cảnh báo, không làm kẹt prompt.

**Tích hợp terminal** (bật mặc định, tự tắt khi không phải terminal / `TERM=dumb` / console Linux):

- **OSC 7** — báo thư mục hiện tại → tab / split mới mở đúng thư mục (iTerm2, WezTerm, kitty, GNOME Terminal, Ghostty, VS Code…).
- **OSC 133** — đánh dấu prompt / lệnh / output + exit code → nhảy giữa các prompt, chọn nguyên output 1 lệnh, vạch đỏ cho lệnh lỗi.
- **Tiêu đề cửa sổ** — thư mục hiện tại, hoặc lệnh đang chạy.

Tắt: `[ui] terminal_integration = false` (OSC 7/133), `[ui] title = false`.

---

## Tự nạp `.env` theo thư mục

Khi `cd` vào thư mục có `.jakenv` (hoặc `.env`), JakShell nạp các biến trong đó; rời khỏi thì gỡ ra và trả lại giá trị cũ. File gần nhất tính từ thư mục hiện tại lên các thư mục cha được dùng.

```bash
cd ~/work/api               # báo: có .env nhưng chưa được cho phép
jak trust                   # ghi nhận nội dung file hiện tại (SHA-256) → nạp
jak env                     # xem file đang nạp và các biến của nó
jak untrust                 # thôi tin cậy
```

- **Phải `jak trust` trước** — và phải trust lại mỗi khi file đổi nội dung, nên một repo lạ vừa clone về không thể âm thầm đặt biến môi trường.
- File chỉ được **đọc như dữ liệu** (cú pháp dotenv: `KEY=value`, `export KEY=…`, nháy, `${VAR}`); `$(lệnh)` không bao giờ được chạy.
- Cấu hình: `[autoenv] enabled = true`, `files = [".jakenv", ".env"]`.

---

## Thông báo khi lệnh dài chạy xong

Lệnh chạy từ 30 giây trở lên → khi xong JakShell rung chuông terminal và gửi thông báo desktop (`notify-send` trên Linux, `osascript` trên macOS) kèm lệnh, thời lượng và kết quả. Chương trình tương tác (`vim`, `less`, `ssh`, `top`, `man`…) và lệnh bị Ctrl-C được bỏ qua.

```toml
[ui]
notify_after_secs = 30      # 0 = tắt
notify_ignore = ["cargo"]   # không báo cho các lệnh này
```

---

## Ngôn ngữ

JakShell hỗ trợ **6 ngôn ngữ**:

```bash
jak lang               # info ngôn ngữ + danh sách
jak lang en            # đổi sang English + lưu vĩnh viễn
jak lang reset         # về mặc định (vi)
```

| Code | Ngôn ngữ | Cờ |
|------|----------|-----|
| `vi` | Tiếng Việt (mặc định) | 🇻🇳 |
| `en` | English | 🇺🇸 |
| `kr` | 한국어 | 🇰🇷 |
| `jp` | 日本語 | 🇯🇵 |
| `cn` | 中文 | 🇨🇳 |
| `th` | ภาษาไทย | 🇹🇭 |

**Triết lý**: chỉ dịch prose (chào, lời nhắc, mô tả). Thuật ngữ dev (`PID`, `branch`, `permissions`, `RSS`, `staged`, `glob`, …) giữ nguyên tiếng Anh để khớp với tài liệu và phản xạ của developer.

Toàn bộ **106 entry `explain`** đã được dịch đầy đủ (summary + flags + examples + note). Banner / greeting / help / `jak version` cũng đa ngôn ngữ.

Lưu tại `~/.config/jaksh/language` (1 dòng chứa mã).

---

## `ls` tự tô màu

Gõ `ls` (không cần cờ) là đã thấy phân biệt:
- Thư mục: **bold blue** + dấu `/` cuối
- File thường: màu mặc định
- Executable: **green**
- Symlink: **cyan**

Đạt được bằng:
- Env var tự đặt: `CLICOLOR=1`, `LSCOLORS` (BSD/macOS), `LS_COLORS` (GNU/Linux). Không ghi đè nếu user đã set.
- Alias mặc định: `ls=ls -Gp` (macOS) / `ls --color=auto -p` (Linux). User override được qua `[aliases]` trong `~/.jakshrc.toml`.

Khác với `ls -la --jak` (full reformat + chú thích từng cột): chỉ tô màu nhẹ. Đủ dùng hàng ngày.

---

## Cấu hình

### `~/.jakshrc.toml` — cấu hình TOML

```toml
# Prompt template. Biến: {accent} {success} {error} {dim} {reset}
# {cwd} {cwd_short} {git} {arrow} {status} {time} {date} {duration} {jobs} {user} {host}
prompt = "{accent}{cwd_short}{reset}{git} {arrow} "
# Prompt phải (rỗng = tắt) và prompt thu gọn (cần [ui] transient_prompt = true).
rprompt = ""
transient = "{arrow} "

[theme]
accent = "bright_cyan"
success = "bright_green"
error = "bright_red"
dim = "bright_black"
arrow = "❯"
git_branch_icon = " "
use_color = true

[ui]
blank_line = true           # dòng trống giữa các khối lệnh (dễ nhìn lại output cũ)
separator = "none"          # "line" = thêm đường kẻ mờ ngang giữa các khối
pretty_curl = true          # curl ra terminal: dòng HTTP status + JSON đẹp (false = như bash)
syntax_highlight = true     # tô màu cú pháp khi gõ
confirm_dangerous = true    # hỏi trước lệnh nguy hiểm (rm -rf /, chmod -R 777 /…)

[history]
size = 10000                # số lệnh tối đa giữ lại (như HISTSIZE)
secret_filter = true        # không lưu lệnh chứa token / mật khẩu
share = false               # true = ↑ thấy cả lệnh vừa gõ ở tab khác (như zsh SHARE_HISTORY)

[timing]
enabled = true
threshold_ms = 1000
show_status = true

[greeting]
enabled = true
show_greeting = true        # dòng "Chào buổi …"
show_tip = true             # mẹo ngẫu nhiên
name = ""                   # rỗng = lấy $USER

[update]
check = true                # kiểm tra bản mới khi mở shell (gọi mạng CHẠY NỀN)
interval_hours = 24         # tối thiểu bao nhiêu giờ giữa 2 lần gọi mạng
remind_hours = 24           # đã nhắc về 1 bản mới → im bấy nhiêu giờ rồi nhắc lại

[news]                      # jak news — tin tức + AI tóm tắt
sources = [                 # danh sách link RSS (báo VN đa số có endpoint .rss)
  "https://vnexpress.net/rss/tin-moi-nhat.rss",
  "https://tuoitre.vn/rss/tin-moi-nhat.rss",
  "https://thanhnien.vn/rss/home.rss",
]
max_items = 20              # số bài tối đa mỗi lần làm mới
ttl_minutes = 30            # cache còn tươi bấy nhiêu phút (không gọi AI lại)
model = "claude-haiku-4-5"  # model Claude cho phân loại + tóm tắt
ai = true                   # false = chỉ crawl + hiện tin thô (không tốn tiền)
api_key = ""                # nên để rỗng & dùng env ANTHROPIC_API_KEY (ưu tiên)

[aliases]
ll = "ls -lah"
gs = "git status"
gd = "git diff"
gl = "git log --oneline --graph --decorate -20"

# Alias tiếng Việt cho lowtech
tim = "jak find"
dondep = "jak clean"
napnhat = "jak update"
mo = "jak open"
maytinh = "jak sysinfo"
giaithich = "explain"

[env]
EDITOR = "vim"
LANG = "en_US.UTF-8"
```

### `~/.jakshrc` — script khởi động (POSIX-like)

Chạy SAU khi đọc `.jakshrc.toml`. File được parse một lượt (chuỗi / here-doc nhiều dòng dùng được); nếu có lỗi cú pháp, JakShell báo dòng lỗi rồi vẫn chạy các dòng còn lại.

> Như bash, biến gán thường (`EDITOR=vim`) **chỉ shell thấy** — muốn lệnh con (git, editor…) thấy thì dùng `export EDITOR=vim` hoặc mục `[env]` trong `.jakshrc.toml`.

```bash
export PATH=$HOME/.local/bin:$PATH
alias c=clear
alias ..="cd .."        # nháy kép bắt buộc khi value > 1 từ
```

---

## File & thư mục

| Đường dẫn | Mục đích |
|-----------|----------|
| `~/.jakshrc.toml` | Cấu hình chính (theme, prompt, ui, alias, env, timing, greeting) |
| `~/.jakshrc` | Script khởi động (chạy mỗi khi mở shell) |
| `~/.config/jaksh/history.jsonl` | Lịch sử lệnh (kèm thời điểm, thư mục, exit code, thời lượng — chia sẻ giữa các tab) |
| `~/.config/jaksh/history` | Lịch sử định dạng cũ — chỉ được đọc 1 lần để nhập sang `history.jsonl` |
| `~/.config/jaksh/bookmarks.toml` | Bookmark do `bookmark` quản lý |
| `~/.config/jaksh/news-cache.json` | Cache tin tức của `jak news` (có TTL) |
| `~/.config/jaksh/completions/<lệnh>.toml` | Tab completion tự khai báo |
| `~/.config/jaksh/trusted-env.json` | Các file `.jakenv` / `.env` đã `jak trust` (đường dẫn → SHA-256) |
| `~/.config/jaksh/install-method` | `binary` hoặc `source` — `jak self-update` dựa vào đây |
| `~/.config/jaksh/source-path` | Nơi clone repo (chỉ khi cài từ source) |

---

## Đặt làm shell mặc định

Thay `bash` / `zsh` bằng JakShell làm login shell.

### Bước 1 — đảm bảo binary đã cài

```bash
ls -l "$HOME/.local/bin/jaksh"     # phải tồn tại & có quyền x
```

Chưa có? Chạy `./install.sh` hoặc one-liner `curl … bootstrap.sh | bash` (xem [Cài đặt](#cài-đặt)).

### Bước 2 — đăng ký với hệ thống

`chsh` chỉ chấp nhận shell có mặt trong `/etc/shells`:

```bash
# Idempotent: chỉ append nếu chưa có
grep -qxF "$HOME/.local/bin/jaksh" /etc/shells \
  || echo "$HOME/.local/bin/jaksh" | sudo tee -a /etc/shells
```

### Bước 3 — đổi shell cho user hiện tại

```bash
chsh -s "$HOME/.local/bin/jaksh"
```

`chsh` sẽ hỏi mật khẩu user. **Mở terminal tab/window mới** — JakShell sẽ là login shell.

Kiểm tra:

```bash
dscl . -read /Users/$USER UserShell   # macOS
echo $SHELL                            # Linux/macOS, cần terminal mới
```

### Quay lại zsh / bash

```bash
chsh -s /bin/zsh        # macOS default
chsh -s /bin/bash       # nhiều distro Linux
```

### Sự cố thường gặp

| Triệu chứng | Cách xử lý |
|-------------|-----------|
| `chsh: non-standard shell` | Đường dẫn `jaksh` chưa có trong `/etc/shells` → chạy lại Bước 2 |
| `chsh: PAM authentication failed` | Sai password user. Lưu ý KHÔNG dùng `sudo chsh` — `chsh` đổi shell cho chính user gọi nó |
| Terminal mới vẫn vào zsh | Một số terminal (iTerm2, VSCode) override shell trong profile/settings — sửa trong `Preferences → Profiles → Command` |
| Banner JakShell chạy nhưng không gõ được lệnh nào | Có lỗi trong `~/.jakshrc.toml` hoặc `~/.jakshrc` — đổi tên đi (`mv ~/.jakshrc.toml ~/.jakshrc.toml.bak`) rồi thử lại |
| Lỡ tay set shell sai → đăng nhập lỗi | Đăng nhập qua TTY khác (Linux: Ctrl+Alt+F2) hoặc Recovery Mode rồi `chsh -s /bin/bash` |

> **Khuyến nghị**: trước khi `chsh`, mở 1 terminal jaksh thủ công (`~/.local/bin/jaksh`) và dùng vài ngày. Khi quen mới đổi default — tránh kẹt nếu có bug.

---

## Versioning

`build.rs` nhúng `git describe --tags --always --dirty=-dirty` vào binary. Xem chi tiết bằng `jak version` (info ngắn + CHANGELOG mới nhất) hoặc `jak version all` (toàn bộ CHANGELOG). Render qua module markdown nội bộ — headings màu, bullet, code fence, link.

Format hiển thị: `v1.0.2` (sạch) · `v1.0.2-3-g91b4d81` (3 commit sau tag) · `v1.0.2-dirty` (có thay đổi chưa commit) · short SHA nếu chưa có tag.

Release version mới:
```bash
git tag -a vX.Y.Z -m "Release X.Y.Z" && git push origin vX.Y.Z
gh release create vX.Y.Z --notes-file CHANGELOG.md
```

---

## Cấu trúc dự án

```
JakShell/
├── Cargo.toml           # package + dependencies
├── build.rs             # nhúng version từ git vào binary
├── bootstrap.sh         # one-liner curl install (tải bản dựng sẵn; không có thì build từ source)
├── install.sh           # build + cài đặt vào ~/.local/bin
├── .github/workflows/   # ci.yml (test Linux + macOS) · release.yml (binary 4 target khi đẩy tag)
├── README.md
├── LICENSE
├── examples/
│   ├── jakshrc.toml     # cấu hình mẫu (TOML)
│   └── jakshrc          # script khởi động mẫu
└── src/
    ├── main.rs          # REPL, welcome banner, timing display
    ├── shell.rs         # Shell state, env, jobs, configs
    ├── lexer.rs         # Tokenizer
    ├── parser.rs        # AST: lệnh đơn, pipeline, if/for/while/case/function, [[ ]]
    ├── expand.rs        # Expansion: brace → tilde → ${…} / $(( )) / $( ) → IFS → glob
    ├── arith.rs         # Số học $(( )), (( )), let
    ├── cond.rs          # [[ … ]] và test / [
    ├── executor.rs      # Run AST: pipes, background, set -e/-u/-x, $PIPESTATUS
    ├── redirect.rs      # Redirect: fd dup/close, here-doc, noclobber
    ├── jobctl.rs        # Job control: process group, Ctrl-C/Ctrl-Z, fg/bg
    ├── builtins/mod.rs  # cd, alias, export, history, explain, bookmark…
    ├── prompt.rs        # Prompt + smart git segment
    ├── theme.rs         # Colors + themes
    ├── config.rs        # ~/.jakshrc.toml + ~/.jakshrc loader
    ├── completion.rs    # Tab completion (rustyline helper)
    ├── history.rs       # !! / !$ / !N, gộp dòng nối `\`, lọc secret
    ├── histstore.rs     # Kho lịch sử JSONL có metadata, chia sẻ giữa các tab
    ├── fuzzy.rs         # Ctrl-R tìm fuzzy
    ├── highlight.rs     # Tô màu cú pháp khi gõ
    ├── safety.rs        # Nhận diện lệnh nguy hiểm
    ├── check.rs         # jaksh --check: lỗi cú pháp kèm số dòng
    ├── suggest.rs       # Did-you-mean
    ├── explain.rs       # 70+ command explanations + live annotators
    ├── pretty.rs        # --jak prettifier (ls/ps/df/du/git)
    ├── jak.rs           # jak <subcommand> router + utilities
    ├── findcmd.rs       # `jak find` backend (file/dir/text/big/recent/empty)
    ├── ai.rs            # jak ask / jak fix (Claude API)
    ├── zjump.rs         # z / jak go — nhảy thư mục theo frecency
    ├── stats.rs         # jak stats
    ├── abbr.rs          # Abbreviation kiểu fish
    ├── hooks.rs         # precmd / preexec / chpwd / PROMPT_COMMAND
    ├── term.rs          # OSC 7 / OSC 133 / tiêu đề, prompt phải, prompt thu gọn
    ├── autoenv.rs       # Tự nạp .jakenv / .env + jak trust
    ├── notify.rs        # Thông báo khi lệnh dài chạy xong
    ├── compspec.rs      # Completion theo lệnh (dựng sẵn + file TOML)
    └── bookmark.rs      # bookmark builtin + storage
```

---

## License

MIT

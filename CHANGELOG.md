# Changelog

Tất cả thay đổi đáng kể của JakShell được ghi lại tại đây.

Format theo [Keep a Changelog](https://keepachangelog.com/vi/1.1.0/),
tuân thủ [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

---

## [v1.2.1] — `source ~/.bashrc` không còn báo lỗi

### Đã sửa

- **`source ~/.bashrc` mặc định của Ubuntu / Debian không còn báo loạt lỗi** — `shopt` nhận cờ gộp và `-o` (`shopt -oq posix`, `shopt -po monitor`); có `complete` / `compopt` (nhận nhưng không có tác dụng, vì jaksh có Tab completion riêng); gói `bash-completion` của hệ thống được bỏ qua khi `source`.
- `$biến` và `$(lệnh)` bên trong ngoặc extglob được expand: `[[ $x == +($y) ]]`, `*.@($ext)`.
- Phần trong nháy có `(` `)` `|` khớp nguyên văn khi pattern có extglob.

---

## [v1.2.0] — Trợ lý AI, bản dựng sẵn, và những thứ còn thiếu so với zsh / fish

Bản này lấp các khoảng trống lớn nhất khi dùng jaksh hằng ngày: cài không cần Rust, nhảy thư mục, abbreviation, hook cho direnv, tích hợp terminal, và trợ lý AI ngay trong shell. Đối chiếu tự động với bash: **253/255** case khớp.

### Đã thêm

- **Bản dựng sẵn** — mỗi bản phát hành có binary cho Linux và macOS (x86_64 + arm64) kèm SHA-256. `bootstrap.sh` tải binary thay vì build (không cần Rust, vài giây là xong; chưa có bản cho máy của bạn thì tự build từ source như cũ). `jak self-update` trên bản cài bằng binary tải bản mới, kiểm SHA-256 rồi thay file đang dùng.
- **🤖 `jak ask "<mô tả>"`** — mô tả bằng lời → lệnh shell kèm giải thích. Luôn hỏi trước khi chạy; `e` để đặt lên prompt và sửa; lệnh nguy hiểm phải gõ đúng từ xác nhận (`chay` khi dùng tiếng Việt, `run` với ngôn ngữ khác) mới chạy; sau câu hỏi luôn báo đã chạy hay đã huỷ.
- **🤖 `jak fix`** — giải thích vì sao lệnh vừa chạy bị lỗi và đề xuất lệnh sửa. Kiểm tra API key trước tiên; hỏi trước khi chạy lại lệnh để lấy thông báo lỗi (mặc định **không**); không gửi dòng lệnh chứa token / mật khẩu.
  Cả hai cần API key Anthropic (`ANTHROPIC_API_KEY` hoặc `[ai] api_key`); cấu hình ở `[ai]` (`model` mặc định `claude-opus-5-5`, `effort`).
- **`z <từ khoá>`** (= `jak go`) — nhảy tới thư mục hay dùng, xếp hạng theo tần suất + độ gần đây lấy từ lịch sử lệnh; `z -l`, `z -`, Tab.
- **`jak stats [ngày] [--here]`** — top lệnh, lệnh hay lỗi, lệnh tốn thời gian, thư mục làm việc nhiều, phân bố theo giờ, gợi ý đặt tên ngắn.
- **Abbreviation kiểu fish** — `[abbr]` trong `~/.jakshrc.toml` hoặc lệnh `abbr`; gõ `gs␣` bung thành `git status ` ngay trên dòng lệnh.
- **Hook** `precmd` / `preexec` / `chpwd` (function hoặc mảng `*_functions`) và `PROMPT_COMMAND` — các công cụ dựa trên `PROMPT_COMMAND` như direnv gắn vào được.
- **Tích hợp terminal** — OSC 7 (thư mục hiện tại), OSC 133 (đánh dấu prompt / output / exit code), tiêu đề cửa sổ.
- **Prompt phải** (`rprompt`) và **prompt thu gọn** (`transient` + `[ui] transient_prompt`); biến mới `{time}` `{date}` `{duration}` `{jobs}` `{user}` `{host}`.
- **Tự nạp `.jakenv` / `.env` theo thư mục** — chỉ sau `jak trust` (và phải trust lại khi file đổi); file được đọc như dữ liệu, không chạy lệnh. `jak env`, `jak untrust`.
- **Thông báo desktop** khi lệnh chạy từ 30 giây trở lên kết thúc (`[ui] notify_after_secs`, `0` = tắt; `notify_ignore`).
- **Tab completion theo lệnh** — `ssh` (host), `make` (target), `npm` / `pnpm` / `yarn` / `bun` (script), `cargo`, `kill` / `pkill`, `systemctl`; tên lệnh sau `sudo` / `man` / `which`…; **tự khai báo bằng TOML** ở `~/.config/jaksh/completions/<lệnh>.toml` (`jak completions`).
- **Tương thích bash** — `select`; extglob `?(…)` `*(…)` `+(…)` `@(…)` `!(…)`; nameref (`declare -n`, `local -n`, `unset -n`); `coproc`; `read -u`; trap `DEBUG` (kèm `$BASH_COMMAND`) và `RETURN`, `set -T`; `$LINENO` đúng theo dòng trong file; `declare -f` in lại thân function.
- **`jak reload`** — nạp lại `~/.jakshrc.toml` mà không cần mở shell mới; file lỗi thì báo dòng lỗi và giữ cấu hình đang dùng.
- **`jak self-update --skip`** — thôi nhắc về bản mới vừa thấy (chỉ nhắc lại khi có bản mới hơn nữa).
- **Tắt màu đúng chuẩn** — `NO_COLOR`, `[theme] use_color = false` và `TERM=dumb` tắt màu ở mọi chữ giao diện của JakShell (prompt, gợi ý, danh sách Tab, `jak …`, `explain`…); output chuyển vào pipe / file cũng tự bỏ màu. Output của chương trình khác và `echo -e` giữ nguyên.
- **CI** — GitHub Actions chạy `cargo test` + toàn bộ bộ so sánh với bash trên Linux và macOS cho mỗi push / pull request.

### Thay đổi

- **`jak clean` chỉ dọn file tạm của JakShell** (`$TMPDIR/jaksh-*` không còn tiến trình nào dùng, `~/.cache/jaksh-tmp`), liệt kê trước rồi hỏi `[y/N]`; không có terminal thì cần `--yes`. Trước đây lệnh này xoá **mọi** file của bạn trong `/tmp` và `~/.cache` — kể cả socket của VS Code / trình duyệt và dữ liệu của chương trình khác đang chạy — mà không hỏi.
- **Thông báo bản mới chỉ còn 1 dòng**, không hỏi và không chờ nhập lúc mở shell (trước đây câu hỏi có thể nuốt mất lệnh bạn gõ sẵn), và chỉ đúng lệnh `jak self-update` (trước đây chỉ nhầm sang `jak update` — lệnh nâng cấp gói hệ thống bằng sudo). `[update] prompt` không còn tác dụng; `remind_hours` mặc định 24.
- **Phiên bản lấy theo `Cargo.toml`** khi tag git trên máy cũ hơn (`v1.2.0-dev-g<hash>`), nên không còn hiện số cũ và mời "cập nhật" xuống bản thấp hơn.
- **Bớt ồn:** `[timing] threshold_ms` mặc định 1000 — chỉ hiện ⏱ cho lệnh chạy từ 1 giây; lệnh lỗi chạy nhanh vẫn báo `✗ exit N`.
- Gợi ý khi lệnh lỗi: câu "Thử: … --help hoặc man …" được dịch đủ 6 ngôn ngữ (trước đây chữ "hoặc" luôn là tiếng Việt), theo alias tới lệnh thật, và không còn gợi ý `man` cho builtin / function / `jak`.
- `source` / `.` một file `.toml` bị từ chối kèm hướng dẫn dùng `jak reload` — chạy file cấu hình như script sẽ thực thi các alias trong đó.

### Đã sửa

- `jobs` trong pipeline (`jobs | grep …`) báo mọi job là đã xong.
- Script và `jaksh -c` in `[1]+ xong: …` khi job nền kết thúc (bash chỉ báo ở chế độ tương tác).

### Giới hạn đã biết

- trap `DEBUG` chưa chạy trước `for` / `case` / `[[ ]]` / `(( ))`; `$biến` bên trong ngoặc extglob không được expand; nameref trỏ tới `arr[i]` chưa hỗ trợ; `export -f` chưa có.

---

## [v1.1.3] — Sửa lỗi treo khi mở shell trên macOS

### Đã sửa

- **Mở terminal bị treo, không vào được jaksh trên macOS** — `install.sh` chép binary mới đè lên file cũ (`cp -f`); trên Apple Silicon kernel vẫn giữ chữ ký của file cũ nên mọi lần chạy `jaksh` (kể cả `jaksh --version`) treo vĩnh viễn trước khi kịp chạy. Giờ `install.sh` xoá file cũ trước, chép mới rồi ký lại (`codesign`). Nếu đang bị treo: chạy lại `./install.sh` từ một shell khác (zsh/bash), hoặc `rm -f ~/.local/bin/jaksh` rồi chép lại binary. Các tiến trình jaksh đã treo chỉ biến mất sau khi khởi động lại máy.
- **`jaksh -lic '…'` báo "tham số không nhận"** — VSCode / Claude Code và nhiều công cụ khác gọi shell với cụm cờ gộp `-lic` để lấy PATH. jaksh giờ tách cụm cờ như bash: `-lic` = `-l -i -c`.

---

## [v1.1.2] — Sửa lỗi build trên macOS

### Đã sửa

- **`./install.sh` lỗi `cannot find function pipe2 in crate libc` trên macOS** — v1.1.1 dùng `pipe2()` (chỉ có trên Linux) để tạo pipe. Trên macOS giờ dùng `pipe()` + `fcntl(FD_CLOEXEC)`; Linux vẫn dùng `pipe2()` như cũ.

---

## [v1.1.1] — Login shell đọc `~/.profile` như bash

### Đã sửa

- **`cargo` / `node` / công cụ khác "không tìm thấy lệnh" khi jaksh là shell mặc định** — các công cụ như rustup (`~/.cargo/env`), nvm, `~/.local/bin` tự thêm vào PATH qua `~/.profile`, nhưng jaksh không đọc file này. Giờ khi chạy làm **login shell** (`jaksh -l`, hoặc được hệ thống khởi động dưới tên `-jaksh`), jaksh đọc `/etc/profile` rồi `~/.jaksh_profile` (nếu có) hoặc `~/.profile` — như bash. Đăng nhập lại một lần để cả phiên desktop / VSCode / mọi tab nhận PATH mới. Profile có lỗi chỉ được báo và bỏ qua, không chặn đăng nhập.

### Tài liệu

- `examples/jakshrc`: chỉ thêm `~/.local/bin` vào PATH khi chưa có (mở jaksh lồng nhau không còn lặp PATH) và nạp `~/.cargo/env` nếu có. Nếu `~/.jakshrc` của bạn tạo từ mẫu cũ, nên sửa dòng `export PATH=$HOME/.local/bin:$PATH` theo mẫu mới.

---

## [v1.1.0] — Tương thích bash: script, job control, lịch sử thông minh

Bản lớn nhất từ trước tới nay: jaksh chạy được script bash thật (đối chiếu tự động với bash: **233/235** case khớp), Ctrl-C không bao giờ giết shell, và có thêm những thứ bash không có. Chi tiết từng hạng mục: [`docs/bash-gap-audit.md`](docs/bash-gap-audit.md).

### Đã thêm

- **Viết script như bash** — `if/elif/else`, `for … in`, `for ((;;))`, `while/until`, `case` (`;;` `;&` `;;&`), function + `local` / `return`, `break/continue N`, `{ }`, subshell `( )`, `[[ … ]]` (glob, `=~` + `BASH_REMATCH`), `$(( ))` / `(( ))` / `let`, `${x:-…}` `${#x}` `${x##*/}` `${x//a/b}` `${x:1:3}` `${x^^}` và các toán tử khác, brace `{a,b}` `{1..10}`, mảng chỉ số + mảng kết hợp, `<(…)`, `$'…'`, tách từ theo `$IFS`. Subshell, pipeline và `$(…)` chạy bằng fork thật nên `cat f | while read l; do …; done` hoạt động.
- **Redirect đầy đủ** — `2>&1`, `N>&M`, `>&-`, `&>>`, `>|`, `<>`, `exec 3>file`, here-doc `<<EOF` / `<<-EOF` / `<<'EOF'`, here-string `<<<`.
- **Job control như bash** — Ctrl-C / Ctrl-Z / Ctrl-\ chỉ tới lệnh đang chạy; `fg`, `bg`, `jobs -l`, `wait`, `disown`, `kill %N`; khôi phục chế độ terminal; cảnh báo khi thoát còn job dừng.
- **`trap`** (`EXIT`, `ERR`, tín hiệu), `set -euxa` / `-o pipefail` / `-o noclobber`, `shopt`.
- **Builtin mới** — `read`, `printf` (viết lại, có `-v`), `test` / `[`, `command`, `type`, `declare` / `local` / `readonly` / `export -n`, `getopts`, `mapfile`, `shift`, `pushd` / `popd` / `dirs`, `umask`, `ulimit`, `times`, `fc`, `history -d`.
- **Tham số & biến** — `$1…`, `"$@"`, `$#`, `$$`, `$!`, `$RANDOM`, `$SECONDS`, `${PIPESTATUS[@]}`, `$FUNCNAME`, `IFS`, `PPID`, `UID`, `SHLVL`…; `jaksh -c 'cmd' tên đối_số`; script nhận đối số.
- **Gõ lệnh** — `for` / `if` / function / nháy / here-doc chưa xong thì Enter xuống dòng gõ tiếp; **Ctrl-X Ctrl-E** mở dòng đang gõ trong `$EDITOR`; `set -o vi`; Tab hoàn thành `$BIẾN`.
- **Vượt bash** — **tô màu cú pháp** khi gõ (lệnh sai đỏ, đúng xanh); **Ctrl-R tìm fuzzy** ưu tiên lệnh ở thư mục hiện tại; **lịch sử kèm thời điểm / thư mục / exit code / thời lượng**, chia sẻ giữa các tab (`history --long`, `--here`, `--failed`); **hỏi xác nhận lệnh nguy hiểm** (`rm -rf /`, `chmod -R 777 /`, `dd of=/dev/sda`, `git push -f` lên `main`…); **`jaksh --check script.sh`** báo lỗi cú pháp kèm số dòng.
- **🔒 Không lưu token / mật khẩu vào lịch sử** (GitHub, AWS, API key, `Authorization:`, `user:pass@`…); `history --scrub` dọn những gì đã lỡ lưu.
- **History** — `!!` `!$` `!*` `!N` `!-N` `!prefix`, `history N`, `history | grep`, giữ 10000 lệnh (`[history] size`).
- **curl** — tự bỏ chế độ đẹp khi dùng `-o/-O/-N/-v/-w`, nhận stdin, giữ nguyên output nhị phân; `[ui] pretty_curl = false` để tắt.

### Đã sửa

- **Ctrl-C khi lệnh đang chạy giết luôn jaksh** — giờ shell không bao giờ chết vì Ctrl-C / Ctrl-Z.
- `$?` sai khi nhiều lệnh trên cùng dòng (`false; echo $?` in `0`).
- `cmd & cmd2` báo lỗi cú pháp.
- Paste lệnh `curl … \` nhiều dòng có dòng thụt lề sinh đối số rỗng ("blank argument").
- `jaksh -c 'exit'` in "tạm biệt" ra stdout; `echo cmd | jaksh` hiện banner.
- `\*` vẫn bị glob.

### Thay đổi hành vi (như bash)

- **`$var` và `$(…)` không nằm trong nháy được tách từ** theo `$IFS`. Đường dẫn có dấu cách cần nháy: `cd "$(dirname "$f")"`.
- **Biến gán thường không còn tự export** sang lệnh con — dùng `export X=…` hoặc mục `[env]` trong `.jakshrc.toml`.
- `cd` / gán biến bên trong `$(…)` hoặc pipeline không ảnh hưởng shell chính.
- **Script lỗi cú pháp** chạy phần trước lỗi rồi dừng với exit 2, báo đúng dòng (trước đây chạy tiếp từng dòng). `.jakshrc` vẫn bỏ qua dòng lỗi và chạy tiếp.
- Ctrl-R mở bộ tìm fuzzy thay cho tìm kiếm tuần tự của readline.
- Lịch sử chuyển sang `~/.config/jaksh/history.jsonl` — lịch sử cũ được tự nhập lần đầu, file cũ giữ nguyên.

### Tài liệu & kiểm thử

- `docs/bash-gap-audit.md` — so sánh chi tiết với bash và tiến độ từng đợt.
- `tests/bash-compat/` — 235 case đối chiếu với bash + kiểm thử tương tác qua pty (Ctrl-C/Ctrl-Z, REPL, lịch sử, chạy lồng trong bash).

---

## [v1.0.11] — `eval` + command substitution `$(...)` / backticks

### Đã thêm

- **Command substitution** — thay thế `$(lệnh)` và `` `lệnh` `` bằng stdout của lệnh, dùng được ở mọi vị trí trong dòng lệnh: tham số, ghép chuỗi (`prefix_$(cmd)_suffix`), đích redirect (`> $(cmd)`), và trong pipeline. Hỗ trợ **lồng nhau** `$(a $(b))`, `$(...)` bên trong nháy kép `"..."` (giữ nguyên khoảng trắng), và bỏ qua ngoặc `)` nằm trong nháy bên trong. Nháy đơn giữ nguyên `$(...)` như chuỗi thường. Stdout được thu bằng cách hoán đổi fd stdout sang **file tạm** (không dùng pipe) nên không kẹt khi output lớn hơn buffer.
- **`eval`** — builtin nối các tham số bằng dấu cách rồi phân tích + thực thi như một dòng lệnh trong **chính shell hiện tại** (phép gán / `cd` bên trong có hiệu lực). Nhờ đó chạy được các script khởi tạo phổ biến, ví dụ `eval "$(brew shellenv)"`, `eval "$(zoxide init jaksh)"`.

### Ghi chú

- `$(...)` chạy **in-process** (không fork subshell) — side effect như `cd` / gán biến bên trong sẽ ảnh hưởng shell cha. Đủ dùng cho các lệnh đọc/in dữ liệu (`brew shellenv`, `git rev-parse`, `date`, …). Kết quả **không bị tách từ**, nhất quán với cách shell vốn xử lý `$VAR`. Chưa hỗ trợ tham số mở rộng `${VAR:-default}` / `${VAR+alt}`.

---

## [v1.0.10] — `jak news`: tin tức + AI phân loại & tóm tắt

### Đã thêm

- **`jak news`** — crawl tin từ các nguồn RSS uy tín rồi dùng AI (Claude) phân loại theo chủ đề và tóm tắt 2–3 ý chính mỗi bài, hiển thị gọn ngay trong terminal:
  - **Lệnh:** `jak news` (xem tin, tự crawl + tóm tắt nếu cache đã cũ) · `jak news refresh` (ép làm mới) · `jak news <chủ-đề>` (lọc, vd `jak news cong-nghe`) · `jak news <số>` (chi tiết 1 bài + link) · `jak news sources` (xem nguồn + cấu hình) · `jak news help`.
  - **Crawl** qua `curl` (parser RSS/Atom tự viết, không thêm dependency); xử lý CDATA, thực thể HTML, nhiều định dạng ngày (RFC 2822/3339 và định dạng US của vài báo). Dedup theo link, chia hạn ngạch đều giữa các nguồn để đa dạng.
  - **AI** gọi `POST /v1/messages` (mặc định `claude-haiku-4-5`) với **structured output** — gộp nhiều bài trong 1 request nên rẻ; prompt-cache trên system prompt. Phân loại vào 1 trong các chủ đề: Thời sự / Thế giới / Kinh tế / Công nghệ / Khoa học / Thể thao / Giải trí / Sức khỏe / Giáo dục / Khác.
  - **API key do bạn cung cấp** qua env `ANTHROPIC_API_KEY` (ưu tiên) hoặc `[news] api_key`. Thiếu key vẫn crawl & xem tin thô (mô tả gốc), chỉ bỏ phần AI — không bao giờ chặn.
  - **Cache** tại `~/.config/jaksh/news-cache.json` với TTL (`ttl_minutes`, mặc định 30) — không gọi AI lại trong khoảng còn tươi, tránh tốn tiền ngầm. AI chỉ chạy khi bạn chủ động gọi và cache đã hết hạn (không có daemon nền).
  - Cấu hình qua section `[news]` trong `~/.jakshrc.toml`: `sources`, `max_items` (mặc định 20), `ttl_minutes`, `model`, `ai` (bật/tắt AI), `api_key`.

### Tài liệu

- README + `examples/jakshrc.toml`: thêm mục `jak news` và docs section `[news]`.

---

## [v1.0.9] — Tự thông báo & hỏi cập nhật khi có bản mới

### Đã thêm

- **Tự kiểm tra & thông báo phiên bản mới** — mỗi client tự phát hiện khi có bản JakShell mới và thông báo, không cần bạn đi báo từng máy. Việc gọi mạng (`git ls-remote` tới repo nguồn) **chạy NỀN** nên không bao giờ làm chậm lúc mở shell; thông báo hiện ở lần mở kế tiếp:
  - **Hỏi cập nhật 1 lần cho mỗi version** ngay tại client: `[y] có` (chạy `jak self-update` luôn) · `[l/Enter] để sau` (im trong `remind_hours` rồi nhắc lại) · `[s] bỏ qua bản này` (im tới khi có bản mới hơn) · `[n] không` (chỉ im phiên này).
  - Cấu hình qua section `[update]` trong `~/.jakshrc.toml`: `check` (bật/tắt), `interval_hours` (mặc định 24 — tối thiểu giữa 2 lần gọi mạng), `remind_hours` (mặc định 8), `prompt` (`false` = chỉ in 1 dòng nhắc, không hỏi). Kết quả check lưu cache tại `~/.config/jaksh/update-check.json`.
  - Chỉ chạy khi shell thực sự tương tác (stdin/stdout là terminal) và có repo nguồn (`~/.config/jaksh/source-path`). Bỏ qua type-ahead (xả input trước khi hỏi) nên không nuốt nhầm lệnh bạn vừa gõ; offline/lỗi mạng vẫn lùi đúng nhịp `interval_hours`, không spawn lại mỗi lần mở shell; ghi cache atomic + tiến trình nền `setsid` tách khỏi terminal.

### Tài liệu

- README + `examples/jakshrc.toml`: thêm docs section `[update]` và phần "Tự động báo bản mới".

---

## [v1.0.8] — Tab completion thông minh cho git

### Đã thêm

- **Gợi ý branch / ref khi nhấn `Tab` trong lệnh git** — trước đây gõ `git push feat/` rồi `Tab` không ra gì; giờ shell hiểu ngữ cảnh từng subcommand và gợi ý đúng thứ cần (branch, remote, tag). Ví dụ chính: `git push feat/<Tab>` → liệt kê các nhánh `feat/create-api-list`, `feat/login`, … (lọc theo tiền tố đang gõ, branch không khớp bị bỏ qua). Cơ chế bám đúng pattern completion theo ngữ cảnh sẵn có (như `docker exec <Tab>` → tên container).
  - `git <Tab>` → tên subcommand phổ biến **+ alias bạn định nghĩa trong `git config`**.
  - `git checkout` / `switch` / `merge` / `rebase` / `cherry-pick` / `reset` / `log` / `diff` … → branch local + branch remote-tracking + tag.
  - `git push <Tab>` → remote rồi tới branch local; `git push origin <Tab>` → branch (refspec).
  - `git pull` / `fetch origin <Tab>` → branch phía remote đó (đã bỏ tiền tố `origin/`).
  - `git remote` / `stash` / `worktree <Tab>` → subcommand tương ứng; `git tag -d <Tab>` → tag.
  - Khôn ngoan với ngữ cảnh: đang gõ flag (`-x`) thì không chen ref; sau `--` trả về cho completion file; `git switch -c <tên mới>` không gợi ý nhánh cũ; chạy `git` đúng thư mục hiện tại của shell.
  - Lọc đúng con trỏ `origin/HEAD` (bị `for-each-ref` rút gọn thành `origin`) nên không còn `origin` trần lọt vào danh sách "remote branch".

---

## [v1.0.7] — Sửa `history` không hiện lệnh của phiên hiện tại

### Đã sửa

- **`history` chỉ hiện lịch sử cũ, không thấy lệnh vừa gõ** — builtin `history` đọc thẳng file `~/.config/jaksh/history`, nhưng rustyline chỉ ghi file này khi thoát shell sạch (Ctrl-D). Trong lúc phiên đang chạy, lệnh vừa gõ chỉ nằm trong bộ nhớ nên `history` luôn in lại ảnh chụp của **lần thoát trước** — không bao giờ thấy lệnh mới. Kèm theo, dòng `#V2` (header định dạng file của rustyline) bị in nhầm thành "lệnh số 1", và entry nhiều dòng hiện ra `\n` đã escape.
  - Giờ `history` đọc từ lịch sử trong bộ nhớ của phiên (nạp từ file lúc khởi động **+** mọi lệnh vừa gõ), cập nhật theo thời gian thực, đã giải mã `#V2` / `\n`. Đồng bộ đúng quy tắc bỏ trùng liên tiếp + bỏ dòng mở đầu bằng dấu cách với `↑` / `Ctrl-R`.

### Đã thêm

- **Lưu lịch sử tăng dần (append từng lệnh)** — mỗi lệnh được ghi ngay ra file thay vì chỉ lúc thoát, nên lịch sử sống sót cả khi shell bị `kill` hoặc terminal đóng đột ngột, không chỉ khi thoát bằng Ctrl-D. Không ghi trùng: `append` chỉ thêm entry mới, nên `save` lúc thoát thành no-op.

---

## [v1.0.6] — Tách khối lệnh trong REPL

### Đã thêm

- **Tách khối lệnh trong REPL** — trước mỗi prompt mới (trừ prompt đầu tiên sau banner) in 1 dòng trống để khối lệnh + output trước đó tách biệt hẳn với lệnh tiếp theo, scroll lại lịch sử không còn dính sát nhau. Cấu hình qua section `[ui]` trong `~/.jakshrc.toml`:
  - `blank_line = true` (mặc định) — dòng trống giữa các khối. `false` = prompt sát nhau như bash/zsh truyền thống.
  - `separator = "line"` — kẻ thêm đường mờ ngang hết chiều rộng terminal giữa các khối, phân biệt rạch ròi từng lệnh (mặc định `"none"`).
  - Khoảng cách in ra **trước** khi rustyline vẽ prompt (không nhét `\n` vào prompt template) nên completion / redraw / multi-line không bị ảnh hưởng.

### Tài liệu

- README + `examples/jakshrc.toml`: thêm docs section `[ui]`.

---

## [v1.0.5] — `exec` + `VAR=val cmd`: làm login shell cho session đồ hoạ

### Đã thêm

- **Builtin `exec`** — `exec <cmd> [args...]` thay thế tiến trình shell bằng lệnh mới (POSIX `execve`). Bắt buộc để JakShell làm login shell trên desktop Linux: GDM/Xsession khởi động session đồ hoạ qua `$SHELL -c "exec <session>"` — thiếu `exec` thì session chết ngay sau khi xác thực. Redirect áp vào fd trước khi exec nên process mới kế thừa nguyên. `exec` không có args là no-op (shell chạy tiếp, giống bash). Lệnh không tồn tại → exit 127, không chạy được → 126.
- **Phép gán biến đứng đầu lệnh (bash-style)** — `VAR=val cmd args` set biến môi trường **chỉ cho lệnh đó**: hoạt động với lệnh ngoài, từng lệnh trong pipeline, và cả builtin (builtin chạy xong tự khôi phục giá trị cũ; riêng `exec` thì env đi theo process mới). `VAR=val` đứng một mình → set biến shell. Tên biến phải là identifier hợp lệ (`[A-Za-z_][A-Za-z0-9_]*`) — `ls A=1` thì `A=1` vẫn là argument bình thường, `=foo` / `1AB=x` không bị nhận nhầm.
  - Hai tính năng kết hợp cho đúng kịch bản GDM thật: `GNOME_SHELL_SESSION_MODE=ubuntu exec gnome-session --session=ubuntu`.

---

## [v1.0.4] — Paste nhiều dòng + docker completion + format curl

### Đã thêm

- **Tab completion cho docker/podman** — `docker exec -it <Tab>` gợi ý container đang chạy (`docker ps`); `start/rm/inspect` gợi ý mọi container kể cả đã dừng (`docker ps -a`); `run/rmi/tag` gợi ý image. Subcommand nhận nhiều container (`stop a b c`) gợi ý ở mọi vị trí. Đang gõ flag (`-it`) thì không gợi ý. Icon `🐳` phân biệt container/image. Docker không cài / không có container → rơi về path completion như cũ.
- **Auto-format response của `curl`** — chạy `curl` tương tác sẽ thấy đường ngăn cách `── HTTP 200 · application/json · 233 ms ──` tách phần lệnh với phần response (status xanh/vàng/đỏ theo 2xx/3xx/4xx-5xx), body JSON được indent + tô màu (key cyan, string xanh, số vàng, bool/null magenta), giữ nguyên thứ tự field của API. Body không phải JSON in nguyên si. Tự inject `-sS` để tắt progress meter nhưng vẫn hiện lỗi.
  - Chỉ bật khi stdout là TTY, không pipe / redirect / chạy nền — `curl | jq`, `curl > file`, script/CI vẫn nhận raw output, không vỡ gì.

### Đã sửa

- **Paste nhiều dòng bị gộp thành 1 lệnh** — lexer coi `\n` là whitespace nên paste `cd /tmp` + `ls` chạy thành `cd /tmp ls`. Giờ xuống dòng = dấu phân tách lệnh (như `;`); newline trong nháy đơn/kép vẫn giữ nguyên.
- **`\` cuối dòng (line continuation)** — lệnh nhiều dòng kiểu `curl ... \` từng vỡ thành rác `\n--header` khiến curl báo "Malformed input to a URL". Giờ `\` + xuống dòng = nối dòng (cả ngoài nháy lẫn trong nháy kép), giống bash.
- Comment `#` chỉ bỏ qua tới hết dòng — không còn nuốt các dòng phía sau khi paste nhiều dòng.
- Dòng trống / `;` thừa / `;;` không còn báo lỗi "lệnh trống".
- Paste nhiều dòng lưu **mỗi dòng thành 1 entry lịch sử riêng** (gọn cho `↑` / `Ctrl-R`) thay vì 1 khối có `\n` ở giữa.

---

## [v1.0.3] — Tương thích VSCode + markdown render

### Đã thêm

- **CLI args bash-compatible** — `jaksh -c "cmd"` chạy 1 lệnh rồi exit (tắt banner / greeting / timing / history); kèm `-l/--login`, `-i/--interactive`, `-V/--version`, `-h/--help`, positional script file, `--` separator. Đủ để JakShell làm shell trong **VSCode**, task runner, CI, login shell.
- **Curl one-liner install** — `bootstrap.sh` clone repo + chạy `install.sh --yes`. Tuỳ chỉnh qua `JAKSH_DIR / JAKSH_REF / PREFIX`. Hỗ trợ cả `wget`.
- **Markdown → ANSI renderer** (`src/markdown.rs`) — `jak version` / `jak version all` render CHANGELOG đẹp: headings màu, bullet `•`, inline code, bold, code fence với prefix `│`, link `[text](url)`. Iterate UTF-8 char để diacritics Việt không bị phá.

### Đã sửa

- `examples/jakshrc`: dòng `alias ..=cd ..` thiếu nháy kép — từ `..` thứ 2 bị parse thành arg query nên alias builtin in `alias ..='cd'` ra **stdout**, làm bẩn output của `jaksh -c`. Đổi thành `alias ..="cd .."` + comment cảnh báo.

### Tài liệu

- README "Cài đặt" — section curl one-liner + env vars + `wget` variant.
- README "Đặt làm shell mặc định" — guide 3 bước, kiểm tra `dscl`/`$SHELL`, khôi phục zsh/bash, bảng troubleshooting 5 case (PAM, terminal override, lỗi config, TTY recovery).
- Banner tip mới: `jak help` / `explain` thay cho tip về `~/.jakshrc.toml`.

---

## [v1.0.2] — i18n + trải nghiệm gõ lệnh thông minh

### Đã thêm

- **🌐 i18n 6 ngôn ngữ** — `vi / en / kr / jp / cn / th`. Lệnh `jak lang <code>` đổi & lưu vĩnh viễn vào `~/.config/jaksh/language`.
  - **Toàn bộ 106 entry `explain`** đã được dịch (summary + flags + examples + note) — tổng hơn 5000 chuỗi.
  - Triết lý: thuật ngữ dev (PID, branch, permissions, …) giữ nguyên tiếng Anh; chỉ prose là dịch.
- **Inline autosuggest** (fish-style ghost text) — gõ vài ký tự thấy gợi ý mờ ngay sau cursor, nhấn `→` để chấp nhận. Nguồn: history → builtin → alias → `jak`.
- **Tab completion list-mode** — Tab lần 1 in danh sách candidates + complete common prefix; Tab tiếp theo cycle qua từng option (bash/zsh style).
- **Icon trong tab completion** — `⚙ builtin · ↪ alias · 🔖 bookmark · ★ jak utility · $ PATH · 📁 dir · 📄 file · ▶ exec` để phân biệt nhanh.
- **Context-aware path completion** — `cd Ca<Tab>` chỉ folders; lệnh khác vẫn hiện cả files + folders.
- **Hint khi lệnh fail** — sau exit != 0 in giải thích mã (`126 = thiếu quyền x`, `137 = SIGKILL OOM`, `139 = segfault`, …) + gợi ý `--help` hoặc `chmod +x`. Skip cho lệnh non-zero-by-design (grep/test/diff/false/…).
- **`ls` tự tô màu mặc định** — set `CLICOLOR/LSCOLORS/LS_COLORS` env + alias `ls -Gp` (macOS) / `ls --color=auto -p` (Linux). Thư mục bold blue + `/` cuối, file mặc định, executable green, symlink cyan.

### Đã sửa

- Bug normalize tên explain với ký tự `/` (vd `docker stop / start / restart`) khiến i18n key không khớp → toàn bộ rơi về tiếng Việt. Đã fix: `normalize_name()` mới thay mọi ký tự không phải alphanumeric/'-' bằng `_`.
- Bug i18n thiếu `summary` cho 35 lệnh (uptime, who, git subs, docker subs, …) — đã bổ sung.

### Cấu hình mới

```toml
[timing]
show_hint = true        # in hint sau lệnh fail (default true)
```

```bash
~/.config/jaksh/language    # lưu mã ngôn ngữ đã chọn (vi/en/kr/jp/cn/th)
```

---

## [v1.0.1] — Tự cập nhật & thông tin version

### Đã thêm

- **`jak version`** — in thông tin chi tiết phiên bản: tag git, commit SHA, commit date, build date (UTC), rustc, target triple, tác giả, link repo. Kèm luôn section CHANGELOG mới nhất.
- **`jak version all`** — như trên + toàn bộ CHANGELOG (nhúng vào binary qua `include_str!`).
- **`jak self-update`** (alias: `jak upgrade`, `jak selfupdate`) — tự `git pull --rebase` ở thư mục source rồi chạy `./install.sh --yes`. Sau khi xong tự hiện section CHANGELOG mới.
- **`install.sh`** lưu đường dẫn source vào `~/.config/jaksh/source-path` để `jak self-update` biết nơi pull.
- **`build.rs`** mở rộng: nhúng thêm `JAKSH_COMMIT_HASH`, `JAKSH_COMMIT_DATE`, `JAKSH_BUILD_DATE`, `JAKSH_RUSTC` vào binary.

### Đã sửa

- `install.sh` thiếu định nghĩa `SCRIPT_DIR` ở phiên bản rewrite trước — đã thêm lại.

### Tài liệu

- README có section "Cập nhật bản mới" với 2 cách (tự động qua `jak self-update`, hoặc thủ công).

---

## [v1.0.0] — Phát hành đầu tiên 🎉

> Bản chính thức đầu tiên của **JakShell** — một shell viết bằng Rust cho macOS & Linux, vừa giữ cú pháp POSIX vừa thêm bộ công cụ tiếng Việt thân thiện cho cả developer và người dùng phổ thông.

### Điểm nổi bật

- ⚡ **Nhanh & gọn**: binary release ~1.4 MB, startup ~10 ms.
- 🇻🇳 **Lowtech-friendly**: trợ giúp / lỗi / chú thích bằng tiếng Việt — thuật ngữ kỹ thuật giữ nguyên gốc.
- 📚 **`explain`** — học 70+ lệnh Unix với usage / tham số / ví dụ + chú thích giá trị output thật.
- 🎨 **`--jak`** — tô màu + format lại output cho ls / ps / df / du / git.
- 🔖 **`bookmark`** — đặt tên cho lệnh dài, gọi qua `jak <tên>`.
- 🧰 **`jak <…>`** — 10+ tiện ích: clean, backup, update, find, open, sysinfo, ip, weather, theme, git.
- 🌳 **Smart git prompt** — branch, dirty `*`, ahead `↑N`, behind `↓N`, stash `⚑N`, state `MERGE/REBASE/PICK`.
- 🎭 **17 theme** dựng sẵn, có lưu lựa chọn vĩnh viễn.
- 🙋 **Greeting** theo giờ tiếng Việt + mẹo ngẫu nhiên khi mở shell.
- ⏱ **Timing** — `⏱ X ms` sau mỗi lệnh, đỏ khi exit code != 0.
- 💡 **Did-you-mean** — gợi ý lệnh đúng khi gõ sai.

---

### Đã thêm

#### Shell core (POSIX-compatible)
- Cú pháp: `|`, `&&`, `||`, `;`, `&`, `>`, `>>`, `<`, `2>`, `2>>`, `&>`
- Biến: `$VAR`, `${VAR}`, `$?`; tilde `~`; glob `* ? [abc]`
- Quote: `'...'` (literal) và `"..."` (cho phép `$VAR`); **POSIX-correct**: quote chặn glob expansion
- Job nền & quản lý job: `&`, `jobs`, `fg`, `bg`, `kill`
- 23 builtin: `cd`, `pwd`, `exit`, `export`, `unset`, `alias`, `unalias`, `set`, `echo`, `source`, `.`, `history`, `jobs`, `fg`, `bg`, `kill`, `help`, `?`, `which`, `true`, `false`, `explain`, `bookmark`
- Redirect hoạt động cho cả builtin (qua `dup2`)
- Mở rộng alias 1 cấp (giống bash)

#### `explain` — chú thích lệnh
- **70+ lệnh** được chú thích với format thống nhất: tóm tắt + cú pháp + tham số + ví dụ + ghi chú
- **Live annotation** cho `ls -l`, `ps`, `df`, `du`, `free` — parse output thật và chú thích từng giá trị (decode permissions, map header với row đầu)
- **`skip_run`** cho các lệnh destructive (`rm`, `mv`, `chmod`, `kill`, …) — chỉ in legend, không tự chạy
- Nhóm theo chủ đề trong `explain list`:
  - Điều hướng, file management, viewing, text filter, process, disk, mạng, archive, system, **Git** (26 sub), **Docker** (20 sub), **SSH family**

#### `--jak` — pretty output
- `ls -la --jak`: permissions tô từng ký tự, icon dir/exec/symlink, size theo đơn vị
- `ps aux --jak`: USER màu theo root/user, PID cyan, %CPU/%MEM theo ngưỡng (xanh→vàng→đỏ), STAT theo trạng thái
- `df -h --jak`: Use% xanh→vàng→đỏ (≥50/75/90), size theo unit, mount path xanh
- `du -sh --jak`: căn cột size, thư mục bold blue
- `git status --jak`: bố cục theo section (Staged / Modified / Untracked / Conflict) + icon `✎ + ✗ ⚠`
- `git branch --jak`: `●` đánh dấu branch hiện tại

#### `jak <…>` — bộ tiện ích
- `jak clean [--dry]` — xoá file tạm / cache
- `jak backup <thư_mục>` — nén `.tar.gz` với tên kèm ngày-giờ
- `jak update` — auto-detect & chạy `brew / port / apt / dnf / pacman / zypper / apk`
- `jak find` — tìm tự nhiên: `file / dir / text / big / recent / empty`, hỗ trợ `in` / `trong`, glob hoặc substring
- `jak open` — **101 app alias** (chrome / vscode / slack / zalo / figma / postman / …) + **10 URL alias** (github / chatgpt / claude / gmail / …); macOS dùng `open -a`, Linux spawn detached
- `jak sysinfo` — OS, CPU, RAM, đĩa
- `jak ip` — IP nội bộ + public, thử nhiều fallback (`ipconfig / hostname / ip / curl / wget`)
- `jak weather [tp]` — thời tiết qua wttr.in
- `jak theme <name>` — **17 theme** dựng sẵn (default, ocean, forest, sunset, mono, dracula, nord, monokai, solarized, gruvbox, tokyo-night, catppuccin, rose-pine, cyberpunk, retro, paper, light) — **lưu lựa chọn** vào `~/.config/jaksh/theme`
- `jak git <…>` — 9 shortcut: `save`, `wip`, `sync`, `publish`, `amend`, `uncommit`, `undo`, `unstage`, `clean-branches`
- `jak <bookmark>` — chạy bookmark đã đặt

#### `bookmark` builtin
- `bookmark <name> <cmd ...>` — tạo / cập nhật
- `bookmark` / `bookmark list` — liệt kê
- `bookmark show <name>` / `bookmark del <name>` — xem / xoá
- Lưu tại `~/.config/jaksh/bookmarks.toml`
- Hỗ trợ shell syntax đầy đủ (pipe, redirect, biến) — chạy qua lexer/parser/executor
- Hiện trong `jak help` để dễ nhớ

#### Smart git prompt
- 1 lần gọi `git status --branch --porcelain=v2` — lấy mọi thông tin
- Hiển thị: branch (cyan, magenta nếu detached), dirty `*` (vàng), conflict `⚠N` (đỏ), ahead `↑N` (xanh), behind `↓N` (đỏ), stash `⚑N` (tím)
- State: `MERGE / REBASE / PICK / REVERT / BISECT` đọc từ `.git/`

#### Trải nghiệm khởi động
- **Greeting** theo giờ tiếng Việt: 🌅 sáng / ☀️ trưa / 🌤 chiều / 🌆 tối / 🌙 đêm khuya
- Tên user + Thứ Hai…Chủ Nhật + ngày + giờ
- **Tip ngẫu nhiên** từ pool 15 mẹo, đổi mỗi lần mở
- Cấu hình bật/tắt từng phần qua `[greeting]`

#### Banner thông tin (mới ở `?` / `jak` / `explain`)
- Tên + version (git describe) + tagline
- Liệt kê tính năng chính
- Credit: **Developed by Jarvis Phong Tran**
- URL repo

#### Timing display
- `⏱ X µs / ms / s / m+s / h+m+s` sau mỗi lệnh (in stderr, không phá pipe)
- Đỏ kèm `✗ exit N` khi exit code khác 0
- Cấu hình `[timing]`: enabled, threshold_ms, show_status

#### Did-you-mean
- Jaro-Winkler distance, ngưỡng 0.86
- Bỏ qua namespace nội bộ (`jak`, `explain`)
- Triggered khi exit code = 127 hoặc lỗi parse

#### Defensive command checks
- `has_cmd()` helper kiểm tra binary trên PATH
- Tin nhắn lỗi vàng tiếng Việt khi thiếu deps
- `try_run` cho thông tin phụ — báo "↳ bỏ qua: X không có" thay vì crash
- `jak update` chỉ list package manager đúng OS (macOS: brew/port; Linux: apt/dnf/pacman/zypper/apk/brew)

#### Tab completion
- Builtin, alias, PATH binary
- `jak <Tab>` → subcommands
- `bookmark <Tab>`, `explain <Tab>`, `jak find <Tab>`, `jak git <Tab>`
- `--jak` gợi ý cho ls/ps/df/du/git
- Path completion thông thường

#### Cấu hình
- `~/.jakshrc.toml` — TOML: `prompt`, `[theme]`, `[timing]`, `[greeting]`, `[aliases]`, `[env]`
- `~/.jakshrc` — script khởi động (shell syntax)
- `~/.config/jaksh/theme` — theme đã chọn qua `jak theme`
- `~/.config/jaksh/bookmarks.toml` — bookmark
- `~/.config/jaksh/history` — lịch sử lệnh

#### Installer (`install.sh`)
- Auto-detect OS + package manager
- Tự source `~/.cargo/env` nếu rustup đã cài
- Cài Rust qua rustup nếu thiếu (có xác nhận)
- Cài runtime deps qua pkg manager: `git`, `curl`, `tar` (bắt buộc); `ripgrep` (cải thiện `jak find text`); `xdg-utils` (Linux, cho `jak open`)
- Cờ: `--yes`, `--no-deps`, `--prefix <path>`
- Idempotent — chạy lại không cài lại gói đã có
- PATH check + hướng dẫn next steps

#### Build system
- `build.rs` đọc `git describe --tags --always --dirty=-dirty` → biến `JAKSH_VERSION`
- Hiển thị trong welcome banner & `jak help`
- Fallback `CARGO_PKG_VERSION` nếu không có git

---

### Yêu cầu hệ thống

- **macOS** (Intel hoặc Apple Silicon) hoặc **Linux** (Debian/Ubuntu/Fedora/Arch/openSUSE/Alpine)
- **Rust** ≥ 1.70 (sẽ tự cài qua rustup nếu chưa có)
- Tuỳ chọn: `git`, `tar`, `curl`, `ripgrep`, `xdg-utils` (Linux) — `install.sh` sẽ tự cài

### Cài đặt

```bash
git clone https://github.com/mockingbitch/jakshell.git
cd jakshell
./install.sh
```

Cài hết deps không hỏi:
```bash
./install.sh --yes
```

Đổi nơi cài binary:
```bash
PREFIX=/usr/local/bin ./install.sh
```

### Đặt làm shell mặc định

```bash
echo "$HOME/.local/bin/jaksh" | sudo tee -a /etc/shells
chsh -s "$HOME/.local/bin/jaksh"
```

### Bắt đầu

```bash
?                       # banner + trợ giúp
jak                     # tất cả tiện ích jak
explain                 # các lệnh đã có chú thích
explain ls -la          # ví dụ thực tế
ls -la --jak            # output đẹp
jak theme list          # chọn giao diện
```

### Bộ thông số

- Binary release: **~1.4 MB**
- Startup: **~10 ms**
- Memory baseline: ~5 MB
- Dependencies (Cargo): rustyline, crossterm, anyhow, dirs, shellexpand, glob, nix, libc, serde, toml, chrono, strsim, which

---

### Cảm ơn

- **Tác giả & maintainer**: Jarvis Phong Tran ([@mockingbitch](https://github.com/mockingbitch))
- Cảm ơn dự án **rustyline** đã cho line editor nền tảng vững chắc.
- Cảm ơn hệ sinh thái **Rust** đã làm CLI phát triển trở nên dễ chịu.

---

[v1.0.5]: https://github.com/mockingbitch/jakshell/releases/tag/v1.0.5
[v1.0.4]: https://github.com/mockingbitch/jakshell/releases/tag/v1.0.4
[v1.0.3]: https://github.com/mockingbitch/jakshell/releases/tag/v1.0.3
[v1.0.2]: https://github.com/mockingbitch/jakshell/releases/tag/v1.0.2
[v1.0.1]: https://github.com/mockingbitch/jakshell/releases/tag/v1.0.1
[v1.0.0]: https://github.com/mockingbitch/jakshell/releases/tag/v1.0.0

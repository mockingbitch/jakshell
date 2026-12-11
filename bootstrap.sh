#!/usr/bin/env bash
# JakShell bootstrap — cài bản dựng sẵn (không cần Rust); không có bản cho máy
# này thì clone repo + chạy install.sh để build từ source.
#
# Dùng:
#   curl -fsSL https://raw.githubusercontent.com/mockingbitch/jakshell/master/bootstrap.sh | bash
#
# Biến môi trường tuỳ chỉnh:
#   PREFIX             nơi cài binary (default: ~/.local/bin)
#   JAKSH_VERSION_TAG  bản cần cài (vd v1.2.0; default: bản phát hành mới nhất)
#   JAKSH_FROM_SOURCE  =1 → bỏ qua bản dựng sẵn, luôn build từ source
#   JAKSH_DIR          nơi clone repo khi build từ source (default: ~/.jakshell)
#   JAKSH_REPO         URL repo (default: https://github.com/mockingbitch/jakshell.git)
#   JAKSH_REF          branch/tag cần checkout khi build từ source (default: master)

set -eu

if [ -t 1 ]; then
    G="\033[32m"; Y="\033[33m"; R="\033[31m"; C="\033[36m"
    D="\033[2m";  B="\033[1m";  X="\033[0m"
else
    G=""; Y=""; R=""; C=""; D=""; B=""; X=""
fi

msg()  { printf "${C}▸${X} %b\n" "$*"; }
ok()   { printf "${G}✓${X} %b\n" "$*"; }
warn() { printf "${Y}⚠${X} %b\n" "$*" >&2; }
fail() { printf "${R}✗${X} %b\n" "$*" >&2; }

has() { command -v "$1" >/dev/null 2>&1; }

JAKSH_DIR="${JAKSH_DIR:-$HOME/.jakshell}"
JAKSH_REPO="${JAKSH_REPO:-https://github.com/mockingbitch/jakshell.git}"
JAKSH_REF="${JAKSH_REF:-master}"

msg "JakShell bootstrap"
msg "  repo: ${B}${JAKSH_REPO}${X}  ${D}(${JAKSH_REF})${X}"
msg "  dir:  ${B}${JAKSH_DIR}${X}"

# ─── 0) Thử bản dựng sẵn từ GitHub Releases ──────────────────────────────────
RELEASES="${JAKSH_REPO%.git}/releases"
PREFIX="${PREFIX:-$HOME/.local/bin}"

detect_target() {
    case "$(uname -s)-$(uname -m)" in
        Linux-x86_64)           echo x86_64-unknown-linux-gnu ;;
        Linux-aarch64|Linux-arm64) echo aarch64-unknown-linux-gnu ;;
        Darwin-x86_64)          echo x86_64-apple-darwin ;;
        Darwin-arm64)           echo aarch64-apple-darwin ;;
        *) return 1 ;;
    esac
}

sha256_of() {
    if has sha256sum; then sha256sum "$1" | cut -d' ' -f1
    elif has shasum; then shasum -a 256 "$1" | cut -d' ' -f1
    else return 1
    fi
}

install_binary() {
    has curl && has tar || { warn "Thiếu curl/tar — chuyển sang build từ source."; return 1; }
    target="$(detect_target)" || { warn "Chưa có bản dựng sẵn cho $(uname -s)/$(uname -m)."; return 1; }
    asset="jaksh-${target}.tar.gz"
    if [ -n "${JAKSH_VERSION_TAG:-}" ]; then
        url="$RELEASES/download/$JAKSH_VERSION_TAG/$asset"
    else
        url="$RELEASES/latest/download/$asset"
    fi
    tmp="$(mktemp -d)"
    msg "Tải bản dựng sẵn ${B}${asset}${X}…"
    if ! curl -fsSL --max-time 120 -o "$tmp/$asset" "$url" || ! curl -fsSL --max-time 30 -o "$tmp/$asset.sha256" "$url.sha256"; then
        warn "Không tải được bản dựng sẵn (chưa phát hành cho máy này?)."
        rm -rf "$tmp"; return 1
    fi
    # Sai checksum = file hỏng / bị thay → dừng hẳn, không âm thầm cài bản khác.
    want="$(cut -d' ' -f1 < "$tmp/$asset.sha256")"
    got="$(sha256_of "$tmp/$asset")" || { warn "Không có sha256sum/shasum để kiểm tra file tải về."; rm -rf "$tmp"; return 1; }
    if [ "$want" != "$got" ]; then
        fail "SHA-256 không khớp cho $asset — huỷ cài đặt."
        rm -rf "$tmp"; exit 1
    fi
    ok "SHA-256 khớp"
    tar -xzf "$tmp/$asset" -C "$tmp"
    # glibc của máy cũ hơn bản build → binary không chạy được: quay về build từ source.
    if ! "$tmp/jaksh" --version >/dev/null 2>&1; then
        warn "Bản dựng sẵn không chạy được trên máy này (glibc cũ?)."
        rm -rf "$tmp"; return 1
    fi
    mkdir -p "$PREFIX" "$HOME/.config/jaksh"
    # Ghi file mới rồi đổi tên (không ghi đè lên binary đang chạy).
    cp "$tmp/jaksh" "$PREFIX/.jaksh.new" && chmod 755 "$PREFIX/.jaksh.new" && mv -f "$PREFIX/.jaksh.new" "$PREFIX/jaksh"
    if [ "$(uname -s)" = "Darwin" ] && has codesign; then
        codesign --force --sign - "$PREFIX/jaksh" >/dev/null 2>&1 || true
    fi
    printf 'binary\n' > "$HOME/.config/jaksh/install-method"
    rm -f "$HOME/.config/jaksh/source-path"
    [ -e "$HOME/.jakshrc.toml" ] || cp "$tmp/examples/jakshrc.toml" "$HOME/.jakshrc.toml" 2>/dev/null || true
    [ -e "$HOME/.jakshrc" ] || cp "$tmp/examples/jakshrc" "$HOME/.jakshrc" 2>/dev/null || true
    version="$("$PREFIX/jaksh" --version 2>/dev/null || true)"
    rm -rf "$tmp"
    echo
    ok "${B}Đã cài ${version:-JakShell}${X} → ${C}${PREFIX}/jaksh${X}"
    case ":$PATH:" in
        *":$PREFIX:"*) ;;
        *) warn "${PREFIX} chưa nằm trong PATH — thêm: ${B}export PATH=\"$PREFIX:\$PATH\"${X}" ;;
    esac
    printf "Chạy thử:       ${C}jaksh${X}\n"
    printf "Cập nhật sau:   ${C}jak self-update${X}   ${D}(tải bản dựng sẵn mới nhất)${X}\n"
    printf "Đặt làm shell:  ${D}echo %s/jaksh | sudo tee -a /etc/shells && chsh -s %s/jaksh${X}\n" "$PREFIX" "$PREFIX"
    return 0
}

if [ "${JAKSH_FROM_SOURCE:-0}" != "1" ]; then
    if install_binary; then
        exit 0
    fi
    msg "Chuyển sang build từ source…"
fi

# ─── 1) git phải có sẵn ───────────────────────────────────────────────────────
if ! has git; then
    fail "Cần ${B}git${X} để clone source. Cài git rồi chạy lại."
    case "$(uname -s)" in
        Darwin) echo "  macOS: xcode-select --install   hoặc   brew install git" ;;
        Linux)  echo "  Debian/Ubuntu: sudo apt-get install -y git"
                echo "  Fedora/RHEL:   sudo dnf install -y git"
                echo "  Arch:          sudo pacman -S git" ;;
    esac
    exit 1
fi

# ─── 2) Clone hoặc cập nhật repo ──────────────────────────────────────────────
if [ -d "$JAKSH_DIR/.git" ]; then
    msg "Repo đã tồn tại — cập nhật bằng git pull…"
    git -C "$JAKSH_DIR" fetch --tags --quiet origin
    git -C "$JAKSH_DIR" checkout --quiet "$JAKSH_REF" 2>/dev/null || true
    git -C "$JAKSH_DIR" pull --rebase --quiet || warn "git pull có lỗi — vẫn tiếp tục với code hiện có."
    ok "Đã cập nhật ${B}${JAKSH_DIR}${X}"
elif [ -e "$JAKSH_DIR" ]; then
    fail "${JAKSH_DIR} đã tồn tại nhưng KHÔNG phải git repo."
    echo "  Đặt biến JAKSH_DIR để dùng đường dẫn khác:"
    echo "    JAKSH_DIR=\$HOME/somewhere/jakshell  curl -fsSL .../bootstrap.sh | bash"
    exit 1
else
    msg "Đang clone vào ${B}${JAKSH_DIR}${X}…"
    git clone --depth 1 --branch "$JAKSH_REF" "$JAKSH_REPO" "$JAKSH_DIR"
    ok "Đã clone"
fi

# ─── 3) Chạy install.sh trong repo ────────────────────────────────────────────
if [ ! -x "$JAKSH_DIR/install.sh" ]; then
    fail "Không thấy install.sh trong $JAKSH_DIR"
    exit 1
fi

msg "Chạy install.sh --yes…"
# Khi pipe qua bash (stdin không phải tty), tự bật --yes để không bị treo prompt.
INSTALL_ARGS="--yes"
[ -n "${PREFIX:-}" ] && INSTALL_ARGS="$INSTALL_ARGS --prefix $PREFIX"

# shellcheck disable=SC2086
"$JAKSH_DIR/install.sh" $INSTALL_ARGS

echo
ok "${B}Bootstrap xong!${X}"
echo
printf "Source repo:    ${C}%s${X}\n" "$JAKSH_DIR"
printf "Cập nhật sau:   ${C}jak self-update${X}   ${D}(hoặc: cd %s && git pull && ./install.sh)${X}\n" "$JAKSH_DIR"

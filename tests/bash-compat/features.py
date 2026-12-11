#!/usr/bin/env python3
"""Kiểm tra tính năng tương tác qua pty: OSC 7/133, prompt phải, prompt thu gọn,
abbreviation, completion spec TOML, hook precmd/preexec/chpwd, PROMPT_COMMAND,
tự nạp .jakenv + `jak trust`, `z`, `jak stats`, `jak ask`/`jak fix` khi thiếu key,
ngưỡng ⏱, chặn `source` file .toml, `jak reload`, phạm vi `jak clean --dry`, NO_COLOR.

    python3 features.py <jaksh>
"""
import os, pty, re, select, sys, tempfile, time
J=os.path.abspath(sys.argv[1]); HOME=tempfile.mkdtemp(prefix="home-")
os.makedirs(HOME+"/.config/jaksh/completions"); os.makedirs(HOME+"/proj/deep/alpha-dir"); os.makedirs(HOME+"/envd")
open(HOME+"/.jakshrc.toml","w").write('rprompt = "RP-{time}"\n[abbr]\ngs = "echo ABBR-EXPANDED"\n[ui]\nnotify_after_secs = 0\n')
open(HOME+"/.config/jaksh/completions/mytool.toml","w").write('flags=["--verbose"]\n[sub.deploy]\nargs=["staging","production"]\n')
open(HOME+"/envd/.jakenv","w").write("MY_AUTO_VAR=hello-env\n")
import fcntl,struct,termios
pid,fd=pty.fork()
if pid: fcntl.ioctl(fd,termios.TIOCSWINSZ,struct.pack("HHHH",40,120,0,0))
if pid==0:
    os.environ.update(HOME=HOME,TERM="xterm-256color")
    for k in ("XDG_CONFIG_HOME","ANTHROPIC_API_KEY","PROMPT_COMMAND"): os.environ.pop(k,None)
    os.chdir(HOME); os.execv(J,[J])
def raw(t):
    out=b"";end=time.time()+t
    while time.time()<end:
        r,_,_=select.select([fd],[],[],0.05)
        if r:
            try: out+=os.read(fd,65536)
            except OSError: break
    return out.decode(errors="replace")
def clean(s): return re.sub(r"\x1b\][^\x07\x1b]*(?:\x07|\x1b\\)|\x1b\[[0-9;?]*[A-Za-z]|\x1b[78]|\r","",s)
def send(s,t=0.8): os.write(fd,s.encode()); return raw(t)
res=[]
o=raw(2.5); res.append(("OSC 133;A + OSC 7 trước prompt","\x1b]133;A\x07" in o and "\x1b]7;file://" in o)); res.append(("OSC 133;B sau prompt","\x1b]133;B\x07" in o)); res.append(("rprompt hiện","RP-" in o))
o=send("echo hi\r"); res.append(("OSC 133;C/D","\x1b]133;C\x07" in o and "\x1b]133;D;0\x07" in o))
o=send("gs "); o+=send("tail\r"); res.append(("abbr bung khi gõ cách","\nABBR-EXPANDED tail" in clean(o)))
o=send("gs\r"); res.append(("abbr bung khi Enter","\nABBR-EXPANDED\n" in clean(o)))
o=send("echo gs \r"); res.append(("abbr không bung ở vị trí đối số","\ngs\n" in clean(o)))
o=send("abbr gco git checkout\r")+send("abbr\r"); res.append(("builtin abbr","gco" in clean(o) and "git checkout" in clean(o)))
o=send("mytool dep\t",1.0)+send(" st\t",1.0); res.append(("completion spec TOML","deploy staging" in clean(o))); send("\x15")
o=send("precmd() { echo PRECMD-RAN; }; preexec() { echo PREEXEC:$1; }\r")+send("true\r"); c=clean(o); res.append(("hook precmd/preexec","PRECMD-RAN" in c and "PREEXEC:true" in c))
send("unset -f precmd preexec\r")
o=send("PROMPT_COMMAND='echo PC-RAN'\r")+send("true\r"); res.append(("PROMPT_COMMAND","PC-RAN" in clean(o))); send("unset PROMPT_COMMAND\r")
o=send("cd envd\r"); c1=clean(o); o=send("jak trust\r")+send("echo v=$MY_AUTO_VAR\r"); c2=clean(o); o=send("cd ..\r")+send("echo v=[$MY_AUTO_VAR]\r"); c3=clean(o)
res.append(("autoenv: chưa trust thì không nạp","hello-env" not in c1 and "trust" in c1)); res.append(("autoenv: trust → nạp","v=hello-env" in c2)); res.append(("autoenv: rời thư mục → gỡ","v=[]" in c3))
send("cd proj/deep/alpha-dir\r"); send("cd ~\r"); o=send("z alpha\r")+send("pwd\r"); res.append(("z nhảy thư mục","/proj/deep/alpha-dir\n" in clean(o)))
send("cd ~\r"); o=send("jak stats\r",1.2); res.append(("jak stats chạy", "echo" in clean(o) or "cd" in clean(o)))
o=send("jak fix\r",1.5); res.append(("jak fix: không có lệnh lỗi","không có gì để sửa" in clean(o)))
o=send("jak ask liet ke file\r",1.5); res.append(("jak ask: báo thiếu API key","ANTHROPIC_API_KEY" in clean(o)))
o=send("chpwd() { echo CHPWD:$PWD; }\r")+send("cd /tmp\r"); res.append(("hook chpwd","CHPWD:/tmp" in clean(o))); send("unset -f chpwd; cd ~\r")
o=send("true\r"); res.append(("lệnh nhanh không in ⏱","⏱" not in clean(o)))
o=send("false\r"); res.append(("lệnh lỗi nhanh vẫn báo exit","✗ exit 1" in clean(o)))
o=send("source ~/.jakshrc.toml\r"); res.append(("source file .toml bị chặn","jak reload" in clean(o)))
open(HOME+"/.jakshrc.toml","w").write('rprompt = "RP2-{time}"\n')
o=send("jak reload\r",1.2)+send("\r"); res.append(("jak reload áp cấu hình mới","RP2-" in o))
TMP=tempfile.gettempdir(); dead=os.path.join(TMP,"jaksh-heredoc-999999999-0"); other=os.path.join(TMP,"notjaksh-%d"%os.getpid())
open(dead,"w").write("x"); open(other,"w").write("y")
o=clean(send("jak clean --dry\r",1.5)); res.append(("jak clean chỉ liệt kê file jaksh-*", "jaksh-heredoc-999999999-0" in o and "notjaksh-" not in o and os.path.exists(dead)))
os.remove(dead); os.remove(other)
send("export NO_COLOR=1\r"); o=send("jak help\r",1.2); res.append(("NO_COLOR: không còn mã màu", re.search(r"\x1b\[[0-9;]*m", o) is None and "jak" in clean(o)))
send("unset NO_COLOR\r")
os.kill(pid,9)
for n,c in res: print(("PASS" if c else "FAIL")+"  "+n)
ok=sum(c for _,c in res)
print(f"\n{ok}/{len(res)} PASS")
sys.exit(0 if ok==len(res) else 1)

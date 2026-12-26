"""CI only: drive the built programs through their control channel.

usage: python ai-exe-check.py OLD_DIR NEW_DIR OUT_DIR

OLD_DIR holds the previous release's writewaraq.exe, NEW_DIR the new package's WriteWaraq.exe. The previous program
writes its settings and a recent file; the new one opens over them. Then the new program opens, edits, saves, reopens,
undoes, exports, prints, and runs the AI panel: its clipboard steps, and when its page window shows or hides.

The runner only: it edits the hosts file, trusts a certificate of its own, sets the default printer and uses the
clipboard with invented text. The providers' names point at a page this script serves, so no provider page is loaded,
scripted or read. The licence is the licence library's own CI test mode (WARAQ_TEST=1 plus
the marker file next to the program), so this run says nothing about a real account.
"""

import ctypes
import datetime
import http.server
import json
import os
import shutil
import socket
import ssl
import subprocess
import sys
import threading
import time
import traceback
from ctypes import wintypes
from pathlib import Path

from PIL import ImageGrab

sys.stdout.reconfigure(encoding="utf-8", errors="replace")  # window titles are Arabic
sys.stderr.reconfigure(encoding="utf-8", errors="replace")
OLD, NEW, OUT = (Path(a).resolve() for a in sys.argv[1:4])
OUT.mkdir(parents=True, exist_ok=True)
PORT = 7981
TOKEN = "a1" * 32
SETTINGS = Path(os.environ["APPDATA"]) / "WriteWaraq"
PART = os.environ.get("PART", "main")  # main, close or state: see the workflow
PAGE_PROFILES = Path(os.environ["LOCALAPPDATA"]) / "Waraq" / "ai"
RESULTS = []
STARTS = []

FIRST = "The garden opens early and the gate stays green all morning."
REPLY = "A first invented reply for the replace step of this check."
AFTER = "A second invented reply for the insert step of this check."


FIRED = []  # the program logs in which the exit guard ended the process


def fired(name):
    for log in sorted(OUT.glob("log-*.txt")):
        if log.name not in FIRED and "ending it" in log.read_text(encoding="utf-8", errors="replace"):
            FIRED.append(log.name)
            RESULTS.append(("FAIL", f"the exit guard fired during {name!r} ({log.name})", ""))


def step(name, fn):
    """Runs one check; a failure is recorded and the rest still run."""
    try:
        seen = fn()
        RESULTS.append(("PASS", name, seen if isinstance(seen, str) else ""))
    except Exception as e:  # noqa: BLE001
        traceback.print_exc()
        RESULTS.append(("FAIL", name, str(e)[:600]))
        shot("fail-" + str(len(RESULTS)))
    print(f"{RESULTS[-1][0]}  {name}  {RESULTS[-1][2]}", flush=True)
    fired(name)


def shot(name):
    """A picture of the screen as it is now. The runner draws in software, so a frame can be seconds behind: two answers
    from the program mean a frame finished in between, then the screen (without the clock) has to stop changing."""
    try:
        for _ in range(2):
            call("ui.inspect", timeout=15)
    except Exception:  # noqa: BLE001
        pass  # no program running, or one that no longer answers: the screen as it stands
    time.sleep(2)
    seen, last = ImageGrab.grab(), time.time()
    began = time.time()
    while time.time() - began < 30:
        time.sleep(1)
        now = ImageGrab.grab()
        box = (0, 0, now.width, now.height - 60)
        if now.crop(box).tobytes() != seen.crop(box).tobytes():
            last = time.time()
        seen = now
        if time.time() - last >= 2:
            break
    seen.save(OUT / f"{name}.png")


def call(method, params=None, timeout=60):
    with socket.create_connection(("127.0.0.1", PORT), timeout=timeout) as s:
        f = s.makefile("rwb")
        for i, (m, p) in enumerate((("auth", {"token": TOKEN}), (method, params or {}))):
            f.write((json.dumps({"id": i, "method": m, "params": p}) + "\n").encode())
            f.flush()
            reply = json.loads(f.readline())
            if not reply.get("ok"):
                raise RuntimeError(f"{m} {p}: {reply.get('error')}")
        return reply.get("result")


def run(command, **params):
    return call("engine.execute", {"command": command, "params": params})


def text():
    return json.dumps(call("document.inspect"), ensure_ascii=False)


def wait(what, fn, seconds=30):
    end = time.time() + seconds
    last = None
    while time.time() < end:
        try:
            if fn():
                return
        except Exception as e:  # noqa: BLE001
            last = e
        time.sleep(0.5)
    raise RuntimeError(f"timed out: {what} ({last})")


def start(exe, *files):
    STARTS.append(exe)
    log = (OUT / f"log-{len(STARTS)}.txt").open("w", encoding="utf-8")
    env = {**os.environ, "RUST_LOG": "info"}
    p = subprocess.Popen([str(exe), "--control", str(PORT), "--control-token", TOKEN, *map(str, files)], stdout=log, stderr=log, env=env)
    wait("the control channel", lambda: call("ui.inspect") is not None, 180)
    time.sleep(3)
    return p


def close_dialogs():
    """Closes what the program opened on its own (the runner lacks a font, so it offers to get it), and says so."""
    for _ in range(4):
        open_now = call("ui.inspect").get("dialogs") or []
        if not open_now:
            return
        RESULTS.append(("NOTE", f"the dialog {open_now[0].get('key')!r} was open and was closed", ""))
        run("ui.closeDialog")
        time.sleep(1)


def stacks(pid, name):
    """Where each thread of a program that stays open is, from the runner's debugger: read only, then let go."""
    debugger = Path(os.environ["ProgramFiles(x86)"]) / "Windows Kits" / "10" / "Debuggers" / "x64" / "cdb.exe"
    if not debugger.exists():
        (OUT / f"{name}.txt").write_text("this runner has no debugger", encoding="utf-8")
        return
    env = {**os.environ, "_NT_SYMBOL_PATH": "srv*C:\\symbols*https://msdl.microsoft.com/download/symbols"}
    try:
        seen = subprocess.run([str(debugger), "-pv", "-p", str(pid), "-c", "~*kc 50; qd"], capture_output=True, text=True, errors="replace", env=env, timeout=600).stdout
    except (OSError, subprocess.TimeoutExpired) as e:
        seen = f"the debugger failed: {e}"
    (OUT / f"{name}.txt").write_text(seen, encoding="utf-8")


CLOSE_EXTRA = 2  # one window: this build may take this much longer than the published 0.20.15 on the same runner
PUBLISHED = {}  # how a person closes -> seconds 0.20.15 took on this runner
# After a second document or a long session the software drawing of the runner is slow, the published version too
# (9 to 60 s measured there); with the panel used this build takes 24 to 32 s for the first window, 17 to 19 for the next.
SLOW_CLOSE_LIMIT = 60


def windows(pid):
    """The titles of the program's windows that show on screen."""
    user32 = ctypes.windll.user32
    kind = ctypes.WINFUNCTYPE(ctypes.c_bool, wintypes.HWND, wintypes.LPARAM)
    found = []

    def top(hwnd, _):
        owner = wintypes.DWORD()
        user32.GetWindowThreadProcessId(hwnd, ctypes.byref(owner))
        title = ctypes.create_unicode_buffer(300)
        user32.GetWindowTextW(hwnd, title, 300)
        if owner.value == pid and user32.IsWindowVisible(hwnd) and "WriteWaraq" in title.value:
            found.append(title.value)
        return True

    user32.EnumWindows(kind(top), 0)
    return found


def page_processes():
    out = subprocess.run(["powershell", "-NoProfile", "-Command", "(Get-CimInstance Win32_Process -Filter \"Name='msedgewebview2.exe'\" | Where-Object { $_.CommandLine -like '*Waraq*' }).Count"], capture_output=True, text=True).stdout
    return out.strip() or "0"


def stop(p, limit=SLOW_CLOSE_LIMIT):
    """Closes as "Restart now" does (ui.quit) and says how long the windows and the program took to go."""
    try:
        close_dialogs()
    except Exception as e:  # noqa: BLE001
        print("dialogs:", e)
    began = time.time()
    try:
        run("ui.quit", force=True)
    except Exception as e:  # noqa: BLE001
        print("quit:", e)
    gone = None
    while p.poll() is None and time.time() - began < limit:
        if gone is None and not windows(p.pid):
            gone = time.time() - began
        time.sleep(0.1)
    if p.poll() is None:
        shot(f"not-closing-{len(STARTS)}")
        stacks(p.pid, f"not-closing-{len(STARTS)}-{p.pid}-stacks")
        p.kill()
        raise RuntimeError(f"the program did not close within {limit} s")
    ended = time.time() - began
    return f"windows gone after {ended if gone is None else gone:.1f} s, ended after {ended:.1f} s (limit {limit} s)"


HOSTS = ["claude.ai", "chatgpt.com", "gemini.google.com"]
REQUESTS = []  # (host, Accept-Language, came with the stand-in's own cookie) of every page it served
SERVERS = []
CERTIFICATE = []
PAGE = b"""<!doctype html><meta charset="utf-8"><title>stand-in</title>
<body style="font:16px sans-serif;background:#bfe3bf;margin:12px"><h2>STAND-IN PAGE (runner)</h2>
<p>not the provider</p><p id="n" style="font-size:28px"></p><textarea id="t" style="width:90%;height:80px"></textarea>
<script>document.getElementById('n').textContent='load '+Math.floor(Math.random()*1e6)
const t=document.getElementById('t');t.oninput=()=>fetch('/typed',{method:'POST',body:t.value})</script>"""
TYPED = [""]  # what the stand-in's text box holds, newest last


def make_certificate():
    """A certificate for the stand-in, trusted on this runner only."""
    from cryptography import x509
    from cryptography.hazmat.primitives import hashes, serialization
    from cryptography.hazmat.primitives.asymmetric import rsa
    from cryptography.x509.oid import ExtendedKeyUsageOID, NameOID

    key = rsa.generate_private_key(public_exponent=65537, key_size=2048)
    name = x509.Name([x509.NameAttribute(NameOID.COMMON_NAME, "Waraq CI stand-in")])
    now = datetime.datetime.now(datetime.timezone.utc)
    cert = (x509.CertificateBuilder().subject_name(name).issuer_name(name).public_key(key.public_key())
            .serial_number(x509.random_serial_number()).not_valid_before(now - datetime.timedelta(days=1)).not_valid_after(now + datetime.timedelta(days=2))
            .add_extension(x509.SubjectAlternativeName([x509.DNSName(h) for h in HOSTS]), False)
            .add_extension(x509.BasicConstraints(ca=True, path_length=0), True)
            .add_extension(x509.ExtendedKeyUsage([ExtendedKeyUsageOID.SERVER_AUTH]), False)
            .sign(key, hashes.SHA256()))
    work = Path(os.environ["RUNNER_TEMP"])
    pem = work / "stand-in.pem"
    pem.write_bytes(key.private_bytes(serialization.Encoding.PEM, serialization.PrivateFormat.TraditionalOpenSSL, serialization.NoEncryption()) + cert.public_bytes(serialization.Encoding.PEM))
    cer = work / "stand-in.cer"
    cer.write_bytes(cert.public_bytes(serialization.Encoding.DER))
    subprocess.run(["certutil", "-addstore", "-f", "Root", str(cer)], check=True, capture_output=True)
    return pem


class StandIn(http.server.BaseHTTPRequestHandler):
    def do_GET(self):  # noqa: N802
        if self.path != "/favicon.ico":
            REQUESTS.append((self.headers.get("Host", ""), self.headers.get("Accept-Language", ""), "standin=1" in self.headers.get("Cookie", "")))
        self.send_response(200)
        self.send_header("Content-Type", "text/html; charset=utf-8")
        self.send_header("Cache-Control", "no-store")
        # The stand-in for a sign-in: kept in the page's profile, as a provider's would be.
        self.send_header("Set-Cookie", "standin=1; Max-Age=86400; Path=/; Secure; SameSite=Lax")
        self.end_headers()
        self.wfile.write(PAGE)

    def do_POST(self):  # noqa: N802
        TYPED.append(self.rfile.read(int(self.headers.get("Content-Length", 0))).decode("utf-8"))
        self.send_response(204)
        self.end_headers()

    def log_message(self, *args):
        pass


class Server6(http.server.ThreadingHTTPServer):
    address_family = socket.AF_INET6


def serve():
    context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    if not CERTIFICATE:
        CERTIFICATE.append(make_certificate())
    context.load_cert_chain(CERTIFICATE[0])
    for cls, address in ((http.server.ThreadingHTTPServer, "127.0.0.1"), (Server6, "::1")):
        server = cls((address, 443), StandIn)
        server.socket = context.wrap_socket(server.socket, server_side=True)
        threading.Thread(target=server.serve_forever, daemon=True).start()
        SERVERS.append(server)


def stop_serving():
    for server in SERVERS:
        server.shutdown()
        server.server_close()
    SERVERS.clear()


def pages(pid):
    """The program's page windows that show on screen, each as the title of the window it is in."""
    user32 = ctypes.windll.user32
    user32.SetProcessDPIAware()
    kind = ctypes.WINFUNCTYPE(ctypes.c_bool, wintypes.HWND, wintypes.LPARAM)
    found = []

    def text(fn, hwnd):
        buffer = ctypes.create_unicode_buffer(300)
        fn(hwnd, buffer, 300)
        return buffer.value

    def top(hwnd, _):
        owner = wintypes.DWORD()
        user32.GetWindowThreadProcessId(hwnd, ctypes.byref(owner))
        if owner.value == pid:
            title = text(user32.GetWindowTextW, hwnd)

            def child(inner, _):
                if text(user32.GetClassNameW, inner) == "WRY_WEBVIEW" and user32.IsWindowVisible(inner):
                    found.append(title)
                return True

            user32.EnumChildWindows(hwnd, kind(child), 0)
        return True

    user32.EnumWindows(kind(top), 0)
    return found


def maximise(pid, how=3):
    """The program's windows fill the screen, so a picture holds the whole panel."""
    user32 = ctypes.windll.user32
    user32.SetProcessDPIAware()
    kind = ctypes.WINFUNCTYPE(ctypes.c_bool, wintypes.HWND, wintypes.LPARAM)

    def top(hwnd, _):
        owner = wintypes.DWORD()
        user32.GetWindowThreadProcessId(hwnd, ctypes.byref(owner))
        title = ctypes.create_unicode_buffer(300)
        user32.GetWindowTextW(hwnd, title, 300)
        if owner.value == pid and user32.IsWindowVisible(hwnd) and "WriteWaraq" in title.value:
            user32.ShowWindow(hwnd, how)
        return True

    user32.EnumWindows(kind(top), 0)
    time.sleep(2)


def window_corner(pid, title_start):
    """The top left corner on screen of the program's window whose title starts so."""
    user32 = ctypes.windll.user32
    kind = ctypes.WINFUNCTYPE(ctypes.c_bool, wintypes.HWND, wintypes.LPARAM)
    found = []

    def top(hwnd, _):
        owner = wintypes.DWORD()
        user32.GetWindowThreadProcessId(hwnd, ctypes.byref(owner))
        title = ctypes.create_unicode_buffer(300)
        user32.GetWindowTextW(hwnd, title, 300)
        if owner.value == pid and user32.IsWindowVisible(hwnd) and title.value.startswith(title_start):
            box = wintypes.RECT()
            user32.GetWindowRect(hwnd, ctypes.byref(box))
            found.append((box.left, box.top))
        return True

    user32.EnumWindows(kind(top), 0)
    assert found, f"no window titled {title_start!r}"
    return found[0]


def shows(program, count, what):
    """Waits until exactly `count` page windows show, and that it stays so."""
    wait(f"{what}: {count} page window(s) showing, found {pages(program.pid)}", lambda: len(pages(program.pid)) == count, 30)
    time.sleep(2)
    assert len(pages(program.pid)) == count, f"{what}: {pages(program.pid)}"


def page_box(pid):
    """Where the showing page window is on screen: (left, top, right, bottom)."""
    user32 = ctypes.windll.user32
    kind = ctypes.WINFUNCTYPE(ctypes.c_bool, wintypes.HWND, wintypes.LPARAM)
    found = []

    def child(hwnd, _):
        name = ctypes.create_unicode_buffer(100)
        user32.GetClassNameW(hwnd, name, 100)
        if name.value == "WRY_WEBVIEW" and user32.IsWindowVisible(hwnd):
            box = wintypes.RECT()
            user32.GetWindowRect(hwnd, ctypes.byref(box))
            found.append((box.left, box.top, box.right, box.bottom))
        return True

    def top(hwnd, _):
        owner = wintypes.DWORD()
        user32.GetWindowThreadProcessId(hwnd, ctypes.byref(owner))
        if owner.value == pid:
            user32.EnumChildWindows(hwnd, kind(child), 0)
        return True

    user32.EnumWindows(kind(top), 0)
    assert len(found) == 1, found
    return found[0]


def mouse(x, y, press=False, pause=1):
    """The runner's own pointer, as a person's would move and click."""
    user32 = ctypes.windll.user32
    user32.SetCursorPos(int(x), int(y))
    user32.mouse_event(0x0001, 0, 0, 0, 0)
    if press:
        time.sleep(0.2)
        user32.mouse_event(0x0002, 0, 0, 0, 0)  # down and up together: two slow frames apart reads as a long press
        user32.mouse_event(0x0004, 0, 0, 0, 0)
        time.sleep(pause)


def type_keys(words):
    """Real key presses to whatever has the keyboard: lower-case letters and spaces."""
    for ch in words:
        code = 0x20 if ch == " " else ord(ch.upper())
        ctypes.windll.user32.keybd_event(code, 0, 0, 0)
        ctypes.windll.user32.keybd_event(code, 0, 2, 0)
        time.sleep(0.05)
    time.sleep(1.5)


def type_keys_escape():
    ctypes.windll.user32.keybd_event(0x1B, 0, 0, 0)
    ctypes.windll.user32.keybd_event(0x1B, 0, 2, 0)
    time.sleep(1)


def traces(roots):
    """Files under `roots` that carry any mark of the stand-in: its certificate's name, its page or a hosts line."""
    marks = [m.encode(enc) for m in ("Waraq CI stand-in", "STAND-IN PAGE", "127.0.0.1 claude.ai") for enc in ("utf-8", "utf-16-le")]
    found = []
    for root in roots:
        for f in Path(root).rglob("*"):
            if f.is_file() and any(mark in f.read_bytes() for mark in marks):
                found.append(str(f))
    return found


def set_clipboard(value):
    subprocess.run(["powershell", "-NoProfile", "-Command", "Set-Clipboard -Value $env:CLIP"], env={**os.environ, "CLIP": value}, check=True)


def clipboard():
    return subprocess.run(["powershell", "-NoProfile", "-Command", "Get-Clipboard -Raw"], capture_output=True, text=True, encoding="utf-8").stdout


def click(label):
    try:
        # A click answers with nothing; a failed one raises.
        wait(f"the button {label!r}", lambda: call("ui.click", {"label": label}) or True, 20)
    except RuntimeError:
        (OUT / "ui-at-failure.json").write_text(json.dumps(call("ui.inspect"), ensure_ascii=False, indent=1), encoding="utf-8")
        raise
    time.sleep(1.5)


work = OUT / "work"
work.mkdir(exist_ok=True)
recent = work / "old-recent.txt"
recent.write_text("A document opened by the previous version.\n", encoding="utf-8")

if PART == "main":
    # The previous version writes settings and a recent file.
    p = start(OLD / "writewaraq.exe", recent)


    def old_settings():
        run("ui.theme", value="dark")
        run("ui.statusCount", value="characters")
        run("ui.language", value="en")
        time.sleep(3)


    step("previous version: settings changed and a file opened", old_settings)
    step("previous version: closes", lambda: stop(p))
    p.poll() is None and p.kill()
    saved = {f.name: f.read_text(encoding="utf-8", errors="replace") for f in SETTINGS.glob("*.toml")}
    (OUT / "settings-before.txt").write_text("\n\n".join(f"== {k}\n{v}" for k, v in saved.items()), encoding="utf-8")


    def recent_was_saved():
        assert any("old-recent.txt" in v for v in saved.values()), f"no recent file in {list(saved)}"


    step("previous version: the recent file is in its settings", recent_was_saved)

    # The new package over the same settings, with the runner's own page where the providers' sites would be.
    def package_is_clean():
        assert not traces([NEW]), traces([NEW])
        assert not [f for f in NEW.rglob("*") if f.suffix.lower() in (".pem", ".cer", ".crt", ".pfx")]


    step("the package carries nothing of the runner's stand-in page", package_is_clean)

    serve()
    p = start(NEW / "WriteWaraq.exe")
    maximise(p.pid)
    shot("new-first-start")


    def settings_kept():
        theme = run("ui.theme")
        count = run("ui.statusCount")
        assert theme["theme"] == "dark", theme
        assert count["statusCount"] == "characters", count
        language = run("ui.language")
        assert language["language"] == "en", language["language"]
        now = "".join(f.read_text(encoding="utf-8", errors="replace") for f in SETTINGS.glob("*.toml"))
        assert "old-recent.txt" in now, "the recent file is gone"


    step("update: theme, chosen language, status count and the recent file are kept", settings_kept)

    doc = work / "new.docx"


    def open_edit_save():
        run("file.new")
        run("text.insert", text=FIRST)
        assert FIRST in text()
        run("file.saveAs", path=str(doc))
        assert doc.stat().st_size > 1000
        run("text.insert", text=" Edited.")
        run("file.save")
        run("file.closeDocument")
        run("file.open", path=str(doc))
        assert FIRST + " Edited." in text(), "the saved edit is not in the reopened file"


    step("open, edit, save, close and reopen", open_edit_save)


    def undo():
        run("text.insert", text="UNDO-ME ")
        assert "UNDO-ME" in text()
        run("edit.undo")
        assert "UNDO-ME" not in text()


    step("undo", undo)


    def export_pdf():
        pdf = work / "new.pdf"
        run("file.exportPdf", path=str(pdf))
        assert pdf.read_bytes()[:5] == b"%PDF-" and pdf.stat().st_size > 1000


    step("export PDF", export_pdf)


    def print_from_exe():
        out = Path(os.environ["WARAQ_CI_PRINT_FILE"])
        out.unlink(missing_ok=True)
        run("file.print")
        time.sleep(8)
        shot("print-page")

        def submitted():
            run("ui.printSubmit")
            return True

        wait("the print page accepting the job", submitted, 30)
        wait("the printer's file", lambda: out.exists() and out.stat().st_size > 1000, 90)
        shutil.copy(out, OUT / "printed-from-exe.pdf")
        run("ui.backstage", value=False)


    step("print from the program to the file printer", print_from_exe)


    def fresh():
        close_dialogs()
        run("file.new")
        run("text.insert", text=FIRST)


    def assistant(name="Claude"):
        run("ui.assistant", provider=name)
        time.sleep(2)


    def open_panel():
        fresh()
        assistant()
        shows(p, 1, "panel open")
        time.sleep(3)
        shot("panel-open")


    step("panel opens with a page window", open_panel)


    def copy_selection():
        run("select.all")
        set_clipboard("marker before copy, two words")
        click("Copy selection for the chat")
        wait("the selection alone on the clipboard", lambda: clipboard().strip() == FIRST, 20)


    step("panel: copy puts the selection, and nothing else, on the clipboard", copy_selection)


    def replace():
        run("select.all")
        set_clipboard(REPLY)
        time.sleep(3)
        shot("panel-offer")
        click("Replace selection with reply")
        wait("the replaced text", lambda: REPLY in text() and FIRST not in text(), 15)
        run("edit.undo")
        wait("one undo restoring the text", lambda: FIRST in text() and REPLY not in text(), 15)


    step("panel: replace selection with the reply, one undo", replace)


    def insert_after():
        run("select.all")
        set_clipboard(AFTER)
        time.sleep(3)
        click("Insert after selection")
        wait("both texts", lambda: AFTER in text() and FIRST in text(), 15)
        run("edit.undo")
        wait("one undo removing the insert", lambda: FIRST in text() and AFTER not in text(), 15)


    step("panel: insert after the selection, one undo", insert_after)


    def no_selection():
        run("select.collapse", end=True)
        set_clipboard("marker before copy, two words")
        time.sleep(3)
        click("Dismiss")
        click("Copy selection for the chat")
        shot("g-no-selection")
        assert clipboard().strip() == "marker before copy, two words", "something was copied with nothing selected"


    step("(g) nothing selected: nothing is copied", no_selection)


    def closed_from_menu():
        before = len(REQUESTS)
        assistant()
        shows(p, 0, "closed")
        shot("a-closed")
        assistant()
        shows(p, 1, "reopened")
        shot("a-reopened")
        assert len(REQUESTS) == before, "the page was loaded again, so the conversation was lost"


    step("(a) closed from the AI menu the page is gone; reopened it is the same page", closed_from_menu)


    def file_print():
        before = len(REQUESTS)
        run("file.print")
        shows(p, 0, "File > Print")
        shot("b-print")
        run("ui.backstage", value=False)
        shows(p, 1, "back from File")
        assert len(REQUESTS) == before


    step("(b) File > Print hides the page", file_print)


    def dialog():
        run("ui.dialog", name="font")
        shows(p, 0, "a dialog")
        shot("c-dialog")
        run("ui.closeDialog")
        shows(p, 1, "dialog closed")


    step("(c) a dialog hides the page", dialog)


    def half_typed():
        # Into the stand-in's text box, which sits about 215 pixels down the page; near its left edge, as the window is
        # wider than the runner's screen.
        left, top, _, _ = page_box(p.pid)
        mouse(left + 100, top + 215, press=True)
        time.sleep(1)
        type_keys("half")
        wait(f"the typing in the page, got {TYPED[-1]!r}", lambda: TYPED[-1] == "half", 15)
        run("ui.dialog", name="font")
        shows(p, 0, "a dialog over typed text")
        run("ui.closeDialog")
        shows(p, 1, "dialog closed")
        type_keys(" typed")
        shot("i-half-typed")
        wait(f"the typing going on where it was, got {TYPED[-1]!r}", lambda: TYPED[-1] == "half typed", 15)


    step("half-typed text stays, and the keyboard returns to the page after a dialog", half_typed)


    def click_and_type(what):
        """The keyboard is in the page; a click on the document and typing with no pause at all: every letter has to land
        in the document and none in the page."""
        left, top, right, bottom = page_box(p.pid)
        mouse(left + 100, top + 215, press=True)  # into the stand-in's text box
        type_keys("here")
        wait(f"{what}: the typing in the page, got {TYPED[-1]!r}", lambda: "here" in TYPED[-1], 15)
        typed = TYPED[-1]
        width = ctypes.windll.user32.GetSystemMetrics(0)
        x = left - 250 if left > width - right else right + 250  # the side of the panel the document is on
        mouse(x, (top + bottom) / 2, press=True, pause=0)
        type_keys("zebra")
        shot(f"j-back-to-document-{what}")
        assert "zebra" in text() and TYPED[-1] == typed, f"{what}: the page holds {TYPED[-1]!r}, the document {text()[:300]}"
        run("edit.undo")


    step("clicking the document takes the keyboard back from the page", lambda: click_and_type("english"))


    def no_blink():
        left, top, right, bottom = page_box(p.pid)
        hidden = samples = 0
        # Over the tabs and ribbon (where tips appear), down through the document, then across the page.
        path = [(x, y) for y in (top - 120, top - 70, top - 30, (top + bottom) // 2) for x in range(60, left, 45)]
        path += [(x, (top + bottom) // 2) for x in range(left, right, 25)]
        for i, (x, y) in enumerate(path):
            mouse(x, y)
            # Rest now and then, long enough for a tip to open.
            for _ in range(12 if i % 6 == 0 else 1):
                time.sleep(0.08)
                samples += 1
                hidden += len(pages(p.pid)) != 1
        (OUT / "no-blink.txt").write_text(f"{hidden} hidden of {samples} samples", encoding="utf-8")
        assert hidden == 0, f"the page blinked: hidden in {hidden} of {samples} samples"


    step("moving the pointer never hides the page", no_blink)


    def second_window_keyboard(what):
        """As click_and_type, with a second document window open behind the panel's one; that window is closed after."""
        def current():
            return [d for d in run("view.switchWindows")["documents"] if d["active"]][0]["id"]

        first = current()
        run("file.new")
        time.sleep(4)
        second = current()
        run("view.switchWindows", id=first)
        time.sleep(3)
        maximise(p.pid)
        run("view.switchWindows", id=first)
        time.sleep(3)
        try:
            shows(p, 1, f"{what}: back in the panel's window")
            click_and_type(what)
        finally:
            run("view.switchWindows", id=second)
            run("file.close", force=True)
            run("view.switchWindows", id=first)
            time.sleep(3)


    step("two windows: clicking the document takes the keyboard back from the page", lambda: second_window_keyboard("two-windows-english"))


    def two_documents():
        first = [d for d in run("view.switchWindows")["documents"] if d["active"]][0]
        owner = pages(p.pid)
        run("file.new")
        time.sleep(4)
        maximise(p.pid)
        shows(p, 1, "a second document")
        assert pages(p.pid) == owner, f"the page moved: {owner} -> {pages(p.pid)}"
        shot("e-two-documents")
        run("view.switchWindows", id=first["id"])
        run("file.close", force=True)
        shows(p, 0, "the panel's window closed")
        shot("e-first-closed")
        run("select.all")
        assistant()
        shows(p, 1, "panel reopened in the other window")
        time.sleep(3)
        shot("e-reopened-in-second")


    step("(e) two documents: the panel stays in its window, and works again after that window closes", two_documents)


    def themes():
        run("ui.theme", value="light")
        time.sleep(3)
        shot("f-light")
        run("ui.theme", value="dark")
        time.sleep(3)
        shot("f-dark")


    step("(f) light and dark pictures", themes)


    step("new version: closes", lambda: stop(p))


    # A program that is Arabic from its first start, as the owner's is: no settings and no page profile left behind.
    time.sleep(5)
    shutil.rmtree(SETTINGS, ignore_errors=True)
    shutil.rmtree(PAGE_PROFILES, ignore_errors=True)
    REQUESTS.clear()
    p = start(NEW / "WriteWaraq.exe")
    maximise(p.pid)
    LOG = OUT / f"log-{len(STARTS)}.txt"
    doc_ar = work / "arabic.docx"
    COPY_AR, REPLACE_AR, DISMISS_AR = "نسخ المحدد للمحادثة", "استبدال المحدد بالرد", "تجاهل"


    def ar_open():
        assert run("ui.language")["language"] == "ar"
        close_dialogs()
        run("file.new")
        run("text.insert", text=FIRST)
        run("file.saveAs", path=str(doc_ar))
        run("file.closeDocument")
        run("file.open", path=str(doc_ar))
        assert FIRST in text()
        maximise(p.pid)


    step("Arabic from the start: open", ar_open)


    def ar_panel():
        close_dialogs()
        assistant()
        shows(p, 1, "panel open")
        time.sleep(3)
        shot("ar-panel-open")
        wait("the page served in Arabic", lambda: REQUESTS and REQUESTS[0][1].startswith("ar"), 15)


    step("Arabic from the start: the panel opens and the page is asked for in Arabic", ar_panel)


    def ar_copy_replace():
        run("select.all")
        set_clipboard("marker before copy, two words")
        click(COPY_AR)
        wait("the selection alone on the clipboard", lambda: clipboard().strip() == FIRST, 20)
        set_clipboard(REPLY)
        time.sleep(3)
        shot("ar-panel-offer")
        click(REPLACE_AR)
        wait("the replaced text", lambda: REPLY in text() and FIRST not in text(), 15)
        run("edit.undo")
        wait("one undo restoring the text", lambda: FIRST in text() and REPLY not in text(), 15)


    step("Arabic from the start: copy, replace, one undo", ar_copy_replace)
    step("Arabic: clicking the document takes the keyboard back from the page", lambda: click_and_type("arabic"))
    step("Arabic, two windows: clicking the document takes the keyboard back from the page", lambda: second_window_keyboard("two-windows-arabic"))


    def ar_close_print_dialog():
        before = len(REQUESTS)
        assistant()
        shows(p, 0, "closed")
        shot("ar-closed")
        assistant()
        shows(p, 1, "reopened")
        shot("ar-reopened")
        run("file.print")
        shows(p, 0, "File > Print")
        shot("ar-print")
        run("ui.backstage", value=False)
        shows(p, 1, "back from File")
        run("ui.dialog", name="font")
        shows(p, 0, "a dialog")
        shot("ar-dialog")
        run("ui.closeDialog")
        shows(p, 1, "dialog closed")
        assert len(REQUESTS) == before, "the page was loaded again"


    step("Arabic from the start: close and reopen, print and a dialog hide the page", ar_close_print_dialog)


    def ar_styles():
        # At this narrow width the styles fold into one button above the panel, so its list opens over the page.
        maximise(p.pid, 9)  # back from maximised
        call("ui.resize", {"width": 1000, "height": 700})
        time.sleep(3)
        shows(p, 1, "narrow")
        shot("ar-narrow")
        try:
            click("الأنماط")  # the folded Styles button: its strip ends above the page
            time.sleep(2)
            shot("d-styles-strip")
            shows(p, 1, "the Styles strip is open above the page")
            click("المزيد")  # More, in that strip: its list comes down over the panel
            time.sleep(8)  # the runner draws in software: the picture has to show the list itself
            shot("d-styles-more")
            shows(p, 0, "the Styles More list is open")
            type_keys_escape()
            type_keys_escape()
            shows(p, 1, "the Styles lists closed")
        finally:
            maximise(p.pid)


    step("(d) the Arabic Styles list hides the page", ar_styles)


    def smartscreen_and_language():
        lines = subprocess.run(["powershell", "-NoProfile", "-Command", "Get-CimInstance Win32_Process -Filter \"Name='msedgewebview2.exe'\" | ForEach-Object CommandLine"], capture_output=True, text=True).stdout
        (OUT / "webview-command-lines.txt").write_text(lines, encoding="utf-8")
        assert "--lang=ar" in lines, "no page process with the Arabic language"
        assert "msSmartScreenProtection" not in lines, "SmartScreen protection is switched off"


    step("SmartScreen stays on, and the page process is Arabic", smartscreen_and_language)


    def recovers(lang, what):
        """The page shows again, was asked for in `lang`, and still carries the sign-in stand-in."""
        shows(p, 1, what)
        wait(f"{what}: a fresh page in {lang}, got {REQUESTS[-1:]}", lambda: REQUESTS and REQUESTS[-1][1].startswith(lang), 15)
        assert REQUESTS[-1][2], f"{what}: the sign-in did not survive"


    def switch_open():
        run("ui.language", value="en")
        recovers("en", "switched with the panel open")
        shot("lang-switched-open")


    step("language switched with the panel open: the page comes back, signed in", switch_open)


    def switch_closed():
        assistant()
        shows(p, 0, "closed")
        run("ui.language", value="ar")
        time.sleep(2)
        assistant()
        recovers("ar", "switched with the panel closed")


    step("language switched with the panel closed: the page comes back, signed in", switch_closed)


    def switch_twice():
        run("ui.language", value="en")
        time.sleep(0.3)
        run("ui.language", value="ar")
        shows(p, 1, "switched twice in a row")
        time.sleep(8)
        shows(p, 1, "still there")
        assert REQUESTS[-1][2], "the sign-in did not survive"
        shot("lang-switched-twice")


    step("language switched twice in a row: the page stays usable", switch_twice)


    def second_program():
        global PORT
        first_port, PORT = PORT, PORT + 1
        other = None
        try:
            # A copy of its own, in the other language, while the first keeps the page profile open in Arabic.
            other = start(NEW / "WriteWaraq.exe")
            run("ui.language", value="en")
            maximise(other.pid)
            close_dialogs()
            run("file.new")
            assistant()
            shows(other, 1, "the second program's panel")
            shot("two-programs")
            shows(p, 1, "the first program's panel")
            assert REQUESTS[-1][2], "the sign-in is not there in the second program"
            stop(other)
        finally:
            other and other.poll() is None and other.kill()
            PORT = first_port


    step("a second program in the other language shows its panel too", second_program)


    def offline():
        close_dialogs()
        run("ui.language", value="ar")
        time.sleep(3)
        shows(p, 1, "the page loads before the network is cut")
        seen = LOG.read_text(encoding="utf-8", errors="replace").count("could not be made")
        stop_serving()
        assistant("Gemini")
        time.sleep(10)
        shot("h-no-internet-ar")
        shows(p, 0, "no internet")
        assert LOG.read_text(encoding="utf-8", errors="replace").count("could not be made") == seen, "the page was not made, which is another fault"
        # The network is back: the line's own button loads the page.
        before = len(REQUESTS)
        serve()
        click("أعد المحاولة")
        shows(p, 1, "tried again")
        assert len(REQUESTS) > before and REQUESTS[-1][0].startswith("gemini"), REQUESTS[-1:]
        shot("h-back")


    step("(h) no internet in Arabic: our own line, and Try again brings the page", offline)
    step("Arabic program: closes", lambda: stop(p))
    p.poll() is None and p.kill()
    (OUT / "stand-in-requests.txt").write_text("\n".join(f"{h}  {l}  signed-in={c}" for h, l, c in REQUESTS), encoding="utf-8")


    def nothing_left():
        source = [Path(__file__).parent.parent / d for d in ("crates", "apps", "assets")]
        settings = [d for d in Path(os.environ["APPDATA"]).iterdir() if "araq" in d.name.lower()]
        found = traces([d for d in source if d.is_dir()] + settings)
        assert not found, found


    step("nor do the product's source and settings", nothing_left)
    p.poll() is None and p.kill()

    # The new program started the way the old one was (with a file), so the two closes compare.
    p = start(NEW / "WriteWaraq.exe", recent)
    step("new version, opened with a file: closes", lambda: stop(p))
    p.poll() is None and p.kill()

# Each way a person closes, with the time it takes; every one starts a fresh program.
def fresh(exe):
    shutil.rmtree(SETTINGS, ignore_errors=True)
    program = start(exe)
    maximise(program.pid)
    close_dialogs()
    time.sleep(2)
    return program


def key(code, up=False):
    ctypes.windll.user32.keybd_event(code, 0, 2 if up else 0, 0)


def use_panel(program, state):
    if state != "never used":
        run("ui.assistant", provider="Claude")
        shows(program, 1, "open")
        time.sleep(4)
    if state == "closed":
        run("ui.assistant", provider="Claude")
        shows(program, 0, "closed")
        time.sleep(1)


def click_close():
    mouse(1895, 11)
    time.sleep(0.5)
    began = time.time()
    mouse(1895, 11, press=True)
    return began + 0.5  # mouse() waits this long around its own press


def gone_after(program, began, count, limit):
    """Seconds until the program shows fewer windows than it did."""
    while program.poll() is None and len(windows(program.pid)) >= count:
        if time.time() - began >= limit:
            raise RuntimeError(f"a window is still there after {limit} s: {windows(program.pid)}")
        time.sleep(0.1)
    return time.time() - began


def closes_like_a_person(exe, state, how):
    published = str(exe).startswith(str(OLD))
    limit = SLOW_CLOSE_LIMIT if published else PUBLISHED[how] + CLOSE_EXTRA
    program = fresh(exe)
    try:
        use_panel(program, state)
        if how == "close button":
            began = click_close()
        elif how == "Alt+F4":
            mouse(1500, 11, press=True)  # the title bar, so the window has the keyboard
            began = time.time()
            key(0x12)
            key(0x73)
            key(0x73, up=True)
            key(0x12, up=True)
        else:
            began = time.time()
            run("ui.quit", force=True)
        gone = gone_after(program, began, 1, SLOW_CLOSE_LIMIT)
        program.wait(SLOW_CLOSE_LIMIT)
        ended = time.time() - began
        if published:
            PUBLISHED[how] = ended
        assert ended <= limit, f"windows gone after {gone:.1f} s, ended after {ended:.1f} s, over the limit of {limit:.1f} s"
        time.sleep(5)
        left = page_processes()
        assert left == "0", f"{left} page process(es) left behind"
        return f"windows gone after {gone:.1f} s, ended after {ended:.1f} s (limit {limit:.1f} s)"
    finally:
        program.poll() is None and program.kill()
        time.sleep(3)


def closes_two_windows(exe, state):
    program = fresh(exe)
    try:
        use_panel(program, state)
        run("file.new")
        began, i = time.time(), 0
        while len(windows(program.pid)) < 2:
            assert time.time() - began < 90, f"one window after 90 s: {windows(program.pid)}"
            i += 1
            mouse(600 + i % 40, 600)  # an idle program draws the new window when the pointer moves
            time.sleep(0.3)
        maximise(program.pid)
        time.sleep(3)
        times = []
        while program.poll() is None and windows(program.pid) and len(times) < 3:
            count = len(windows(program.pid))
            times.append(f"{gone_after(program, click_close(), count, SLOW_CLOSE_LIMIT):.1f}")
            time.sleep(5)
        program.wait(SLOW_CLOSE_LIMIT)
        left = page_processes()
        assert left == "0", f"{left} page process(es) left behind"
        return f"each window gone after {', '.join(times)} s (limit {SLOW_CLOSE_LIMIT} s)"
    finally:
        program.poll() is None and program.kill()
        time.sleep(3)


def sign_in_survives_an_abrupt_end():
    shutil.rmtree(PAGE_PROFILES, ignore_errors=True)
    for attempt in ("first", "after"):
        program = fresh(NEW / "WriteWaraq.exe")
        try:
            before = len(REQUESTS)
            run("ui.assistant", provider="Claude")
            shows(program, 1, "open")
            wait("the page asked for", lambda: len(REQUESTS) > before, 30)
            if attempt == "after":
                assert REQUESTS[-1][2], "the sign-in stand-in was lost when the program was ended from outside"
                return "the stand-in cookie was sent again"
            time.sleep(10)
        finally:
            program.kill()  # as the guard does: no orderly end
            time.sleep(8)



def app_window(pid):
    user32 = ctypes.windll.user32
    kind = ctypes.WINFUNCTYPE(ctypes.c_bool, wintypes.HWND, wintypes.LPARAM)
    found = []

    def top(hwnd, _):
        owner = wintypes.DWORD()
        user32.GetWindowThreadProcessId(hwnd, ctypes.byref(owner))
        title = ctypes.create_unicode_buffer(300)
        user32.GetWindowTextW(hwnd, title, 300)
        if owner.value == pid and user32.IsWindowVisible(hwnd) and "WriteWaraq" in title.value:
            found.append(hwnd)
        return True

    user32.EnumWindows(kind(top), 0)
    assert len(found) == 1, f"{len(found)} windows"
    return found[0]


def place(pid):
    box = wintypes.RECT()
    ctypes.windll.user32.GetWindowRect(app_window(pid), ctypes.byref(box))
    return (box.left, box.top, box.right, box.bottom)


def zoom_now():
    return round(call("ui.inspect")["view"]["zoom"], 2)


KEPT = {}  # how it was closed -> what 0.20.15 still had at the next start


def what_is_kept(exe, how):
    """Changes as a person makes them, the window moved last, the quit at once; then what the next start has."""
    published = str(exe).startswith(str(OLD))
    name = f"kept-{'old' if published else 'new'}-{how.split()[0]}.docx"
    program = fresh(exe)
    try:
        run("ui.statusCount", value="characters")
        run("file.new")
        run("text.insert", text=FIRST)
        run("file.saveAs", path=str(work / name))
        run("file.closeDocument")
        run("file.open", path=str(work / name))
        run("text.insert", text=" Kept.")
        run("file.save")
        run("view.zoom", value=130)
        maximise(program.pid, 9)  # back from maximised
        ctypes.windll.user32.SetWindowPos(app_window(program.pid), 0, 137, 91, 1180, 760, 0x0004)
        before = place(program.pid)
        if how == "close button":
            ctypes.windll.user32.PostMessageW(app_window(program.pid), 0x0112, 0xF060, 0)  # what the button sends
        else:
            run("ui.quit", force=True)
        program.wait(SLOW_CLOSE_LIMIT)
    finally:
        program.poll() is None and program.kill()
    time.sleep(3)
    program = start(exe)
    try:
        close_dialogs()
        after = place(program.pid)
        files = "".join(f.read_text(encoding="utf-8", errors="replace") for f in SETTINGS.glob("*.toml"))
        kept = {
            "window place and size": all(abs(a - b) <= 2 for a, b in zip(after, before)),
            "zoom": zoom_now() == 1.3,
            "recent file": name in files,
            "setting": run("ui.statusCount")["statusCount"] == "characters",
        }
    finally:
        program.kill()
        time.sleep(3)
    seen = ", ".join(f"{k} {'kept' if v else 'NOT kept'}" for k, v in kept.items()) + f"; window {before} then {after}"
    if published:
        KEPT[how] = kept
    else:
        lost = [k for k, v in kept.items() if KEPT[how][k] and not v]
        assert not lost, f"lost, though 0.20.15 keeps them: {lost}; {seen}"
    return seen


def sign_in_survives_a_quit():
    """A sign-in made just before the quit, which hides the windows before the panel is closed."""
    shutil.rmtree(PAGE_PROFILES, ignore_errors=True)
    for attempt in ("first", "after"):
        program = fresh(NEW / "WriteWaraq.exe")
        try:
            before = len(REQUESTS)
            run("ui.assistant", provider="Claude")
            shows(program, 1, "open")
            wait("the page asked for", lambda: len(REQUESTS) > before, 30)
            if attempt == "after":
                assert REQUESTS[-1][2], "the sign-in stand-in was lost by a normal quit"
                return "the stand-in cookie was sent again"
            run("ui.quit", force=True)
            program.wait(SLOW_CLOSE_LIMIT)
            time.sleep(10)
            assert page_processes() == "0", f"{page_processes()} page process(es) left behind"
        finally:
            program.poll() is None and program.kill()
            time.sleep(3)




def many_closes():
    """Twenty-four quits of the new program: panel used or not, one window or two, "Restart now" or app.quit."""
    times = []
    for i in range(24):
        used, two, how = i % 2 == 0, i % 4 >= 2, ("ui.quit", "app.quit")[(i // 4) % 2]
        program = fresh(NEW / "WriteWaraq.exe")
        try:
            use_panel(program, "open" if used else "never used")
            if two:
                run("file.new")
                time.sleep(4)
            began = time.time()
            if how == "ui.quit":
                run("ui.quit", force=True)
            else:
                call("app.quit", {"force": True})
            program.wait(SLOW_CLOSE_LIMIT)
            ended = time.time() - began
            time.sleep(10)
            assert page_processes() == "0", f"close {i + 1}: {page_processes()} page process(es) left behind"
        finally:
            program.poll() is None and program.kill()
            time.sleep(2)
        times.append(ended)
        print(f"close {i + 1}: {ended:.1f} s, panel {'used' if used else 'not used'}, {2 if two else 1} window(s), {how}", flush=True)
        fired(f"close {i + 1}")
    assert max(times) <= 10, f"slowest of {len(times)}: {max(times):.1f} s"
    return f"{len(times)} closes, {min(times):.1f} to {max(times):.1f} s, no page process left"


if PART == "close":
    serve()
    for how in ("close button", "Alt+F4", "Restart now (ui.quit)"):
        step(f"0.20.15: {how}, one window", lambda how=how: closes_like_a_person(OLD / "writewaraq.exe", "never used", how))
    for how in ("close button", "Alt+F4", "Restart now (ui.quit)"):
        for state in ("open", "closed"):
            step(f"panel {state}: {how}, one window", lambda how=how, state=state: closes_like_a_person(NEW / "WriteWaraq.exe", state, how))
    step("0.20.15: close button, two windows", lambda: closes_two_windows(OLD / "writewaraq.exe", "never used"))
    for state in ("open", "closed"):
        step(f"panel {state}: close button, two windows", lambda state=state: closes_two_windows(NEW / "WriteWaraq.exe", state))
    step("twenty-four quits in a row", many_closes)

PRESS_TEXT = "Press here."
PRESS_WORDS = {"en": ("Styles", "More", "Bold"), "ar": ("الأنماط", "المزيد", "غامق")}


def buttons(pid, name):
    """The buttons of that name as Windows accessibility has them: the screen rectangle of the real control."""
    import uiautomation as auto

    found = []
    for control, _ in auto.WalkControl(auto.ControlFromHandle(app_window(pid)), maxDepth=40):
        if control.ControlTypeName == "ButtonControl" and control.Name.strip().startswith(name):
            r = control.BoundingRectangle
            if r.right > r.left:
                found.append((r.left, r.top, r.right, r.bottom))
    return found


def proper_press(rect):
    """Pointer moved, a frame, down, a frame, up: a click as a hand makes it."""
    user32 = ctypes.windll.user32
    user32.SetCursorPos((rect[0] + rect[2]) // 2, (rect[1] + rect[3]) // 2)
    user32.mouse_event(0x0001, 0, 0, 0, 0)
    call("ui.inspect")
    user32.mouse_event(0x0002, 0, 0, 0, 0)
    call("ui.inspect")
    user32.mouse_event(0x0004, 0, 0, 0, 0)
    call("ui.inspect")
    time.sleep(1.5)


def press_count(exe, language, panel, tries=10):
    program = fresh(exe)
    try:
        run("ui.language", value=language)
        time.sleep(3)
        close_dialogs()
        styles, more, bold = PRESS_WORDS[language]
        run("file.new")
        run("text.insert", text=PRESS_TEXT)
        run("file.saveAs", path=str(work / f"press-{len(STARTS)}.docx"))
        if panel != "never opened":
            run("ui.assistant", provider="Claude")
            shows(program, 1, "open")
            time.sleep(4)
        maximise(program.pid, 9)
        for width in (1000, 920, 840, 760):
            call("ui.resize", {"width": width, "height": 700})
            time.sleep(3)
            folded = buttons(program.pid, styles)
            if folded and not buttons(program.pid, more):
                break
        else:
            shot(f"press-not-folded-{language}")
            raise AssertionError(f"{styles!r} never folded: {folded}")
        target = min(folded, key=lambda r: r[1])

        def into_page():
            if panel == "keyboard in the page":
                left, top, _, _ = page_box(program.pid)
                mouse(left + 100, top + 215, press=True)  # the stand-in's text box

        def opened():
            return [r for r in buttons(program.pid, more) if r[1] >= target[1]]

        first = second = never = listed = 0
        for n in range(tries):
            into_page()
            proper_press(target)
            strip = opened()
            if strip:
                first += 1
            else:
                never += 1
                if never <= 2:
                    shot(f"press-lost-{language}-{panel.split()[0]}-{n}")
                proper_press(target)
                strip = opened()
                if strip:
                    second, never = second + 1, never - 1
            if strip:
                before = len(buttons(program.pid, ""))
                proper_press(strip[0])
                time.sleep(3)
                listed += len(buttons(program.pid, "")) > before
                type_keys_escape()
                type_keys_escape()
        bolded = None
        if panel == "keyboard in the page":
            maximise(program.pid)
            time.sleep(3)
            bolded = 0
            for _ in range(tries):
                run("file.save")
                run("edit.selectAll")
                into_page()
                button = buttons(program.pid, bold)
                assert button, f"no {bold!r} button"
                proper_press(min(button, key=lambda r: r[1]))
                if call("ui.inspect")["dirty"]:
                    bolded += 1
                    run("edit.undo")
    finally:
        program.kill()
        time.sleep(3)
    lost = tries - first
    told = f"opened by the first press {first}/{tries}, by the second {second}, neither {never}, More list {listed}/{first + second}"
    return lost, told + (f"; Bold by the first press {bolded}/{tries}" if bolded is not None else "")


PRESSED = {}  # language -> first presses lost by 0.20.15


def press_step(exe, language, panel):
    lost, told = press_count(exe, language, panel)
    if str(exe).startswith(str(OLD)):
        PRESSED[language] = lost
    else:
        assert not lost or PRESSED.get(language), f"0.20.15 loses none and this loses {lost}: {told}"
    return told


if PART == "press":
    serve()
    for language in ("en", "ar"):
        step(f"0.20.15, {language}: real presses on the folded Styles",
             lambda language=language: press_step(OLD / "writewaraq.exe", language, "never opened"))
        for panel in ("never opened", "open", "keyboard in the page"):
            step(f"new, {language}, panel {panel}: real presses on the folded Styles",
                 lambda language=language, panel=panel: press_step(NEW / "WriteWaraq.exe", language, panel))

if PART == "state":
    serve()
    for how in ("close button", "Restart now (ui.quit)"):
        step(f"0.20.15: what a quit keeps, {how}", lambda how=how: what_is_kept(OLD / "writewaraq.exe", how))
        step(f"new: what a quit keeps, {how}", lambda how=how: what_is_kept(NEW / "WriteWaraq.exe", how))
    step("the sign-in stand-in survives a quit made straight after it", sign_in_survives_a_quit)
    step("the sign-in stand-in survives the program being ended from outside after 10 s", sign_in_survives_an_abrupt_end)

RESULTS.append(("NOTE", f"the exit guard fired {len(FIRED)} time(s) in this proof", ""))
report = f"package sha256 {os.environ.get('PACKAGE_SHA256', 'not given')}\npart {PART}\n" + "\n".join(f"{r}  {n}  {d}".rstrip() for r, n, d in RESULTS)
(OUT / "report.txt").write_text(report + "\n", encoding="utf-8")
print(report)
sys.exit(1 if any(r == "FAIL" for r, _, _ in RESULTS) else 0)

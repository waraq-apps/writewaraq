"""CI only: drive the built programs through their control channel.

usage: python ai-exe-check.py OLD_DIR NEW_DIR OUT_DIR

OLD_DIR holds the previous release's writewaraq.exe, NEW_DIR the new package's WriteWaraq.exe. The previous program
writes its settings and a recent file; the new one opens over them. Then the new program opens, edits, saves, reopens,
undoes, exports, prints, and runs the AI panel's clipboard steps with the providers' hosts unreachable.

The runner only: it edits the hosts file, sets the default printer and uses the clipboard with invented text. No
provider page is loaded, scripted or read. The licence is the licence library's own CI test mode (WARAQ_TEST=1 plus
the marker file next to the program), so this run says nothing about a real account.
"""

import json
import os
import shutil
import socket
import subprocess
import sys
import time
import traceback
from pathlib import Path

from PIL import ImageGrab

OLD, NEW, OUT = (Path(a).resolve() for a in sys.argv[1:4])
OUT.mkdir(parents=True, exist_ok=True)
PORT = 7981
TOKEN = "a1" * 32
SETTINGS = Path(os.environ["APPDATA"]) / "WriteWaraq"
RESULTS = []
STARTS = []

FIRST = "The garden opens early and the gate stays green all morning."
REPLY = "A first invented reply for the replace step of this check."
AFTER = "A second invented reply for the insert step of this check."


def step(name, fn):
    """Runs one check; a failure is recorded and the rest still run."""
    try:
        fn()
        RESULTS.append(("PASS", name, ""))
    except Exception as e:  # noqa: BLE001
        traceback.print_exc()
        RESULTS.append(("FAIL", name, str(e)[:600]))
        shot("fail-" + str(len(RESULTS)))
    print(f"{RESULTS[-1][0]}  {name}  {RESULTS[-1][2]}", flush=True)


def shot(name):
    ImageGrab.grab().save(OUT / f"{name}.png")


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


def stop(p):
    try:
        call("app.quit", {"force": True})
    except Exception as e:  # noqa: BLE001
        print("quit:", e)
    try:
        p.wait(20)
        return
    except subprocess.TimeoutExpired:
        pass
    # What it shows while it stays open: a question nobody answered, or a window that does nothing.
    shot(f"not-closing-{len(STARTS)}")
    try:
        seen = json.dumps(call("ui.inspect", timeout=10), ensure_ascii=False, indent=1)
    except Exception as e:  # noqa: BLE001
        seen = f"the control channel does not answer: {e}"
    (OUT / f"not-closing-{len(STARTS)}.json").write_text(seen, encoding="utf-8")
    # As the close button would: a window message, not a kill.
    subprocess.run(["taskkill", "/PID", str(p.pid)], capture_output=True)
    try:
        p.wait(40)
        RESULTS.append(("NOTE", "app.quit did not end the program; closing its window did", ""))
    except subprocess.TimeoutExpired:
        p.kill()
        raise RuntimeError("the program did not close within 60 s")


def clipboard():
    return subprocess.run(["powershell", "-NoProfile", "-Command", "Get-Clipboard -Raw"], capture_output=True, text=True, encoding="utf-8").stdout


def click(label):
    try:
        wait(f"the button {label!r}", lambda: call("ui.click", {"label": label}) is not None, 20)
    except RuntimeError:
        (OUT / "ui-at-failure.json").write_text(json.dumps(call("ui.inspect"), ensure_ascii=False, indent=1), encoding="utf-8")
        raise
    time.sleep(1.5)


work = OUT / "work"
work.mkdir(exist_ok=True)
recent = work / "old-recent.txt"
recent.write_text("A document opened by the previous version.\n", encoding="utf-8")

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

# The new package over the same settings, with the providers unreachable.
p = start(NEW / "WriteWaraq.exe")
call("ui.resize", {"width": 1000, "height": 700})
time.sleep(2)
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
    run("file.new")
    run("text.insert", text=FIRST)


def open_panel():
    fresh()
    run("ui.assistant", provider="Claude")
    time.sleep(10)
    shot("panel-claude-no-internet-en")


step("AI panel opens with the provider unreachable", open_panel)


def copy_selection():
    run("select.all")
    click("Copy selection for the chat")
    wait("the selection on the clipboard", lambda: FIRST in clipboard(), 20)


step("panel: copy selection for the chat", copy_selection)


def replace():
    run("select.all")
    call("ui.clipboard", {"text": REPLY})
    time.sleep(2)
    shot("panel-offer")
    (OUT / "ui-offer.json").write_text(json.dumps(call("ui.inspect"), ensure_ascii=False, indent=1), encoding="utf-8")
    time.sleep(4)
    shot("panel-offer-later")
    click("Replace selection with reply")
    wait("the replaced text", lambda: REPLY in text() and FIRST not in text(), 15)
    run("edit.undo")
    wait("one undo restoring the text", lambda: FIRST in text() and REPLY not in text(), 15)


step("panel: replace selection with the reply, one undo", replace)


def insert_after():
    run("select.all")
    call("ui.clipboard", {"text": AFTER})
    time.sleep(2)
    click("Insert after selection")
    wait("both texts", lambda: AFTER in text() and FIRST in text(), 15)
    run("edit.undo")
    wait("one undo removing the insert", lambda: FIRST in text() and AFTER not in text(), 15)


step("panel: insert after the selection, one undo", insert_after)


def other_panels():
    for provider in ("ChatGPT", "Gemini"):
        run("ui.assistant", provider=provider)
        time.sleep(8)
        shot(f"panel-{provider.lower()}-no-internet-en")
    run("ui.language", value="ar")
    time.sleep(4)
    shot("panel-gemini-no-internet-ar")
    run("ui.language", value="en")


step("the other two assistants and Arabic, unreachable", other_panels)
step("new version: closes", lambda: stop(p))
p.poll() is None and p.kill()

# The new program started the way the old one was (with a file), so the two closes compare.
p = start(NEW / "WriteWaraq.exe", recent)
step("new version, opened with a file: closes", lambda: stop(p))
p.poll() is None and p.kill()

report = "\n".join(f"{r}  {n}  {d}".rstrip() for r, n, d in RESULTS)
(OUT / "report.txt").write_text(report + "\n", encoding="utf-8")
print(report)
sys.exit(1 if any(r == "FAIL" for r, _, _ in RESULTS) else 0)

"""CI only, temporary: which ways of using the AI panel leave the program running after it is told to close.

usage: python ai-hang-check.py OLD_DIR NEW_DIR OUT_DIR   (same setup as ai-exe-check.py, whose helpers it uses)
"""

from pathlib import Path

exec(Path(__file__).with_name("ai-exe-check.py").read_text(encoding="utf-8").split('work = OUT / "work"')[0])

LINES = []
PROFILES = Path(os.environ["LOCALAPPDATA"]) / "Waraq" / "ai"


def page_processes():
    out = subprocess.run(["powershell", "-NoProfile", "-Command", "(Get-CimInstance Win32_Process -Filter \"Name='msedgewebview2.exe'\" | Where-Object { $_.CommandLine -like '*Waraq*' }).Count"], capture_output=True, text=True).stdout
    return out.strip() or "0"


def windows(pid):
    """The titles of the program's windows that show on screen, front one first."""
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


def answers():
    try:
        return f"control answers, dialogs {[d.get('key') for d in call('ui.inspect', timeout=10).get('dialogs') or []]}"
    except Exception as e:  # noqa: BLE001
        return f"control gone ({type(e).__name__})"


def scenario(name, use, how="quit", lang="ar"):
    shutil.rmtree(SETTINGS, ignore_errors=True)
    shutil.rmtree(PROFILES, ignore_errors=True)
    p = None
    n = len(LINES) + 1
    try:
        p = start(NEW / "WriteWaraq.exe")
        if lang != "ar":
            run("ui.language", value=lang)
        maximise(p.pid)
        close_dialogs()
        run("file.new")
        maximise(p.pid)
        use(p)
        close_dialogs()
        before = windows(p.pid)
        clicks = 0
        began = time.time()
        if how == "quit":
            call("app.quit", {"force": True})
        else:
            # The person's own click on the close button, once for each window.
            while p.poll() is None and windows(p.pid) and clicks < 4:
                maximise(p.pid)
                began = time.time()
                mouse(1895, 11, press=True)
                clicks += 1
                time.sleep(3)
        try:
            p.wait(30)
            result = f"closed in {time.time() - began:.0f} s"
        except subprocess.TimeoutExpired:
            result = f"STAYS OPEN, windows {windows(p.pid)}, {answers()}"
            shot(f"hang-{n}")
            stacks(p.pid, f"hang-{n}-stacks")
            time.sleep(10)
            stacks(p.pid, f"hang-{n}-stacks-later")
        LINES.append(f"{n}. {result}: {name} [{lang}, {how}, {clicks} clicks]; windows before {len(before)}; page processes left: {page_processes()}")
    except Exception as e:  # noqa: BLE001
        traceback.print_exc()
        LINES.append(f"{n}. ERROR: {name}: {str(e)[:200]}")
    finally:
        p and p.poll() is None and p.kill()
        time.sleep(5)
    print(LINES[-1], flush=True)


def opened(p):
    run("ui.assistant", provider="Claude")
    shows(p, 1, "open")
    time.sleep(3)


def never(p):
    pass


def opened_closed(p):
    opened(p)
    run("ui.assistant", provider="Claude")
    shows(p, 0, "closed")


def switched(p):
    opened(p)
    run("ui.language", value="en")
    time.sleep(8)


def second_window(p):
    opened(p)
    run("file.new")
    time.sleep(4)


def hidden_by_file(p):
    opened(p)
    run("file.print")
    shows(p, 0, "File > Print")


def reopened_after_first_closed(p):
    first = [d for d in run("view.switchWindows")["documents"] if d["active"]][0]
    opened(p)
    run("file.new")
    time.sleep(4)
    run("view.switchWindows", id=first["id"])
    run("file.close", force=True)
    shows(p, 0, "closed with its window")
    opened(p)


serve()
for how in ("close button",):
    scenario("panel never opened", never, how=how)
    scenario("panel open", opened, how=how)
    scenario("panel opened and closed", opened_closed, how=how)
    scenario("panel open", opened, how=how, lang="en")
    scenario("panel open, the language switched", switched, how=how)
for _ in range(4):
    scenario("panel never opened", never)
    scenario("panel open", opened)
    scenario("panel open, a second document window", second_window)
    scenario("panel reopened after its first window closed", reopened_after_first_closed, lang="en")
    scenario("panel open, the language switched", switched)
(OUT / "hang-report.txt").write_text("\n".join(LINES) + "\n", encoding="utf-8")
print("\n".join(LINES))

"""CI only, temporary: how long each way of closing takes a person, against 0.20.15, and what the folded Styles opens.

usage: python ai-hang-check.py OLD_DIR NEW_DIR OUT_DIR   (same setup as ai-exe-check.py, whose helpers it uses)
"""

from pathlib import Path

exec(Path(__file__).with_name("ai-exe-check.py").read_text(encoding="utf-8").split('work = OUT / "work"')[0])

LINES = []
PROFILES = Path(os.environ["LOCALAPPDATA"]) / "Waraq" / "ai"
new, old = NEW / "WriteWaraq.exe", OLD / "writewaraq.exe"


def say(line):
    LINES.append(line)
    print(line, flush=True)


def windows(pid):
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


def key(code, up=False):
    ctypes.windll.user32.keybd_event(code, 0, 2 if up else 0, 0)


def panel(state):
    if state != "never":
        run("ui.assistant", provider="Claude")
        shows(program, 1, "open")
        time.sleep(4)
    if state == "closed":
        run("ui.assistant", provider="Claude")
        shows(program, 0, "closed")
        time.sleep(1)


def fresh(exe):
    global program
    shutil.rmtree(SETTINGS, ignore_errors=True)
    program = start(exe)
    maximise(program.pid)
    close_dialogs()
    time.sleep(2)


def close_and_time(how):
    """Acts as the person would, then times the windows leaving the screen and the program ending."""
    if how == "close button":
        mouse(1895, 11)
        time.sleep(0.5)
        began = time.time()
        mouse(1895, 11, press=True)
        began += 0.5  # mouse() waits this long around its own press
    elif how == "Alt+F4":
        mouse(1500, 11, press=True)  # the title bar, so the window has the keyboard
        began = time.time()
        key(0x12)
        key(0x73)
        key(0x73, up=True)
        key(0x12, up=True)
    else:  # what Restart now calls
        began = time.time()
        run("ui.quit", force=True)
    gone = None
    while program.poll() is None and time.time() - began < 90:
        if gone is None and not windows(program.pid):
            gone = time.time() - began
        time.sleep(0.1)
    ended = None if program.poll() is None else time.time() - began
    if gone is None:
        gone = ended
    return "over 90" if gone is None else f"{gone:.1f}", "over 90" if ended is None else f"{ended:.1f}"


def closing(label, exe, state, how):
    try:
        fresh(exe)
        panel(state)
        count = len(windows(program.pid))
        gone, ended = close_and_time(how)
        time.sleep(6)
        say(f"{label}, panel {state}, {how}: windows gone after {gone} s, ended after {ended} s; windows before {count}; page processes left {page_processes()}")
    except Exception as e:  # noqa: BLE001
        traceback.print_exc()
        say(f"ERROR {label}, panel {state}, {how}: {str(e)[:200]}")
    finally:
        program.poll() is None and program.kill()
        time.sleep(4)


def signed_in_after(how):
    """The stand-in's cookie, set just before closing, comes back to the next start."""
    try:
        shutil.rmtree(PROFILES, ignore_errors=True)
        REQUESTS.clear()
        fresh(new)
        panel("open")
        close_and_time(how)
        time.sleep(6)
        first = len(REQUESTS)
        fresh(new)
        panel("open")
        ok = len(REQUESTS) > first and REQUESTS[-1][2]
        say(f"sign-in after {how}: {'kept' if ok else 'LOST'} {REQUESTS[first:]}")
    except Exception as e:  # noqa: BLE001
        traceback.print_exc()
        say(f"ERROR sign-in after {how}: {str(e)[:200]}")
    finally:
        program.poll() is None and program.kill()
        time.sleep(4)


def styles(exe, label, state):
    """The folded Styles button at a narrow width: what a person's click opens, and whether the page leaves."""
    try:
        fresh(exe)
        maximise(program.pid, 9)
        call("ui.resize", {"width": 1000, "height": 700})
        time.sleep(3)
        if state == "open":
            panel("open")
        shot(f"styles-{label}-{state}-before")
        left, top = window_corner(program.pid, "")
        mouse(left + 137, top + 139)
        time.sleep(1)
        mouse(left + 137, top + 139, press=True)
        seen = []
        for _ in range(10):
            seen.append(len(pages(program.pid)))
            time.sleep(0.3)
        shot(f"styles-{label}-{state}-after")
        say(f"styles {label}, panel {state}: page windows showing after the click {seen}; window at {left},{top}")
    except Exception as e:  # noqa: BLE001
        traceback.print_exc()
        say(f"ERROR styles {label}, panel {state}: {str(e)[:200]}")
    finally:
        program.poll() is None and program.kill()
        time.sleep(4)


serve()
styles(old, "0.20.15", "never")
styles(new, "new", "never")
styles(new, "new", "open")
for _ in range(2):
    for how in ("close button", "Alt+F4", "ui.quit"):
        closing("0.20.15", old, "never", how)
        for state in ("never", "open", "closed"):
            closing("new", new, state, how)
for how in ("close button", "Alt+F4", "ui.quit"):
    signed_in_after(how)
(OUT / "hang-report.txt").write_text("\n".join(LINES) + "\n", encoding="utf-8")

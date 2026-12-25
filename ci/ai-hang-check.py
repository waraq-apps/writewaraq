"""CI only, temporary: close many times, both ways of quitting, until something sticks.

usage: python ai-hang-check.py OLD_DIR NEW_DIR OUT_DIR   (helpers from ai-exe-check.py)
"""

from pathlib import Path

exec(Path(__file__).with_name("ai-exe-check.py").read_text(encoding="utf-8").split('work = OUT / "work"')[0])

LINES = []
new, old = NEW / "WriteWaraq.exe", OLD / "writewaraq.exe"
PROFILES = Path(os.environ["LOCALAPPDATA"]) / "Waraq" / "ai"


def say(line):
    LINES.append(line)
    print(line, flush=True)
    (OUT / "hang-report.txt").write_text("\n".join(LINES) + "\n", encoding="utf-8")


def panel():
    run("ui.assistant", provider="Claude")
    time.sleep(5)


def second(p):
    run("file.new")
    began, i = time.time(), 0
    while len(windows(p.pid)) < 2 and time.time() - began < 60:
        i += 1
        mouse(600 + i % 40, 600)
        time.sleep(0.3)


def nothing(p):
    pass


def two(p):
    second(p)


def used(p):
    panel()


def long(p):
    """As the sessions that stuck: the panel used, two documents, the theme and the language changed under it."""
    panel()
    second(p)
    panel()
    for theme in ("dark", "light", "dark"):
        run("ui.theme", value=theme)
        time.sleep(2)
    run("ui.language", value="en")
    time.sleep(6)
    run("ui.assistant", provider="Claude")
    time.sleep(1)
    run("ui.assistant", provider="Claude")
    time.sleep(3)


SCENARIOS = [("0.20.15, two documents, no panel", old, two), ("new, two documents, no panel", new, two),
             ("new, one document, panel used", new, used), ("new, long session", new, long),
             ("0.20.15, one document", old, nothing)]
serve()
began_all, n, counts = time.time(), 0, {}
while n < 200 and time.time() - began_all < 100 * 60:
    name, exe, use = SCENARIOS[n % len(SCENARIOS)]
    how = ("app.quit", "ui.quit")[(n // len(SCENARIOS)) % 2]
    n += 1
    shutil.rmtree(SETTINGS, ignore_errors=True)
    shutil.rmtree(PROFILES, ignore_errors=True)
    p = None
    try:
        p = start(exe)
        maximise(p.pid)
        close_dialogs()
        run("file.new")
        use(p)
        close_dialogs()
        count = len(windows(p.pid))
        began = time.time()
        try:
            if how == "app.quit":
                call("app.quit", {"force": True})
            else:
                run("ui.quit", force=True)
        except Exception as e:  # noqa: BLE001
            say(f"{n}. quit call: {e}")
        try:
            p.wait(60)
            say(f"{n}. {name}, {how}: ended after {time.time() - began:.1f} s; windows before {count}")
        except subprocess.TimeoutExpired:
            left = windows(p.pid)
            shot(f"stuck-{n}")
            say(f"{n}. STUCK {name}, {how}: windows before {count}, now {len(left)}; {stuck(p, n, began)}")
        counts[name] = counts.get(name, 0) + 1
    except Exception as e:  # noqa: BLE001
        traceback.print_exc()
        say(f"{n}. ERROR {name}: {str(e)[:200]}")
    finally:
        p and p.poll() is None and p.kill()
        time.sleep(3)
say(f"closes per scenario: {counts}")

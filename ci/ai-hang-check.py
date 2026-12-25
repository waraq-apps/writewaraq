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


def scenario(name, use, how="quit", lang="ar"):
    shutil.rmtree(SETTINGS, ignore_errors=True)
    shutil.rmtree(PROFILES, ignore_errors=True)
    p = None
    try:
        p = start(NEW / "WriteWaraq.exe")
        if lang != "ar":
            run("ui.language", value=lang)
        maximise(p.pid)
        close_dialogs()
        run("file.new")
        use(p)
        close_dialogs()
        if how == "quit":
            call("app.quit", {"force": True})
        else:
            subprocess.run(["taskkill", "/PID", str(p.pid)], capture_output=True)
        try:
            p.wait(30)
            result = "closed"
        except subprocess.TimeoutExpired:
            result = "STAYS OPEN"
            shot(f"hang-{len(LINES) + 1}")
            stacks(p.pid, f"hang-{len(LINES) + 1}-stacks")
        time.sleep(5)
        LINES.append(f"{len(LINES) + 1}. {result}: {name} [{lang}, {how}]; page processes left: {page_processes()}")
    except Exception as e:  # noqa: BLE001
        traceback.print_exc()
        LINES.append(f"{len(LINES) + 1}. ERROR: {name}: {str(e)[:200]}")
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


serve()
for lang in ("ar", "en"):
    scenario("panel never opened", never, lang=lang)
    scenario("panel opened and closed", opened_closed, lang=lang)
    scenario("panel open", opened, lang=lang)
scenario("panel open, then the language switched", switched)
scenario("panel open, a second document window", second_window)
scenario("panel hidden under the File page", hidden_by_file)
for lang in ("ar", "en"):
    scenario("panel open", opened, how="close message", lang=lang)
    scenario("panel opened and closed", opened_closed, how="close message", lang=lang)
(OUT / "hang-report.txt").write_text("\n".join(LINES) + "\n", encoding="utf-8")
print("\n".join(LINES))

#!/usr/bin/env python3
"""Fails if the interface names another company's product (rule N5).

The program names files by their kind ("document", «مستند»), never by another vendor's product. This
check reads every string literal of the program's source outside its tests and comments, and the Arabic
catalog rows those strings look up, and fails on any product name in them. The target is zero hits.

  python tools/no-vendor-names.py                  check the source
  python tools/no-vendor-names.py <i18n checkout>  also the Arabic translations (after patch_i18n.py)

Technical text the user never reads stays allowed: XML namespaces and other addresses.
"""
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
ENGLISH = re.compile(
    r"\b(Microsoft|Google|Excel|PowerPoint|Outlook|OneDrive|MS Word)\b"
    r"|\bOffice \d"
    r"|\bWord(?:'s| (?:document|Document|template|Template|XML|20\d\d|97|Macro|sources|ink|file|files)\b)"
)
ARABIC = re.compile(
    r"وورد|مايكروسوفت|مايكروسفت|جوجل|غوغل|قوقل|إكسل|اكسل|باوربوينت|أوفيس|اوفيس|أوتلوك|"
    r"\b(Word|Microsoft|Google|Excel|PowerPoint|Office|Outlook)\b"
)
TECHNICAL = re.compile(r"://|schemas\.|urn:")
LITERAL = re.compile(r'r(#*)"(.*?)"\1|"((?:[^"\\\n]|\\.)*)"', re.S)


def interface_source(path: pathlib.Path) -> str:
    """The file's code outside its test module and its full-line comments."""
    text = path.read_text(encoding="utf-8", errors="replace")
    cut = re.search(r"^#\[cfg\(test\)\]\s*\n\s*(pub(\(\w+\))?\s+)?mod\s", text, re.M)
    if cut:
        text = text[: cut.start()]
    return "\n".join(line for line in text.split("\n") if not line.lstrip().startswith("//"))


def is_test(path: pathlib.Path) -> bool:
    return "tests" in path.parts or path.name in ("tests.rs", "test_harness.rs") or path.stem.endswith("_tests")


def main() -> int:
    sys.stdout.reconfigure(encoding="utf-8")
    hits = []
    literals = set()
    for path in sorted(ROOT.glob("crates/*/src/**/*.rs")):
        # Font family names (the fonts' own names) and the system's font folders are looked up, never shown as ours.
        if is_test(path) or path.parts[len(ROOT.parts) + 1] == "fonts":
            continue
        for m in LITERAL.finditer(interface_source(path)):
            s = m.group(2) if m.group(2) is not None else m.group(3)
            literals.add(s)
            if ENGLISH.search(s) and not TECHNICAL.search(s):
                hits.append(f"{path.relative_to(ROOT).as_posix()}: {s[:120]}")
    if len(sys.argv) > 1:
        ar = pathlib.Path(sys.argv[1]) / "locales" / "ar"
        for name in ("wordwaraq.tsv", "common.tsv"):
            for line in (ar / name).read_text(encoding="utf-8").split("\n"):
                cols = line.rstrip("\r").split("\t")
                if len(cols) >= 3 and cols[1] in literals and ARABIC.search(cols[2]):
                    hits.append(f"ar/{name}: {cols[1][:60]} → {cols[2][:80]}")
    for h in hits:
        print(h)
    print(f"{len(hits)} product names of other vendors in the interface text")
    return 1 if hits else 0


if __name__ == "__main__":
    sys.exit(main())

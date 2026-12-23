"""Nothing added to a printed page: for every manifest entry printed from a source, the text the printer
wrote that is not in the source, and above all a date, a file path or a page count, which a print header or
footer adds when nobody asked for one.

Usage: python added-text.py MANIFEST
Exit 1 when a printed page carries a date, a path or a page count that its source does not.
"""
import json
import re
import sys

import pypdf

PATTERNS = {
    "a date": re.compile(r"\b\d{1,4}[/.\-]\d{1,2}[/.\-]\d{2,4}\b|\b\d{1,2}:\d{2}\b"),
    "a file path": re.compile(r"[A-Za-z]:\\|\\\\|\.docx\b|\.pdf\b|/tmp/|AppData", re.IGNORECASE),
    "a page count": re.compile(r"\bpage\s*\d+\s*(of|/)\s*\d+|\b\d+\s*/\s*\d+\b|صفحة\s*\d+|\d+\s*من\s*\d+", re.IGNORECASE),
}


def page_texts(path):
    return [(p.extract_text() or "") for p in pypdf.PdfReader(path).pages]


def main():
    entries = json.load(open(sys.argv[1], encoding="utf-8"))["entries"]
    bad = 0
    for e in entries:
        src = e.get("source")
        if not src or src == e["file"]:
            continue
        printed, source = page_texts(e["file"]), page_texts(src)
        words = sum(len(t.split()) for t in printed)
        print(f"{e['label']}: {len(printed)} page(s), {words} word(s) of text the printer kept")
        if words == 0:
            print("  the printed PDF keeps no text: only the pictures (check-pdf.py and an eye) can show an added line")
        for i, text in enumerate(printed):
            have = source[i] if i < len(source) else ""
            for what, rx in PATTERNS.items():
                for m in rx.finditer(text):
                    if m.group(0) not in have:
                        print(f"  FAIL page {i + 1}: {what} that the document does not have: {m.group(0)!r}")
                        bad += 1
            extra = [w for w in set(text.split()) if w not in have]
            if extra:
                print(f"  page {i + 1}: {len(extra)} word(s) not found in the source's text, first: {sorted(extra)[:12]}")
    print("added-text: " + ("FAILED" if bad else "nothing added"))
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())

"""The order of Arabic words around punctuation, numbers and English words on a page, against an independent
reference (python-bidi, an implementation of the Unicode Bidirectional Algorithm), not the program's own output.

Only the right-to-left lines (Arabic as a user types it) can fail; a left-to-right line that differs is noted,
since Word orders those by the runs' own direction and language rather than plain UAX #9.

Each test sentence is written twice in the document, once in a right-to-left paragraph and once in a left-to-right
one (CASES below, in that order, at the top of page 1). For every PDF given, the glyphs of each such line are put in
their left-to-right order on the page and cut into tokens: an Arabic word (known by its letters), an English word,
a number, a punctuation mark. The reference reorders the same sentence with the paragraph's base direction and is cut
the same way. Brackets count as one token kind, so a bracket drawn mirrored is not mistaken for a wrong order.

Usage: python bidi-order.py PDF [PDF ...]       exit 1 when a line's order differs from the reference
       python bidi-order.py --cases            print the sentences, one per line, for the document
"""
import sys
import unicodedata

CASES = [
    "عروض ورق: مرحباً بالعالم",
    "عروض ورق، مرحباً بالعالم.",
    "عروض/ورق - مرحباً (بالعالم) 2026 Waraq.",
]
WORDS = ["عروض", "ورق", "مرحباً", "بالعالم"]


def get_display(text, base):
    try:
        from bidi import get_display as gd  # python-bidi 0.5+
    except ImportError:
        from bidi.algorithm import get_display as gd  # 0.4
    return gd(text, base_dir=base)


def is_arabic(c):
    return "\u0600" <= c <= "\u06ff" and unicodedata.category(c).startswith("L")


def letters_key(s):
    return "".join(sorted(c for c in unicodedata.normalize("NFKC", s) if is_arabic(c)))


KEYS = {letters_key(w): f"<{w}>" for w in WORDS}


def tokens(visual):
    """Left-to-right tokens of a visual string: <word> for an Arabic word, Latin words and numbers as written,
    each punctuation mark alone (brackets as «()»), spaces dropped."""
    out, i, s = [], 0, unicodedata.normalize("NFKC", visual)
    while i < len(s):
        c = s[i]
        if c.isspace() or unicodedata.category(c) == "Mn":
            i += 1
        elif is_arabic(c):
            j = i
            while j < len(s) and (is_arabic(s[j]) or unicodedata.category(s[j]) == "Mn"):
                j += 1
            out.append(KEYS.get(letters_key(s[i:j]), "<?" + s[i:j] + ">"))
            i = j
        elif c.isalpha() or c.isdigit():
            j = i
            while j < len(s) and (s[j].isalpha() or s[j].isdigit()) and not is_arabic(s[j]):
                j += 1
            out.append(s[i:j])
            i = j
        else:
            out.append("()" if c in "()" else c)
            i += 1
    return out


def reference(sentence, base):
    # Each Arabic word stands as itself: python-bidi reverses its letters, which `tokens` reads by their letters.
    return tokens(get_display(sentence, base))


def pdf_lines(path):
    import pdfplumber

    with pdfplumber.open(path) as pdf:
        page = pdf.pages[0]
        chars = [c for c in page.chars if c["text"].strip()]
    rows = []
    for c in sorted(chars, key=lambda c: (round(c["top"]), c["x0"])):
        mid = (c["top"] + c["bottom"]) / 2
        for r in rows:
            if abs(r["mid"] - mid) < 3:
                r["chars"].append(c)
                break
        else:
            rows.append({"mid": mid, "chars": [c]})
    rows.sort(key=lambda r: r["mid"])
    return ["".join(c["text"] for c in sorted(r["chars"], key=lambda c: c["x0"])) for r in rows]


def main():
    if sys.argv[1:] == ["--cases"]:
        sys.stdout.reconfigure(encoding="utf-8")
        print("\n".join(CASES))
        return 0
    sys.stdout.reconfigure(encoding="utf-8")
    bad = 0
    for path in sys.argv[1:]:
        try:
            lines = pdf_lines(path)
        except Exception as e:  # noqa: BLE001 - reported, not hidden
            print(f"{path}: cannot read its text ({e})")
            bad += 1
            continue
        # The test lines: those whose tokens hold a known Arabic word, in page order.
        found = [l for l in lines if any(t in KEYS.values() for t in tokens(l))]
        if not found:
            print(f"{path}: no text layer with the test sentences (a picture-only PDF): look at the pages instead")
            continue
        print(f"{path}:")
        want = [(s, base) for s in CASES for base in ("R", "L")]
        for (sentence, base), line in zip(want, found):
            got, ref = tokens(line), reference(sentence, base)
            ok = got == ref
            # Arabic as a user types it (a right-to-left paragraph) must match. In a left-to-right paragraph Word
            # follows the runs' own direction and language, not plain UAX #9, so a difference there is noted only.
            bad += 0 if ok or base == "L" else 1
            kind = "right-to-left" if base == "R" else "left-to-right"
            print(f"  {'ok  ' if ok else ('FAIL' if base == 'R' else 'note')} {kind}: {sentence}")
            if not ok:
                print(f"       page, left to right:      {' '.join(got)}")
                print(f"       reference, left to right: {' '.join(ref)}")
        if len(found) < len(want):
            print(f"  FAIL only {len(found)} of the {len(want)} test lines found")
            bad += 1
    print("bidi-order: " + ("FAILED" if bad else "all lines in the reference order"))
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())

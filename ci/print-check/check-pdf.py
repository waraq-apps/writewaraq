#!/usr/bin/env python3
"""Waraq release print check, part 2 of 2 (shared by every Waraq program).

Reads the manifest a program's own print test wrote (one entry per PDF: each job as sent, what
the file printer made of it, and the program's own export) and checks each PDF:

  * page count equals the program's laid-out count;
  * every page has the expected paper size and orientation (MediaBox with /Rotate, within 3 pt);
  * no page is blank (it has ink when drawn);
  * Arabic text is present where the entry says so: U+0600..U+06FF in the extracted text, or,
    for a printer's output that keeps no text layer, every page's TEXT drawn like the job as sent
    (`source`), whose Arabic is checked as text;
  * with `source`, every printed page's text matches the page sent (see below).

How "matches" is measured (0.20.15; the earlier 40 x 40 tile measure scored right prints 0.74 for
small differences in how a printer draws a letter): both pages are drawn at 300 dpi; dark pixels
are ink, without rows and columns that are mostly ink (rules, borders).
  * Lines: the ink is cut into lines. The printed page must have as many lines as the page sent,
    and every line, and the text block as a whole, must stand within 1 mm of where it was sent.
  * Letters: every letter shape of the page sent (a joined Arabic word part, a digit, a dot group)
    is looked for at its place on the printed page, allowing a shift of up to 2 pixels (0.17 mm);
    the F1 of ink within 1 pixel is taken, and the page's score is the lowest of them. It must be
    at least GLYPH_THRESHOLD.
A printer that keeps no text layer (Microsoft Print To PDF) leaves no Arabic as text: that is a
note, not a failure, for a printed copy compared with its job; the program's own export must carry
its Arabic as text.

The check proves it can tell, on every printed page: damaged copies of that page must each fail:
  * boxes      - every glyph shape replaced by its outline box (missing-font "tofu");
  * removed    - every third glyph shape erased;
  * mirrored   - every glyph shape flipped left to right;
  * line-gone  - one line missing;
  * swapped    - two neighbouring lines swapped;
  * reversed   - the words of every line in reverse order (Arabic laid out left to right);
  * moved      - the page moved 5 mm right and down;
  * blank      - a blank page.
All scores are printed. A damaged copy that passes fails the check (the measure is too weak).

Manifest (JSON): {"entries": [{"label": "...", "file": "...", "pages": 3,
    "page_size": [595.3, 841.9], "arabic": true, "source": "optional: the PDF as sent"}, ...]}

Usage: python check-pdf.py [manifest.json] [--pictures DIR] [--self-test FIXTURES]
--self-test first proves the measure on real pages: FIXTURES/sent.pdf, printed-ok.pdf (must pass)
and any printed-*.pdf that is wrong, such as printed-boxes.pdf and printed-unjoined.pdf (must fail).
Needs: pip install pypdf pypdfium2 numpy scipy pillow
--pictures writes every printed page beside the page sent (readable resolution) for the gate.
"""
import json
import os
import sys

import numpy as np
import pypdfium2 as pdfium
from PIL import Image
from pypdf import PdfReader
from scipy import ndimage

TOLERANCE = 3.0  # points
GLYPH_THRESHOLD = 0.95  # the lowest letter score a printed page must reach against the page sent
# Measured 24 Dec 2026 on 0.20.14's prints (Microsoft Print To PDF, runs 51519504203 and 51518793021):
# right pages 0.992-0.994, the fixture printed-ok 0.994; two lines swapped 0.00-0.914, every other
# damaged copy 0.00-0.17; a print in another font than the job sent 0.000.
DPI = 150  # drawing resolution of the gate pictures
CMP_DPI = 300  # drawing resolution for comparing
MM = CMP_DPI / 25.4  # pixels per millimetre when comparing
PLACE_TOLERANCE = 1.0  # mm: how far a line or the text block may stand from where it was sent
SHIFT = 2  # pixels a letter may be shifted at CMP_DPI
MIN_GLYPH = 60  # pixels: smaller ink specks are not letters


def page_size(page):
    box = page.mediabox
    w, h = float(box.width), float(box.height)
    if int(page.get("/Rotate", 0) or 0) % 180 == 90:
        w, h = h, w
    return w, h


def draw(path, dpi=DPI):
    doc = pdfium.PdfDocument(path)
    return [doc[i].render(scale=dpi / 72, grayscale=True).to_pil().convert("L") for i in range(len(doc))]


def text_ink(img):
    """Dark pixels, without rows or columns that are mostly ink (rules, borders, fills)."""
    m = np.asarray(img) < 140
    rows = m.mean(axis=1) > 0.5
    cols = m.mean(axis=0) > 0.5
    m = m.copy()
    m[rows, :] = False
    m[:, cols] = False
    return m


def lines(m):
    """The text lines of an ink mask, top to bottom: (top, bottom, left, right) in pixels."""
    rows = ndimage.binary_closing(m.any(axis=1), structure=np.ones(13))
    labels, _ = ndimage.label(rows)
    out = []
    for sl in ndimage.find_objects(labels):
        y0, y1 = sl[0].start, sl[0].stop
        band = m[y0:y1]
        ys, xs = np.nonzero(band.any(axis=1))[0], np.nonzero(band.any(axis=0))[0]
        if len(xs):
            out.append((y0 + ys[0], y0 + ys[-1] + 1, xs[0], xs[-1] + 1))
    return out


def words(m, line):
    """The words of a line (ink runs apart by 12 pixels or more), left to right."""
    y0, y1, x0, x1 = line
    cols = ndimage.binary_closing(m[y0:y1, x0:x1].any(axis=0), structure=np.ones(12))
    labels, _ = ndimage.label(cols)
    return [(y0, y1, x0 + sl[0].start, x0 + sl[0].stop) for sl in ndimage.find_objects(labels)]


def glyphs(m, line):
    """The letter shapes of a line: its connected ink parts of MIN_GLYPH pixels or more."""
    y0, y1, x0, x1 = line
    labels, _ = ndimage.label(m[y0:y1, x0:x1], structure=np.ones((3, 3)))
    out = []
    for i, sl in enumerate(ndimage.find_objects(labels), 1):
        if sl is not None and (labels[sl] == i).sum() >= MIN_GLYPH:
            out.append((y0 + sl[0].start, y0 + sl[0].stop, x0 + sl[1].start, x0 + sl[1].stop))
    return out


def f1(a, b):
    """F1 of the ink of two equal windows, counting ink that finds ink within 1 pixel."""
    na, nb = a.sum(), b.sum()
    if na == 0 and nb == 0:
        return 1.0
    if na == 0 or nb == 0:
        return 0.0
    p = (b & ndimage.binary_dilation(a)).sum() / nb
    r = (a & ndimage.binary_dilation(b)).sum() / na
    return 2 * p * r / (p + r) if p + r else 0.0


def glyph_score(sent, printed, box, dy, dx):
    """The best F1 of the letter at `box` against the printed page, offset by the line's own
    (dy, dx) and shifted up to SHIFT pixels either way."""
    y0, y1, x0, x1 = box
    pad = SHIFT + 1
    a = sent[max(0, y0 - pad) : y1 + pad, max(0, x0 - pad) : x1 + pad]
    best = 0.0
    for sy in range(-SHIFT, SHIFT + 1):
        for sx in range(-SHIFT, SHIFT + 1):
            ty, tx = max(0, y0 - pad + dy + sy), max(0, x0 - pad + dx + sx)
            b = printed[ty : ty + a.shape[0], tx : tx + a.shape[1]]
            if b.shape == a.shape:
                best = max(best, f1(a, b))
    return best


def compare(sent, printed):
    """(problems, lowest letter score) of a printed page's ink against the page sent's."""
    problems = []
    ls, lp = lines(sent), lines(printed)
    if not ls:
        return problems, 1.0
    if not lp:
        return ["the printed page has no text"], 0.0
    block = lambda ll: (min(l[0] for l in ll), max(l[1] for l in ll), min(l[2] for l in ll), max(l[3] for l in ll))
    off = max(abs(a - b) for a, b in zip(block(ls), block(lp))) / MM
    if off > PLACE_TOLERANCE:
        problems.append(f"the text block stands {off:.1f} mm from where it was sent")
    if len(ls) != len(lp):
        problems.append(f"{len(lp)} lines printed for {len(ls)} sent")
        return problems, 0.0
    worst = 1.0
    misplaced = []
    for n, (a, b) in enumerate(zip(ls, lp), 1):
        off = max(abs(x - y) for x, y in zip(a, b)) / MM
        if off > PLACE_TOLERANCE:
            misplaced.append(f"line {n} stands {off:.1f} mm from where it was sent")
        dy, dx = b[0] - a[0], b[3] - a[3]
        for box in glyphs(sent, a):
            worst = min(worst, glyph_score(sent, printed, box, dy, dx))
    problems.extend(misplaced[:3])
    if len(misplaced) > 3:
        problems.append(f"and {len(misplaced) - 3} more lines out of place")
    if worst < GLYPH_THRESHOLD:
        problems.append(f"a letter does not match the page sent (lowest letter score {worst:.3f} < {GLYPH_THRESHOLD})")
    return problems, worst


def damaged(m):
    """The three damaged copies of a page's text ink."""
    labels, n = ndimage.label(m, structure=np.ones((3, 3)))
    boxes, removed, mirrored = np.zeros_like(m), m.copy(), np.zeros_like(m)
    for i, sl in enumerate(ndimage.find_objects(labels), 1):
        if sl is None:
            continue
        part = labels[sl] == i
        y0, y1, x0, x1 = sl[0].start, sl[0].stop - 1, sl[1].start, sl[1].stop - 1
        boxes[y0, x0 : x1 + 1] = boxes[y1, x0 : x1 + 1] = True
        boxes[y0 : y1 + 1, x0] = boxes[y0 : y1 + 1, x1] = True
        if i % 3 == 0:
            removed[sl][part] = False
        mirrored[sl] |= part[:, ::-1]
    out = {"boxes": boxes, "removed": removed, "mirrored": mirrored}
    ll = lines(m)
    if ll:
        gone = m.copy()
        y0, y1, _, _ = ll[len(ll) // 2]
        gone[max(0, y0 - 3) : y1 + 3] = False
        out["line-gone"] = gone
    if len(ll) >= 2:
        swapped = m.copy()
        i = len(ll) // 2 - 1 if len(ll) > 2 else 0
        a, b = ll[i], ll[i + 1]
        h = min(max(a[1] - a[0], b[1] - b[0]) + 12, b[0] - a[0])
        top_a, top_b = max(0, a[0] - 6), max(0, b[0] - 6)
        block_a, block_b = m[top_a : top_a + h].copy(), m[top_b : top_b + h].copy()
        if block_a.shape == block_b.shape:
            swapped[top_a : top_a + h], swapped[top_b : top_b + h] = block_b, block_a
            out["swapped"] = swapped
    reversed_ = m.copy()
    for line in ll:
        y0, y1 = line[0], line[1]
        ws = words(m, line)
        parts = [m[y0:y1, w[2] : w[3]].copy() for w in ws]
        gaps = [ws[k + 1][2] - ws[k][3] for k in range(len(ws) - 1)][::-1] + [0]
        reversed_[y0:y1, line[2] : line[3]] = False
        x = line[2]
        for part, gap in zip(parts[::-1], gaps):
            reversed_[y0:y1, x : x + part.shape[1]] = part
            x += part.shape[1] + gap
    if (reversed_ != m).any():  # a page of one-word lines reads the same either way
        out["reversed"] = reversed_
    d = round(5 * MM)
    moved = np.zeros_like(m)
    moved[d:, d:] = m[:-d, :-d]
    out["moved"] = moved
    out["blank"] = np.zeros_like(m)
    return out


def fonts_note(reader):
    fonts, mapped = set(), set()
    for page in reader.pages:
        res = page.get("/Resources") or {}
        for _, ref in (res.get("/Font") or {}).items():
            f = ref.get_object()
            name = str(f.get("/BaseFont", "?"))
            fonts.add(name)
            if "/ToUnicode" in f:
                mapped.add(name)
    return f"{len(fonts)} fonts, {len(mapped)} with a text map"


def check(entry, pictures):
    label, path = entry["label"], entry["file"]
    problems, notes = [], []
    reader = PdfReader(path)
    pages = reader.pages
    if len(pages) != entry["pages"]:
        problems.append(f"{len(pages)} pages, expected {entry['pages']}")
    want = entry.get("page_size")
    text = ""
    for i, page in enumerate(pages, 1):
        w, h = page_size(page)
        if want and (abs(w - want[0]) > TOLERANCE or abs(h - want[1]) > TOLERANCE):
            problems.append(f"page {i} is {w:.1f} x {h:.1f} pt, expected {want[0]:.1f} x {want[1]:.1f}")
        try:
            text += page.extract_text() or ""
        except Exception as e:
            notes.append(f"page {i} text not readable: {e}")
    drawn = draw(path)
    for i, img in enumerate(drawn, 1):
        if (np.asarray(img) < 200).mean() < 0.002:
            problems.append(f"page {i} is blank")
    arabic = sum(1 for c in text if "\u0600" <= c <= "\u06ff")
    matched = None
    if entry.get("source"):
        sent = draw(entry["source"])
        sent_fine, drawn_fine = draw(entry["source"], CMP_DPI), draw(path, CMP_DPI)
        if len(sent) != len(drawn):
            problems.append(f"{len(drawn)} pages printed for {len(sent)} sent")
        matched = len(sent) == len(drawn)
        for i, (s, p, sf, pf) in enumerate(zip(sent, drawn, sent_fine, drawn_fine), 1):
            ms, mp = text_ink(sf), text_ink(pf)
            wrong, real = compare(ms, mp)
            bad = {name: compare(ms, m) for name, m in damaged(mp).items()}
            line = f"page {i}: printed {real:.3f}; damaged copies " + ", ".join(f"{k} {'fails' if v[0] else 'PASSES'} ({v[1]:.3f})" for k, v in bad.items())
            notes.append(line + f" (letter threshold {GLYPH_THRESHOLD}, place within {PLACE_TOLERANCE} mm)")
            if wrong:
                matched = False
                problems.extend(f"page {i}: {w}" for w in wrong)
            for k, v in bad.items():
                if not v[0]:
                    problems.append(f"page {i}: the measure cannot tell a '{k}' page ({v[1]:.3f})")
            if pictures:
                stem = os.path.splitext(os.path.basename(path))[0]
                both = Image.new("L", (s.width + p.width + 20, max(s.height, p.height)), 128)
                both.paste(s, (0, 0))
                both.paste(p, (s.width + 20, 0))
                both.save(os.path.join(pictures, f"{stem}-page{i}-sent-left-printed-right.png"))
    if entry.get("arabic") and arabic == 0:
        # A printer that keeps no text layer (Microsoft Print To PDF) leaves no Arabic as text: a property
        # of that printer, not a print fault. The page comparison above decides whether the print is right.
        if entry.get("source") and os.path.abspath(entry["source"]) != os.path.abspath(path):
            notes.append("no text layer from the printer (" + fonts_note(reader) + "): information, not a failure")
        else:
            problems.append("no Arabic text found (" + fonts_note(reader) + ")")
    size = f"{page_size(pages[0])[0]:.0f}x{page_size(pages[0])[1]:.0f}" if len(pages) else "-"
    status = "OK  " if not problems else "FAIL"
    print(f"{status} {label}: {len(pages)} pages, {size} pt, {arabic} Arabic letters as text ({path})")
    for n in notes:
        print(f"     . {n}")
    for p in problems:
        print(f"     - {p}")
    return not problems


def self_test(folder):
    """The measure must tell right from wrong on real pages: fixtures/sent.pdf against
    printed-ok.pdf must pass, and against every other printed-*.pdf (boxes, unjoined letters, ...)
    must fail. Returns True when it does."""
    sent = text_ink(draw(os.path.join(folder, "sent.pdf"), CMP_DPI)[0])
    ok = True
    for name in sorted(os.listdir(folder)):
        if not name.startswith("printed-") or not name.endswith(".pdf"):
            continue
        wrong, value = compare(sent, text_ink(draw(os.path.join(folder, name), CMP_DPI)[0]))
        should_pass = name == "printed-ok.pdf"
        right = (not wrong) == should_pass
        ok &= right
        verdict = "passes" if not wrong else "fails: " + "; ".join(wrong[:2])
        print(f"{'OK  ' if right else 'FAIL'} self-test {name}: {value:.3f} {verdict} (should {'pass' if should_pass else 'fail'})")
    return ok


def main():
    args = sys.argv[1:]
    if "--self-test" in args:
        i = args.index("--self-test")
        folder = args[i + 1]
        del args[i : i + 2]
        if not self_test(folder):
            print("print-check: the measure cannot tell right from wrong pages")
            return 1
        if not args:
            return 0
    pictures = None
    if "--pictures" in args:
        i = args.index("--pictures")
        pictures = args[i + 1]
        os.makedirs(pictures, exist_ok=True)
        del args[i : i + 2]
    manifest = json.load(open(args[0], encoding="utf-8"))
    entries = manifest["entries"]
    if not entries:
        print("FAIL the manifest has no entries")
        return 1
    ok = all([check(e, pictures) for e in entries])
    print("print-check: all passed" if ok else "print-check: FAILED")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())

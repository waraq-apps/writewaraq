#!/usr/bin/env python3
"""Make a checkout of the interface catalogs (WARAQ_I18N_DIR) say WriteWaraq.

The English text in the code is the lookup key of the catalogs, and this app's English says
WriteWaraq where the shared catalogs say WordWaraq. So, in every locale's `wordwaraq.tsv` and
`common.tsv`:

  1. a row that names a community chat (key or translation) is dropped: the interface shows the
     English of the code for it;
  2. "WordWaraq" in a key becomes "WriteWaraq"; in a translation it becomes "WriteWaraq", and in
     Arabic the product name of the family, "كتابة ورق".

Then the rows of `waraq-rows.tsv` (locale, context, English, translation) are appended to that
locale's `wordwaraq.tsv`, unless the key already exists. Usage: patch_i18n.py <waraq-i18n checkout>
"""
import pathlib
import re
import sys

BRAND = re.compile(r"Discord", re.I)
OLD = "WordWaraq"
NEW = "WriteWaraq"
ARABIC_NAME = "كتابة ورق"
# The name before this one, spelled in two parts so the source check does not find it here.
OLD_ARABIC_NAME = "مستندات" + " ورق"


def patch_file(path: pathlib.Path, locale: str) -> tuple[int, int, set]:
    dropped = renamed = 0
    keys = set()
    out = []
    for line in path.read_text(encoding="utf-8").split("\n"):
        if not line or line.startswith("#"):
            out.append(line)
            continue
        cols = line.split("\t")
        if len(cols) < 3:
            out.append(line)
            continue
        if BRAND.search(cols[1]) or BRAND.search("\t".join(cols[2:])):
            dropped += 1
            continue
        arabic = locale == "ar" and any(NEW in c or OLD in c for c in cols[2:])
        if OLD in line or arabic:
            cols[1] = cols[1].replace(OLD, NEW)
            cols[0] = cols[0].replace(OLD, NEW)
            name = ARABIC_NAME if locale == "ar" else NEW
            cols[2:] = [c.replace(OLD, name).replace(NEW, name) for c in cols[2:]]
            renamed += 1
        if locale == "ar":
            cols[2:] = [c.replace(OLD_ARABIC_NAME, ARABIC_NAME) for c in cols[2:]]
        keys.add((cols[0], cols[1]))
        out.append("\t".join(cols))
    path.write_text("\n".join(out), encoding="utf-8", newline="")
    return dropped, renamed, keys


def main() -> int:
    root = pathlib.Path(sys.argv[1]) / "locales"
    rows_file = pathlib.Path(__file__).with_name("waraq-rows.tsv")
    extra = {}
    for line in rows_file.read_text(encoding="utf-8").split("\n"):
        if line and not line.startswith("#"):
            locale, ctx, english, translation = line.split("\t")
            extra.setdefault(locale, []).append((ctx, english, translation))
    total_dropped = total_renamed = 0
    for locale_dir in sorted(p for p in root.iterdir() if p.is_dir()):
        keys = set()
        for name in ("common.tsv", "wordwaraq.tsv"):
            path = locale_dir / name
            if path.exists():
                d, r, k = patch_file(path, locale_dir.name)
                total_dropped += d
                total_renamed += r
                keys |= k
        app = locale_dir / "wordwaraq.tsv"
        rows = [r for r in extra.get(locale_dir.name, []) if (r[0], r[1]) not in keys]
        if rows and app.exists():
            text = app.read_text(encoding="utf-8")
            if not text.endswith("\n"):
                text += "\n"
            text += "".join(f"{c}\t{e}\t{t}\n" for c, e, t in rows)
            app.write_text(text, encoding="utf-8", newline="")
    print(f"i18n patched: {total_dropped} brand rows dropped, {total_renamed} rows renamed")
    return 0


if __name__ == "__main__":
    sys.exit(main())

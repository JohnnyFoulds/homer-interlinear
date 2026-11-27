"""Compare Murray's Loeb Greek (local Markdown export) with the Perseus TEI text, line by line.

Usage:  HOMER_DATA=/path/to/data python3 -I edition_diff.py

Expects in $HOMER_DATA: ILIAD1HOMERGRK.md, ILIAD2HOMERGRK.md (local Loeb exports, never committed)
and perseus/text/iliad.perseus-grc2.xml (fetched with scripts/fetch-perseus.sh).
Prints per-book line counts and the number of lines that differ after folding accents and punctuation.
This is the throwaway probe behind the findings in docs/research/findings.md; it prints counts only.
"""
import os, re, unicodedata as u
from xml.etree import ElementTree as ET

H = os.environ["HOMER_DATA"].rstrip("/") + "/"
TEI = "{http://www.tei-c.org/ns/1.0}"


def murray_books(files, marker):
    books = {}
    for f in files:
        text = open(H + f, encoding="utf-8").read()
        for m in re.finditer(r"# " + marker + r" (\S+)\n\n(.*)", text):
            lines, expected, cur = {}, 1, None
            for tok in m.group(2).split():
                if tok.isdigit() and int(tok) == expected:  # line number
                    cur, expected = expected, expected + 1
                    lines[cur] = []
                    continue
                if tok.isdigit():  # footnote marker
                    continue
                if cur:
                    lines[cur].append(tok)
            books[len(books) + 1] = lines
    return books


def tei_books(path):
    root = ET.parse(path).getroot()
    out = {}
    for div in root.iter(TEI + "div"):
        if div.get("subtype", "").lower() == "book":
            out[int(div.get("n"))] = {l.get("n"): "".join(l.itertext()).strip() for l in div.iter(TEI + "l")}
    return out


def fold(s):
    s = u.normalize("NFD", u.normalize("NFC", s))
    s = "".join(c for c in s if not u.combining(c))
    return re.sub(r"[^\w\s]", "", s).lower().split()


if __name__ == "__main__":
    murray = murray_books(["ILIAD1HOMERGRK.md", "ILIAD2HOMERGRK.md"], "ΙΛΙΑΔΟΣ")
    perseus = tei_books(H + "perseus/text/iliad.perseus-grc2.xml")
    total_lines = total_diff = 0
    for b in sorted(murray):
        m, p = murray[b], perseus.get(b, {})
        diff = sum(1 for n in m if fold(" ".join(m[n])) != fold(p.get(str(n), "")))
        total_lines += len(m); total_diff += diff
        print(f"Iliad {b:2d}: murray {len(m):4d} perseus {len(p):4d} differing {diff:3d}")
    print(f"Total: {total_lines} Murray lines parsed, {total_diff} differ after folding")

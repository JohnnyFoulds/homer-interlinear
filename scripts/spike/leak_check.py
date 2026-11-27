"""A9 leak check: fail if any git-tracked file contains Loeb text.
Loeb English: any run of 6 words from the local Murray English exports.
Loeb Greek: any run of 4 Greek words from the local Murray Greek exports that is not also in the
public Perseus TEI (so Perseus quotations pass, Loeb-specific readings fail).
Usage: python leak_check.py [HOMER_DATA]"""
import os, re, subprocess, sys, time, unicodedata
t0 = time.time()
data = sys.argv[1] if len(sys.argv) > 1 else os.environ.get("HOMER_DATA", "data")
def words(s): return re.findall(r"[^\W\d_]+(?:[’'ʼ][^\W\d_]+)*", unicodedata.normalize("NFC", s).lower())
def shingles(ws, n): return {" ".join(ws[i:i + n]) for i in range(len(ws) - n + 1)}
en, gk = set(), set()
for f in os.listdir(data):
    if not f.endswith(".md") or "HOMERCGRAM" in f: continue
    ws = words(open(os.path.join(data, f), encoding="utf-8").read())
    if "GRK" in f: gk |= shingles(ws, 4)
    else: en |= shingles([w for w in ws if w.isascii()], 6)
# Greek runs that are also in the public Perseus texts are not Loeb-specific and are allowed.
greek = re.compile(r"[\u0370-\u03ff\u1f00-\u1fff]")
pers = set()
for f in ("odyssey.perseus-grc2.xml", "iliad.perseus-grc2.xml"):
    pers |= shingles(words(re.sub(r"<[^>]+>", " ", open(os.path.join(data, "perseus/text", f), encoding="utf-8").read())), 4)
gk = {s for s in gk if greek.search(s) and s not in pers}
files = subprocess.run(["git", "ls-files"], capture_output=True, text=True, check=True).stdout.split()
hits = []
for f in files:
    if f.endswith((".woff2", ".png", ".lock")) or not os.path.isfile(f): continue
    try: ws = words(open(f, encoding="utf-8").read())
    except UnicodeDecodeError: continue
    e = [s for s in shingles([w for w in ws if w.isascii()], 6) if s in en]
    g = [s for s in shingles(ws, 4) if s in gk]
    if e or g: hits.append((f, len(e), len(g), (e + g)[:2]))
for h in hits: print("LEAK?", h[0], "english 6-grams:", h[1], "greek 4-grams:", h[2], "e.g.", h[3])
print(f"checked {len(files)} tracked files against {len(en)} English and {len(gk)} Greek shingles in {time.time() - t0:.1f} s")
sys.exit(1 if hits else 0)

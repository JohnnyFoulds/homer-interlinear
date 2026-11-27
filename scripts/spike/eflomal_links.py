"""Spike A1: run eflomal on the local Odyssey corpus and write Odyssey 1 link files.
Usage: python eflomal_links.py BUILD_DIR   (needs eflomal-align on PATH)
Writes BUILD_DIR/links/eflomal-{fwd,rev,inter,union}/seg-NNN.json for book 1 segments <= 96."""
import json, os, subprocess, sys, time
b = sys.argv[1]; a = f"{b}/aligner"
t0 = time.time()
subprocess.run(["eflomal-align", "-s", f"{a}/od.grc", "-t", f"{a}/od.en", "-f", f"{a}/fwd", "-r", f"{a}/rev",
                "--model", "3", "-v"], check=True, capture_output=True)
secs = time.time() - t0
idx = [l.rstrip("\n").split("\t") for l in open(f"{a}/od.idx")]
fwd = open(f"{a}/fwd").read().splitlines(); rev = open(f"{a}/rev").read().splitlines()
def pairs(line): return {tuple(map(int, p.split("-"))) for p in line.split()}
for name in ("fwd", "rev", "inter", "union"):
    os.makedirs(f"{b}/links/eflomal-{name}", exist_ok=True)
for (book, seg, refs), lf, lr in zip(idx, fwd, rev):
    if book != "1" or int(seg) > 96: continue
    refs = refs.split(); F, R = pairs(lf), pairs(lr)
    for name, P in (("fwd", F), ("rev", R), ("inter", F & R), ("union", F | R)):
        links = [{"g": [refs[i]], "e": [j + 1], "conf": 1.0 if (i, j) in F & R else 0.6} for i, j in sorted(P)]
        json.dump({"segment": int(seg), "links": links}, open(f"{b}/links/eflomal-{name}/seg-{int(seg):03d}.json", "w"))
print(f"eflomal on {len(idx)} segment pairs: {secs:.1f} s")

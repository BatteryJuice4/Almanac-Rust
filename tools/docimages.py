#!/usr/bin/env python3
"""docimages.py: the guide's screenshots (docs/src/img/), cut from the game test's
pictures in tests/ref/ as listed in docs/images.txt:

    <name>.png   <picture name without .png>   [app | full | X,Y,W,H]   [scale]

`app` (the default) keeps the 240 x 240 app area, `full` the whole screen, X,Y,W,H a
rectangle; scale (default 2) enlarges with whole pixels so the 1-bit art stays sharp.
The images are generated and git-ignored: tools/docs.sh runs this before mdBook.

    tools/docimages.py           write docs/src/img/ (needs Pillow)
    tools/docimages.py --check   every listed picture exists and every img/... the
                                 chapters use is listed (tests/run.sh runs it)
"""
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DOCS = os.path.join(ROOT, "docs")
REF = os.path.join(ROOT, "tests", "ref")
OUT = os.path.join(DOCS, "src", "img")


def entries():
    out = []
    with open(os.path.join(DOCS, "images.txt")) as f:
        for n, line in enumerate(f, 1):
            line = line.split("#", 1)[0].split()
            if not line:
                continue
            if len(line) < 2 or len(line) > 4 or not line[0].endswith(".png"):
                sys.exit(f"images.txt:{n}: expected NAME.png REF [crop] [scale]")
            crop = line[2] if len(line) > 2 else "app"
            scale = int(line[3]) if len(line) > 3 else 2
            out.append((n, line[0], line[1], crop, scale))
    return out


def check(ents):
    bad = 0
    names = {e[1] for e in ents}
    for n, _, ref, _, _ in ents:
        if not os.path.exists(os.path.join(REF, ref + ".png")):
            print(f"images.txt:{n}: no tests/ref/{ref}.png")
            bad += 1
    src = os.path.join(DOCS, "src")
    for md in sorted(os.listdir(src)):
        if md.endswith(".md"):
            for img in re.findall(r"img/([\w.-]+\.png)", open(os.path.join(src, md)).read()):
                if img not in names:
                    print(f"{md}: img/{img} is not in images.txt")
                    bad += 1
    return bad


def main():
    ents = entries()
    if check(ents):
        sys.exit(1)
    if "--check" in sys.argv:
        print("docimages: ok")
        return
    from PIL import Image

    os.makedirs(OUT, exist_ok=True)
    for _, name, ref, crop, scale in ents:
        im = Image.open(os.path.join(REF, ref + ".png")).convert("RGB")
        if crop == "app":
            im = im.crop((0, 0, 240, 240))
        elif crop != "full":
            x, y, w, h = (int(v) for v in crop.split(","))
            im = im.crop((x, y, x + w, y + h))
        if scale != 1:
            im = im.resize((im.width * scale, im.height * scale), Image.NEAREST)
        im.save(os.path.join(OUT, name))
    print(f"docimages: {len(ents)} images in docs/src/img")


main()

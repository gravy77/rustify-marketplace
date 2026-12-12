#!/usr/bin/env python3
"""Builds index.json, the marketplace Rustify loads.

    python3 tools/build_index.py           # write index.json (and copy fresh wasm, if built)
    python3 tools/build_index.py --check   # fail if index.json is out of date

Sources:
  plugins/catalog.json   plugin names and descriptions; modules in wasm/<id>.wasm
  lyrics/styles.json     lyrics styles, as Rustify manifests
  themes/sources.json    Spicetify color.ini files, converted like Rustify's importer
"""

import hashlib
import json
import math
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
REPO = "gravy77/rustify-marketplace"
# HEAD follows the repository's default branch.
RAW = f"https://raw.githubusercontent.com/{REPO}/HEAD"
BUILT = ROOT / "plugins/target/wasm32-unknown-unknown/release"


def slug(s: str) -> str:
    out = ""
    for c in s:
        if c.isascii() and c.isalnum():
            out += c.lower()
        elif not out.endswith("-"):
            out += "-"
    return out.strip("-")


def rgb(s: str):
    s = s.lstrip("#")
    return tuple(int(s[i : i + 2], 16) for i in (0, 2, 4))


def mix(a, b, t: float) -> str:
    # Same as Rustify: rounds half away from zero.
    m = lambda x, y: int(math.floor(x + (y - x) * t + 0.5))
    return "#" + "".join(f"{m(x, y):02x}" for x, y in zip(a, b))


# Spicetify 1.x key names (underscores already turned into dashes).
LEGACY = {
    "main-fg": "text",
    "secondary-fg": "subtext",
    "main-bg": "main",
    "sidebar-and-player-bg": "player",
    "card-bg": "card",
    "scrollbar-fg-and-selected-row-bg": "selected-row",
    "indicator-fg-and-button-bg": "button",
}


def from_spicetify_ini(theme: str, ini: str):
    """Port of addons::from_spicetify_ini in Rustify: returns (scheme, ThemeSpec) pairs."""
    sections = []
    for line in ini.splitlines():
        line = line.split(";")[0].strip()
        if line.startswith("[") and line.endswith("]"):
            sections.append((line[1:-1].strip(), {}))
        elif "=" in line and sections:
            k, v = line.split("=", 1)
            # First word only: some files put "# comment" after the value.
            v = (v.split() or [""])[0].lstrip("#")
            k = k.strip().lower().replace("_", "-")
            k = LEGACY.get(k, k)
            if len(v) == 6 and all(c in "0123456789abcdefABCDEF" for c in v):
                sections[-1][1][k] = "#" + v.lower()
    out = []
    for scheme, c in sections:
        get = lambda keys: next((c[k] for k in keys if k in c), None)
        main, text = get(["main"]), get(["text"])
        if not main or not text:
            continue
        card = get(["card", "main-elevated", "highlight"]) or mix(rgb(main), rgb(text), 0.06)
        hover = get(["highlight", "selected-row"])
        if hover is None or hover in (card, main):
            hover = mix(rgb(card), rgb(text), 0.08)
        base = get(["player", "sidebar", "shadow"]) or mix(rgb(main), (0, 0, 0), 0.35)
        subtext = get(["subtext"]) or mix(rgb(text), rgb(main), 0.35)
        accent = get(["play-button", "button", "accent"]) or text
        ok = get(["button-active", "accent-active"]) or accent
        out.append(
            (
                scheme,
                {
                    "base": base, "panel": main, "card": card, "hover": hover,
                    "text": text, "subtext": subtext, "accent": accent, "ok": ok,
                    "radius": 8, "font": "",
                },
            )
        )
    return out


def pretty(scheme: str) -> str:
    s = scheme.replace("_", " ").replace("-", " ").strip()
    return s[:1].upper() + s[1:]


def themes():
    out, seen = [], set()
    for src in json.loads((ROOT / "themes/sources.json").read_text()):
        owner, repo = src["repo"].split("/")
        schemes = from_spicetify_ini(src["name"], (ROOT / src["file"]).read_text(encoding="utf-8", errors="replace"))
        for scheme, spec in schemes:
            key = tuple(spec[k] for k in ("base", "panel", "card", "text", "accent"))
            if key in seen:
                continue  # Same palette as one already listed.
            seen.add(key)
            single = len(schemes) == 1 or slug(scheme) == slug(src["name"])
            out.append(
                {
                    "id": f"sp-{slug(src['name'])}-{slug(scheme)}",
                    "name": src["name"] if single else f"{src['name']} {pretty(scheme)}",
                    "author": f"{owner} · {repo} ({src['license']})",
                    "version": src["commit"][:7],
                    "kind": "theme",
                    "description": (
                        f"Colours from the Spicetify theme {src['name']}"
                        + ("" if single else f", {pretty(scheme)} scheme")
                        + f". github.com/{src['repo']}"
                    ),
                    "theme": spec,
                }
            )
    return out


def plugins(write: bool):
    out = []
    for p in json.loads((ROOT / "plugins/catalog.json").read_text()):
        dest = ROOT / "wasm" / f"{p['id']}.wasm"
        built = BUILT / f"{p['crate']}.wasm"
        if write and built.is_file():
            dest.parent.mkdir(exist_ok=True)
            shutil.copyfile(built, dest)
        if not dest.is_file():
            sys.exit(f"missing {dest.relative_to(ROOT)}: build the plugins first")
        out.append(
            {
                "id": p["id"],
                "name": p["name"],
                "author": "Rustify Marketplace",
                "version": p["version"],
                "kind": "plugin",
                "description": p["description"],
                "wasm_url": f"{RAW}/wasm/{p['id']}.wasm",
                "sha256": hashlib.sha256(dest.read_bytes()).hexdigest(),
            }
        )
    return out


def main():
    check = "--check" in sys.argv
    index = plugins(write=not check) + json.loads((ROOT / "lyrics/styles.json").read_text()) + themes()
    ids = [m["id"] for m in index]
    dupes = {i for i in ids if ids.count(i) > 1}
    if dupes:
        sys.exit(f"duplicate ids: {sorted(dupes)}")
    text = json.dumps(index, indent=1, ensure_ascii=False) + "\n"
    path = ROOT / "index.json"
    if check:
        if not path.is_file() or path.read_text(encoding="utf-8") != text:
            sys.exit("index.json is out of date: run python3 tools/build_index.py and commit the result")
        print(f"index.json is up to date ({len(index)} add-ons)")
        return
    path.write_text(text, encoding="utf-8")
    kinds = {k: sum(m["kind"] == k for m in index) for k in ("plugin", "lyrics", "theme")}
    print(f"wrote index.json: {kinds['plugin']} plugins, {kinds['lyrics']} lyrics styles, {kinds['theme']} themes")


if __name__ == "__main__":
    main()

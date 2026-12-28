"""Rebuild wappalyzer.json from a checkout of the fingerprint list.

    git clone https://github.com/enthec/webappanalyzer /tmp/webappanalyzer
    python3 gadgets-general/data/update.py /tmp/webappanalyzer COMMIT

Keeps what can be checked without running the page in a browser, one
technology per line so that updates give a readable diff.
"""
import json
import sys
from pathlib import Path

source, commit = Path(sys.argv[1]) / "src", sys.argv[2]
MAPS = ("cookies", "dns", "headers", "meta")
LISTS = ("css", "html", "scriptSrc", "scripts", "text", "url")
RELATIONS = ("implies", "excludes", "requires", "requiresCategory")

everything = {}
for file in sorted((source / "technologies").glob("*.json")):
    everything.update(json.loads(file.read_text()))


def dom(value):
    """`dom` as {selector: {"exists" | "text": pattern, "attributes": {…}}}."""
    if isinstance(value, list):
        return {selector: {"exists": ""} for selector in value}
    checks = {}
    for selector, wanted in value.items():
        kept = {k: v for k, v in wanted.items() if k in ("exists", "text", "attributes")}
        if kept or not wanted:
            checks[selector] = kept or {"exists": ""}
    return checks


def patterns(entry):
    out = {k: entry[k] for k in MAPS + LISTS + ("certIssuer",) if entry.get(k)}
    if checks := dom(entry.get("dom", {})):
        out["dom"] = checks
    return out


implied = {name.split("\\;")[0] for entry in everything.values() for name in entry.get("implies", [])}
lines = []
for name, entry in sorted(everything.items()):
    found_by = patterns(entry)
    if not found_by and name not in implied:
        continue
    kept = {"cats": entry["cats"], "website": entry["website"], "description": entry.get("description", "")}
    kept |= {k: entry[k] for k in RELATIONS if entry.get(k)} | found_by
    lines.append(f"{json.dumps(name, ensure_ascii=False)}:{json.dumps(kept, ensure_ascii=False, separators=(',', ':'))}")

categories = {k: v["name"] for k, v in json.loads((source / "categories.json").read_text()).items()}
target = Path(__file__).with_name("wappalyzer.json")
target.write_text(
    f'{{"commit":{json.dumps(commit)},\n"categories":{json.dumps(categories)},\n"technologies":{{\n'
    + ",\n".join(lines)
    + "\n}}\n"
)
print(f"{len(lines)} technologies, {target.stat().st_size // 1024} KB")

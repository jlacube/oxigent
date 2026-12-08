#!/usr/bin/env python3
"""The link check of C001-DOD-034 over the HTML that `cargo doc` writes (C001-T-098; SW-C-18).

Usage: doc_links.py <target/doc>

Looks in the built crate documentation for a link to each of the five targets of C001-DOD-034
and checks it:
- a target inside the built HTML counts when the linked page (and anchor, if any) exists there;
- a target under docs/ or schemas/ counts when the linked file exists in the repository at the
  linked path (the part of the URL from `docs/` or `schemas/` on).
Prints the link found for each target. Fails when a target has no link, or a found link is broken.
"""
import html.parser
import pathlib
import re
import sys
import urllib.parse

ROOT = pathlib.Path(__file__).resolve().parents[2]

# Each target: its name, the pages searched (relative to target/doc) and a test on the href.
TARGETS = [
    ("diagnostics mechanism", r"trait\.DiagnosticSink\.html"),
    ("transcript record format", r"docs/transcript-format\.md|schemas/v1/transcript-record\.schema\.json"),
    ("json output schema", r"schemas/v1/cli-json-result\.schema\.json"),
    ("JSON-lines output schema", r"schemas/v1/cli-jsonl-record\.schema\.json"),
    ("Read tool binary-extension list", r"docs/read-binary-extensions\.md"),
    ("permission engine safe-variable list", r"docs/safe-variables\.md"),
]
PAGES = ["oxigent/index.html"]


class Links(html.parser.HTMLParser):
    def __init__(self):
        super().__init__()
        self.hrefs = []
        self.ids = set()

    def handle_starttag(self, tag, attrs):
        a = dict(attrs)
        if tag == "a" and a.get("href"):
            self.hrefs.append(a["href"])
        if a.get("id"):
            self.ids.add(a["id"])


def parse(path: pathlib.Path) -> Links:
    p = Links()
    p.feed(path.read_text(encoding="utf-8"))
    return p


def check(doc: pathlib.Path, page: pathlib.Path, href: str) -> str | None:
    """None when the link resolves; otherwise why not."""
    m = re.search(r"((?:docs|schemas)/[^#?]+)", href)
    if m and (href.startswith("http") or not (page.parent / href).resolve().is_relative_to(doc.resolve())):
        repo_path = urllib.parse.unquote(m.group(1))
        return None if (ROOT / repo_path).is_file() else f"no file {repo_path} in the repository"
    url = urllib.parse.urlparse(href)
    if url.scheme:
        return f"external link {href} outside docs/ and schemas/"
    target = (page.parent / urllib.parse.unquote(url.path)).resolve()
    if not target.is_file():
        return f"no page {target}"
    if url.fragment and url.fragment not in parse(target).ids:
        return f"no anchor #{url.fragment} in {target.name}"
    return None


def main() -> int:
    if len(sys.argv) != 2:
        print(__doc__, file=sys.stderr)
        return 2
    doc = pathlib.Path(sys.argv[1])
    hrefs = []
    for rel in PAGES:
        page = doc / rel
        if not page.is_file():
            print(f"error: {page} not found; run cargo doc first", file=sys.stderr)
            return 1
        hrefs += [(page, h) for h in parse(page).hrefs]
    failed = []
    for name, pattern in TARGETS:
        found = [(p, h) for p, h in hrefs if re.search(pattern, h)]
        if not found:
            print(f"MISSING  {name}: no link in {', '.join(PAGES)}")
            failed.append(name)
            continue
        page, href = found[0]
        why = check(doc, page, href)
        if why:
            print(f"BROKEN   {name}: {href} ({why})")
            failed.append(name)
        else:
            print(f"ok       {name}: {href}")
    if failed:
        print(f"error: {len(failed)} target(s) of C001-DOD-034 without a working link", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())

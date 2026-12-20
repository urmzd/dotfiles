#!/usr/bin/env python3
"""changelogs: new release notes from the products we use, read from public pages.

Reads the sources in the skill's sources.toml (and $TRACK_CHANGELOGS_DIR/sources.toml),
fetches each one, and prints the entries the ledger has not seen. No account and no
cookies; GitHub releases go through `gh` when it is signed in, else the public API.
Standard library only. Needs Python 3.11 or later (tomllib).
"""

from __future__ import annotations

import argparse
import concurrent.futures
import datetime as dt
import email.utils
import hashlib
import html
import json
import os
import re
import shutil
import subprocess
import sys
import urllib.parse
import urllib.request
import xml.etree.ElementTree as ET
from pathlib import Path

if sys.version_info < (3, 11):
    sys.exit("changelogs.py: needs Python 3.11 or later (tomllib); found " + sys.version.split()[0])

import tomllib  # noqa: E402

PROG = "changelogs.py"
USER_AGENT = "Mozilla/5.0 (compatible; track-changelogs/1.0)"
SKILL_DIR = Path(__file__).resolve().parent.parent
DATA_DIR = Path(os.environ.get("TRACK_CHANGELOGS_DIR", "~/Documents/Library/Changelogs")).expanduser()
LEDGER = DATA_DIR / "entries.jsonl"
ATOM = "{http://www.w3.org/2005/Atom}"
CONTENT = "{http://purl.org/rss/1.0/modules/content/}encoded"
MONTHS = {m: i for i, m in enumerate("jan feb mar apr may jun jul aug sep oct nov dec".split(), 1)}

USAGE_EPILOG = """\
Output (stdout):
  tsv   source  date  title  link            (default, with a header row)
  md    one section per source, each entry with its summary
  json  one JSON object per line: source, id, date, title, link, summary

The ledger ($TRACK_CHANGELOGS_DIR/entries.jsonl, default
~/Documents/Library/Changelogs) holds every entry recorded so far. Without
--all, entries already in it are left out. --record adds every entry in the
window, including those --limit did not print.

A source that fails prints "unavailable" on stderr; the rest still print.
Exit 0 when at least one source answered, 1 when none did (or, with
--check, when any source failed or parsed nothing), 2 on a usage error.

Examples:
  changelogs.py                          # unseen entries from the last 30 days
  changelogs.py --format md --record     # read them in full, then mark them seen
  changelogs.py --only slack-platform,claude-platform --days 7 --all
  changelogs.py --list
  changelogs.py --check
"""


# ---------------------------------------------------------------- sources


def load_sources() -> list[dict]:
    """The skill's sources, then the local file's: a local id replaces a shared one."""
    by_id: dict[str, dict] = {}
    for path in (SKILL_DIR / "sources.toml", DATA_DIR / "sources.toml"):
        if not path.is_file():
            continue
        with path.open("rb") as fh:
            for src in tomllib.load(fh).get("source", []):
                missing = [k for k in ("id", "kind", "url") if not src.get(k)]
                if missing:
                    sys.exit(f"{PROG}: {path}: a source lacks {', '.join(missing)}")
                if src["kind"] not in FETCHERS:
                    sys.exit(f"{PROG}: {path}: {src['id']}: unknown kind {src['kind']!r}")
                by_id[src["id"]] = src
    return list(by_id.values())


# ---------------------------------------------------------------- helpers


def get(url: str, timeout: int = 30) -> tuple[bytes, str]:
    req = urllib.request.Request(url, headers={"User-Agent": USER_AGENT, "Accept": "*/*"})
    with urllib.request.urlopen(req, timeout=timeout) as resp:
        return resp.read(), resp.headers.get("Content-Type", "")


def text_of(fragment: str) -> str:
    """Plain text from an HTML or Markdown fragment, whitespace collapsed."""
    fragment = re.sub(r"(?is)<(script|style|svg)[^>]*>.*?</\1>", " ", fragment or "")
    fragment = re.sub(r"(?s)<[^>]+>", " ", fragment)
    fragment = html.unescape(fragment)
    fragment = re.sub(r"!\[[^\]]*\]\([^)]*\)", " ", fragment)  # images
    fragment = re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", fragment)  # links keep their text
    fragment = re.sub(r"\{%.*?%\}", " ", fragment)
    fragment = re.sub(r"(?m)(^|\s)#{1,6}\s", " ", fragment)  # Markdown headings
    fragment = fragment.replace("**", "").replace("__", "")
    return re.sub(r"\s+", " ", fragment).strip()


def headline(text: str, limit: int = 120) -> str:
    """The first sentence of a text, cut on a word boundary."""
    text = text_of(text)
    first = re.split(r"(?<=[.!?])\s", text, maxsplit=1)[0]
    if len(first) <= limit:
        return first
    return first[:limit].rsplit(" ", 1)[0].rstrip(",;:") + "…"


def parse_date(raw: str) -> dt.date | None:
    raw = (raw or "").strip()
    if not raw:
        return None
    try:
        return email.utils.parsedate_to_datetime(raw).date()
    except (TypeError, ValueError, IndexError):
        pass
    try:
        return dt.datetime.fromisoformat(raw.replace("Z", "+00:00")).date()
    except ValueError:
        return None


def month(name: str) -> int | None:
    return MONTHS.get(name.lower()[:3])


def ymd(year: str | int, mon: int | None, day: str | int) -> dt.date | None:
    try:
        return dt.date(int(year), mon, int(day)) if mon else None
    except ValueError:
        return None


def make_id(*parts: str) -> str:
    return hashlib.sha1("\x1f".join(parts).encode()).hexdigest()[:12]


def entry(src: dict, eid: str, date: dt.date | None, title: str, link: str, summary: str) -> dict:
    return {
        "source": src["id"],
        "id": eid,
        "date": date.isoformat() if date else "",
        "title": text_of(title)[:200] or "(untitled)",
        "link": link or src.get("home", src["url"]),
        "summary": text_of(summary),
    }


# ---------------------------------------------------------------- fetchers


def fetch_feed(src: dict) -> list[dict]:
    body, _ = get(src["url"])
    root = ET.fromstring(body)
    out = []
    for it in root.iter("item"):  # RSS
        title = it.findtext("title", "")
        link = it.findtext("link", "").strip()
        guid = it.findtext("guid", "") or link or title
        date = parse_date(it.findtext("pubDate", "") or it.findtext("{http://purl.org/dc/elements/1.1/}date", ""))
        summary = it.findtext(CONTENT, "") or it.findtext("description", "")
        out.append(entry(src, guid.strip(), date, title, link, summary))
    for it in root.iter(ATOM + "entry"):  # Atom
        title = it.findtext(ATOM + "title", "")
        link_el = it.find(ATOM + "link[@rel='alternate']")
        if link_el is None:
            link_el = it.find(ATOM + "link")
        link = link_el.get("href", "") if link_el is not None else ""
        date = parse_date(it.findtext(ATOM + "published", "") or it.findtext(ATOM + "updated", ""))
        summary = it.findtext(ATOM + "content", "") or it.findtext(ATOM + "summary", "")
        out.append(entry(src, (it.findtext(ATOM + "id", "") or link or title).strip(), date, title, link, summary))
    return out


def fetch_github(src: dict) -> list[dict]:
    repo = src.get("repo") or ""
    if not re.fullmatch(r"[\w.-]+/[\w.-]+", repo):
        raise ValueError(f"kind github needs repo = owner/name, got {repo!r}")
    path = f"repos/{repo}/releases?per_page=30"
    releases = None
    if shutil.which("gh"):
        run = subprocess.run(["gh", "api", path], capture_output=True, text=True, timeout=60)
        if run.returncode == 0:
            releases = json.loads(run.stdout)
    if releases is None:  # gh missing or signed out: the public API, 60 calls an hour
        releases = json.loads(get("https://api.github.com/" + path)[0])
    out = []
    for rel in releases:
        if rel.get("draft") or (rel.get("prerelease") and not src.get("include_prereleases")):
            continue
        title = rel.get("name") or rel.get("tag_name", "")
        date = parse_date(rel.get("published_at") or rel.get("created_at") or "")
        out.append(entry(src, rel.get("tag_name", title), date, title, rel.get("html_url", ""), rel.get("body", "")))
    return out


DATE_LINE = [
    re.compile(r"^(?P<mon>[A-Za-z]{3,9})\.? (?P<day>\d{1,2}),? (?P<year>\d{4})$"),  # December 11, 2026
    re.compile(r"^(?P<day>\d{1,2}) (?P<mon>[A-Za-z]{3,9})\.?,? (?P<year>\d{4})$"),  # 11 Dec 2026
    re.compile(r"^(?P<year>\d{4})-(?P<m>\d{2})-(?P<day>\d{2})$"),  # 2026-12-11
]
DAY_ONLY = re.compile(r"^(?P<mon>[A-Za-z]{3,9})\.? (?P<day>\d{1,2})$")  # Dec 11, under "December, 2026"
MONTH_YEAR = re.compile(r"^(?P<mon>[A-Za-z]{3,9}),? (?P<year>\d{4})$")  # December, 2026
BULLET = re.compile(r"^[*-]\s+")


def line_date(line: str, ctx_year: int | None) -> tuple[dt.date | None, int | None]:
    """The date a line stands for, if the whole line is a date, and the year in force."""
    clean = re.sub(r"\{%.*?%\}|\{#[^}]*\}", "", line)
    clean = clean.strip().lstrip("#>").strip().strip("*_").strip().rstrip(":").strip()
    if len(clean) > 24:
        return None, ctx_year
    for pat in DATE_LINE:
        m = pat.match(clean)
        if m:
            mon = int(m.group("m")) if "m" in pat.groupindex else month(m.group("mon"))
            return ymd(m.group("year"), mon, m.group("day")), int(m.group("year"))
    m = MONTH_YEAR.match(clean)
    if m and month(m.group("mon")):
        return None, int(m.group("year"))
    m = DAY_ONLY.match(clean)
    if m and ctx_year and month(m.group("mon")):
        return ymd(ctx_year, month(m.group("mon")), m.group("day")), ctx_year
    return None, ctx_year


def fetch_markdown(src: dict) -> list[dict]:
    body, _ = get(src["url"])
    lines = body.decode("utf-8", "replace").splitlines()
    sections: list[tuple[dt.date, list[str]]] = []
    ctx_year = None
    for line in lines:
        date, ctx_year = line_date(line, ctx_year)
        if date:
            sections.append((date, []))
        elif sections and not MONTH_YEAR.match(line.strip().lstrip("#").strip()):
            sections[-1][1].append(line)
    out = []
    for date, body_lines in sections:
        # One entry per top-level bullet when the section has them, else one for the section.
        items: list[list[str]] = []
        if any(BULLET.match(ln) for ln in body_lines):
            for ln in body_lines:
                if BULLET.match(ln):
                    items.append([BULLET.sub("", ln)])
                elif items:
                    items[-1].append(ln)
        else:
            items = [body_lines]
        for item in items:
            text = "\n".join(item).strip()
            if not text:
                continue
            bold = re.match(r"\s*\*\*(.+?)\*\*", text, re.S)
            if bold:
                title = text_of(bold.group(1))
            else:
                lines_ = [ln for ln in item if ln.strip()]
                # Skip a tag line such as "Update" or "Feature · Model: x" when text follows it.
                if len(lines_) > 1 and (" · " in lines_[0] or len(text_of(lines_[0]).split()) <= 2):
                    lines_ = lines_[1:]
                title = headline(lines_[0] if lines_ else text)
            out.append(entry(src, make_id(date.isoformat(), text_of(text)[:300]), date, title, src.get("home", ""), text))
    return out


def fetch_cards(src: dict) -> list[dict]:
    body, _ = get(src["url"])
    page = body.decode("utf-8", "replace")
    out, seen = [], set()
    for m in re.finditer(r'(?is)<a\b[^>]*\bhref="([^"]+)"[^>]*>(.*?)</a>', page):
        href, inner = m.group(1), m.group(2)
        parts = [text_of(p) for p in re.split(r"(?s)<[^>]+>", inner)]
        parts = [p for p in parts if p]
        date = None
        for p in parts:
            date, _ = line_date(p, None)
            if date:
                break
        if not date or len(parts) < 2:
            continue
        link = urllib.parse.urljoin(src["url"], html.unescape(href))
        if link in seen:
            continue
        seen.add(link)
        title, summary = parts[0], " ".join(p for p in parts[1:] if not line_date(p, None)[0])
        out.append(entry(src, link, date, title, link, summary))
    return out


FETCHERS = {"feed": fetch_feed, "github": fetch_github, "markdown": fetch_markdown, "cards": fetch_cards}


# ---------------------------------------------------------------- ledger


def ledger_keys() -> set[tuple[str, str]]:
    keys = set()
    if LEDGER.is_file():
        for line in LEDGER.read_text(encoding="utf-8", errors="replace").splitlines():
            try:
                row = json.loads(line)
                keys.add((row["source"], row["id"]))
            except (ValueError, KeyError, TypeError):
                continue
    return keys


def record(entries: list[dict]) -> None:
    DATA_DIR.mkdir(parents=True, exist_ok=True)
    stamp = dt.datetime.now(dt.timezone.utc).isoformat(timespec="seconds")
    with LEDGER.open("a+b") as fh:
        if fh.tell():
            fh.seek(-1, os.SEEK_END)
            if fh.read(1) != b"\n":
                fh.write(b"\n")
        for e in entries:
            fh.write((json.dumps({**e, "recorded": stamp}, ensure_ascii=False) + "\n").encode())


# ---------------------------------------------------------------- output


def clip(s: str, n: int) -> str:
    return s if n <= 0 or len(s) <= n else s[: n - 1].rstrip() + "…"


def print_entries(entries: list[dict], sources: list[dict], fmt: str, chars: int) -> None:
    if fmt == "json":
        for e in entries:
            print(json.dumps({**e, "summary": clip(e["summary"], chars)}, ensure_ascii=False))
        return
    if fmt == "tsv":
        print("source\tdate\ttitle\tlink")
        for e in entries:
            print("\t".join([e["source"], e["date"], e["title"].replace("\t", " "), e["link"]]))
        return
    names = {s["id"]: s for s in sources}
    for sid in dict.fromkeys(e["source"] for e in entries):
        src = names.get(sid, {})
        print(f"## {src.get('name', sid)} ({sid})\n")
        print(f"Used for: {src.get('used_for', '')}")
        print(f"Watch: {', '.join(src.get('watch', []))}\n")
        for e in (x for x in entries if x["source"] == sid):
            print(f"- {e['date']} **{e['title']}** <{e['link']}>")
            if chars and e["summary"] and e["summary"] != e["title"]:
                print(f"  {clip(e['summary'], chars)}")
        print()


# ---------------------------------------------------------------- main


def main() -> int:
    ap = argparse.ArgumentParser(
        prog=PROG,
        description="Print new release notes from the products in sources.toml.",
        epilog=USAGE_EPILOG,
        formatter_class=argparse.RawDescriptionHelpFormatter,
    )
    ap.add_argument("--only", metavar="IDS", help="comma-separated source ids (default: all)")
    window = ap.add_mutually_exclusive_group()
    window.add_argument("--days", type=int, default=30, help="look back this many days (default 30)")
    window.add_argument("--since", metavar="YYYY-MM-DD", help="look back to this date")
    ap.add_argument("--all", action="store_true", help="include entries the ledger has seen")
    ap.add_argument("--record", action="store_true", help="add the window's entries to the ledger")
    ap.add_argument("--limit", type=int, default=25, help="entries per source, newest first (default 25)")
    ap.add_argument("--format", choices=["tsv", "md", "json"], default="tsv")
    ap.add_argument("--chars", type=int, default=700, help="summary length for md and json; 0 for all")
    ap.add_argument("--list", action="store_true", help="list the sources and exit")
    ap.add_argument("--check", action="store_true", help="fetch every source and report health")
    args = ap.parse_args()

    sources = load_sources()
    if args.only:
        wanted = [s.strip() for s in args.only.split(",") if s.strip()]
        unknown = sorted(set(wanted) - {s["id"] for s in sources})
        if unknown:
            print(f"{PROG}: unknown source id: {', '.join(unknown)} (try --list)", file=sys.stderr)
            return 2
        sources = [s for s in sources if s["id"] in wanted]

    if args.list:
        print("id\tkind\tname\thome")
        for s in sources:
            print(f"{s['id']}\t{s['kind']}\t{s.get('name', '')}\t{s.get('home', s['url'])}")
        return 0

    if args.since:
        try:
            cutoff = dt.date.fromisoformat(args.since)
        except ValueError:
            print(f"{PROG}: --since needs YYYY-MM-DD, got {args.since!r}", file=sys.stderr)
            return 2
    else:
        cutoff = dt.date.today() - dt.timedelta(days=max(args.days, 0))

    results: dict[str, list[dict] | Exception] = {}
    with concurrent.futures.ThreadPoolExecutor(max_workers=8) as pool:
        futures = {pool.submit(FETCHERS[s["kind"]], s): s for s in sources}
        for fut in concurrent.futures.as_completed(futures):
            sid = futures[fut]["id"]
            try:
                results[sid] = fut.result()
            except Exception as exc:  # report and carry on with the other sources
                results[sid] = exc

    if args.check:
        bad = 0
        print("id\tstatus\tentries\tnewest")
        for s in sources:
            res = results[s["id"]]
            if isinstance(res, Exception):
                bad += 1
                print(f"{s['id']}\tfailed: {clip(str(res), 80)}\t0\t")
                continue
            dated = [e["date"] for e in res if e["date"]]
            status = "ok" if res and dated else "parsed nothing"
            bad += status != "ok"
            print(f"{s['id']}\t{status}\t{len(res)}\t{max(dated) if dated else ''}")
        return 1 if bad else 0

    seen = set() if args.all else ledger_keys()
    shown, fresh_all, answered = [], [], 0
    for s in sources:
        res = results[s["id"]]
        if isinstance(res, Exception):
            print(f"{PROG}: {s['id']}: unavailable: {res}", file=sys.stderr)
            continue
        dates = [e["date"] for e in res if e["date"]]
        if not dates:
            print(f"{PROG}: {s['id']}: unavailable: no dated entries", file=sys.stderr)
            continue
        if s["kind"] in {"feed", "github"} and min(dates) > cutoff.isoformat():
            print(f"{PROG}: {s['id']}: oldest entry is {min(dates)}. "
                  f"Coverage since {cutoff} may be incomplete.", file=sys.stderr)
        answered += 1
        fresh = [e for e in res if e["date"] and e["date"] >= cutoff.isoformat() and (e["source"], e["id"]) not in seen]
        fresh = list({e["id"]: e for e in fresh}.values())
        fresh.sort(key=lambda e: e["date"], reverse=True)
        fresh_all.extend(fresh)
        shown.extend(fresh[: args.limit] if args.limit > 0 else fresh)
        if 0 < args.limit < len(fresh):
            print(f"{PROG}: {s['id']}: {len(fresh) - args.limit} older entries not shown (--limit)", file=sys.stderr)

    print_entries(shown, sources, args.format, args.chars)
    if args.record and fresh_all:
        record(fresh_all)  # entries cut by --limit too, so they do not come back next run
        print(f"{PROG}: recorded {len(fresh_all)} entries in {LEDGER}", file=sys.stderr)
    return 0 if answered else 1


if __name__ == "__main__":
    sys.exit(main())

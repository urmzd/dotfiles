#!/usr/bin/env python3
"""pick.py: show clips one at a time and save a yes or no for each one.

  python3 pick.py clips.json            opens http://127.0.0.1:4796
  python3 pick.py clips.json --port 0   on any free port

clips.json is a list. Only "id" and "file" are required:
  [{"id": "k1", "file": "raw/fight.mp4", "start": 12.0, "end": 14.5,
    "title": "Sweeps him to the floor", "why": "Clean, both are in view", "group": "Fight 1"}]

Answers go to clips.picks.json beside it, as they are given. Standard library only.
The page is for this computer only: it serves the listed files and nothing else.
"""

from __future__ import annotations

import argparse
import datetime
import json
import mimetypes
import os
import re
import sys
import threading
import webbrowser
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

PAGE = """<!doctype html><html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1"><title>Pick clips</title>
<link rel="icon" href="data:,"><style>
:root { --ink: #101111; --up: #1a1b1b; --line: #2c2d2c; --paper: #f5f2eb; --soft: #a6a39b; --gold: #d4af37; color-scheme: dark }
* { box-sizing: border-box; margin: 0 }
html, body { height: 100% }
body { background: var(--ink); color: var(--paper); font: 16px/1.4 system-ui, sans-serif; display: grid;
  grid-template: minmax(0, 1fr) auto / minmax(0, 1fr) minmax(0, 1fr); column-gap: 40px }
#stage { display: flex; justify-content: flex-end; align-items: center; padding: 20px 0; min-height: 0 }
video { height: 100%; max-width: 100%; border-radius: 8px; background: #000; object-fit: contain }
#say { align-self: center; max-width: 380px; padding-right: 20px }
#count, #group, #save { color: var(--soft); font-variant-numeric: tabular-nums }
h1 { font-size: 28px; line-height: 1.2; margin: 8px 0; text-wrap: balance }
#why { margin-top: 12px }
button, input { font: inherit; color: inherit; border: 1px solid var(--line); border-radius: 6px; background: var(--up) }
button { cursor: pointer } button:hover { border-color: var(--soft) }
:focus-visible { outline: 2px solid var(--paper); outline-offset: 2px }
.ask { display: grid; grid-template-columns: 1fr 1fr; gap: 12px; margin: 28px 0 12px }
.ask button { height: 56px; font-size: 18px; font-weight: 600 }
.ask .set { color: var(--ink); background: var(--paper); border-color: var(--paper) }
#yes.set { background: var(--gold); border-color: var(--gold) }
input { width: 100%; height: 44px; padding: 0 12px }
.walk { display: flex; justify-content: space-between; align-items: center; margin-top: 12px }
.walk button { height: 44px; padding: 0 16px } .walk button:disabled { opacity: .35; cursor: default }
#save.bad { color: #ff8a75 }
#strip { grid-column: 1 / -1; display: flex; gap: 6px; padding: 14px 20px; margin: 0; overflow-x: auto; list-style: none; border-top: 1px solid var(--line) }
#strip button { flex: none; min-width: 44px; height: 44px; font-size: 14px; font-variant-numeric: tabular-nums; color: var(--soft) }
#strip .yes { color: var(--ink); background: var(--gold); border-color: var(--gold) } #strip .no { opacity: .45; text-decoration: line-through }
#strip .now { outline: 2px solid var(--paper); outline-offset: 1px }
@media (max-width: 800px) { body { grid-template: minmax(0, 1fr) auto auto / minmax(0, 1fr) } #stage { justify-content: center; padding: 12px 0 }
  #say { padding: 0 16px 8px; justify-self: center; width: 100% } h1 { font-size: 22px; margin: 2px 0 } #why { margin-top: 4px } .ask { margin: 12px 0 8px } }
</style></head><body>
<div id="stage"><video id="clip" muted loop playsinline autoplay></video></div>
<main id="say"><p id="count"></p><h1 id="title"></h1><p id="group"></p><p id="why"></p>
<div class="ask"><button id="no">No</button><button id="yes">Yes</button></div>
<input id="note" placeholder="What should change? (optional)" aria-label="What should change?">
<div class="walk"><button id="back">Back</button><span id="save" role="status"></span><button id="next">Skip</button></div></main>
<ol id="strip" aria-label="All clips"></ol>
<script>
const $ = id => document.getElementById(id), clip = $('clip')
let clips = [], answers = {}, at = 0, busy = false, again = false
async function save() {
  again = true; if (busy) return; busy = true
  while (again) {
    again = false
    try { const r = await fetch('/answers', { method: 'PUT', body: JSON.stringify(answers) }); if (!r.ok) throw 0; $('save').className = ''; $('save').textContent = 'Saved' }
    catch { $('save').className = 'bad'; $('save').textContent = 'Not saved, trying again'; setTimeout(save, 3000); break }
  }
  busy = false
}
function show() {
  const c = clips[at], a = answers[c.id] ?? {}, left = clips.filter(c => !answers[c.id]?.answer).length
  $('count').textContent = `${at + 1} of ${clips.length}, ${left ? left + ' left' : 'all answered'}`
  $('title').textContent = c.title ?? c.id; $('group').textContent = c.group ?? ''; $('why').textContent = c.why ?? ''; $('note').value = a.note ?? ''
  if (clip.dataset.id !== c.id) { clip.dataset.id = c.id; clip.src = '/clip/' + encodeURIComponent(c.id); clip.onloadedmetadata = () => { clip.currentTime = c.start ?? 0; clip.play().catch(() => {}) } }
  $('yes').classList.toggle('set', a.answer === 'yes'); $('no').classList.toggle('set', a.answer === 'no')
  $('back').disabled = !at; $('next').disabled = at === clips.length - 1; $('next').textContent = a.answer ? 'Next' : 'Skip'
  $('strip').replaceChildren(...clips.map((c, i) => { const li = document.createElement('li'), b = document.createElement('button'), v = answers[c.id]?.answer; b.textContent = i + 1; b.className = `${v ?? ''}${i === at ? ' now' : ''}`; b.setAttribute('aria-label', `${c.title ?? c.id}${v ? ', ' + v : ''}`); b.onclick = () => { at = i; show() }; li.append(b); return li }))
  $('strip').children[at].scrollIntoView({ inline: 'center', block: 'nearest' })
}
function answer(v) { const c = clips[at]; answers[c.id] = { ...answers[c.id], answer: v }; save(); show(); setTimeout(() => { if (at < clips.length - 1 && clips[at] === c) { at++; show() } }, 260) }
function walk(d) { at = Math.max(0, Math.min(clips.length - 1, at + d)); show() }
clip.ontimeupdate = () => { const c = clips[at]; if (c?.end && clip.currentTime >= c.end) clip.currentTime = c.start ?? 0 }
$('yes').onclick = () => answer('yes'); $('no').onclick = () => answer('no'); $('back').onclick = () => walk(-1); $('next').onclick = () => walk(1)
$('note').oninput = e => { const id = clips[at].id; answers[id] = { ...answers[id], note: e.target.value }; save() }
addEventListener('keydown', e => {
  if (e.target.matches('input')) { if (e.key === 'Enter') e.target.blur(); return }
  if (e.metaKey || e.ctrlKey || e.altKey) return
  if (e.key === 'y') answer('yes'); else if (e.key === 'n') answer('no'); else if (e.key === 'ArrowLeft') walk(-1); else if (e.key === 'ArrowRight') walk(1)
  else if (e.key === ' ' && !e.target.matches('button')) { e.preventDefault(); clip.paused ? clip.play() : clip.pause() }
})
const start = await (await fetch('/clips')).json(); clips = start.clips; answers = start.answers; at = Math.max(0, clips.findIndex(c => !answers[c.id]?.answer)); show()
</script></body></html>""".replace("<script>", '<script type="module">')


class Clips:
    """The list, and the answers so far. An old browser tab never removes a newer answer."""

    def __init__(self, path: Path):
        self.items = json.loads(path.read_text())
        self.files = {}
        for item in self.items:
            file = Path(item["file"]).expanduser()
            self.files[item["id"]] = file if file.is_absolute() else path.parent / file
        missing = [str(file) for file in self.files.values() if not file.is_file()]
        if missing:
            sys.exit("pick.py: these files are missing: " + ", ".join(missing[:5]))
        self.saved = path.with_suffix(".picks.json")
        self.lock = threading.Lock()

    def answers(self) -> dict:
        return json.loads(self.saved.read_text())["answers"] if self.saved.exists() else {}

    def keep(self, answers: dict) -> None:
        with self.lock:
            merged = {**self.answers(), **{key: value for key, value in answers.items() if key in self.files}}
            now = datetime.datetime.now().astimezone().isoformat(timespec="seconds")
            part = self.saved.with_suffix(".part")
            part.write_text(json.dumps({"saved": now, "answers": merged}, indent=1, ensure_ascii=False))
            os.replace(part, self.saved)


def handler(clips: Clips) -> type[BaseHTTPRequestHandler]:
    class Handler(BaseHTTPRequestHandler):
        protocol_version = "HTTP/1.1"

        def log_message(self, *_):
            pass

        def ours(self) -> bool:
            """Refuse requests that another website makes through this browser."""
            port = self.server.server_address[1]
            homes = {f"127.0.0.1:{port}", f"localhost:{port}"}
            origin = self.headers.get("Origin")
            return self.headers.get("Host") in homes and (not origin or origin.removeprefix("http://") in homes)

        def reply(self, code: int, body: bytes = b"", kind: str = "text/plain", more: dict | None = None):
            self.send_response(code)
            for name, value in {"Content-Type": kind, "Content-Length": len(body), **(more or {})}.items():
                self.send_header(name, str(value))
            self.end_headers()
            self.wfile.write(body)

        def do_GET(self):
            if not self.ours():
                return self.reply(403)
            if self.path == "/":
                return self.reply(200, PAGE.encode(), "text/html; charset=utf-8")
            if self.path == "/clips":
                body = json.dumps({"clips": clips.items, "answers": clips.answers()})
                return self.reply(200, body.encode(), "application/json", {"Cache-Control": "no-store"})
            from urllib.parse import unquote

            file = clips.files.get(unquote(self.path.removeprefix("/clip/"))) if self.path.startswith("/clip/") else None
            return self.stream(file) if file else self.reply(404)

        def do_PUT(self):
            if not self.ours() or self.path != "/answers":
                return self.reply(403)
            try:
                clips.keep(json.loads(self.rfile.read(int(self.headers["Content-Length"]))))
            except (ValueError, TypeError, AttributeError):
                return self.reply(400)
            return self.reply(204)

        def stream(self, file: Path):
            size = file.stat().st_size
            asked = re.fullmatch(r"bytes=(\d+)-(\d*)", self.headers.get("Range", ""))
            first = int(asked[1]) if asked else 0
            last = min(int(asked[2]) if asked and asked[2] else size - 1, size - 1)
            if first > last:
                return self.reply(416, more={"Content-Range": f"bytes */{size}"})
            self.send_response(206 if asked else 200)
            self.send_header("Content-Type", mimetypes.guess_type(file.name)[0] or "video/mp4")
            self.send_header("Content-Length", str(last - first + 1))
            self.send_header("Accept-Ranges", "bytes")
            if asked:
                self.send_header("Content-Range", f"bytes {first}-{last}/{size}")
            self.end_headers()
            left = last - first + 1
            with file.open("rb") as source:
                source.seek(first)
                try:
                    while left > 0 and (part := source.read(min(left, 1 << 18))):
                        self.wfile.write(part)
                        left -= len(part)
                except (BrokenPipeError, ConnectionResetError):  # the browser moved on
                    self.close_connection = True

    return Handler


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("clips", type=Path)
    parser.add_argument("--port", type=int, default=4796)
    parser.add_argument("--no-open", action="store_true", help="do not open the browser")
    args = parser.parse_args()
    clips = Clips(args.clips.resolve())
    server = ThreadingHTTPServer(("127.0.0.1", args.port), handler(clips))
    address = f"http://127.0.0.1:{server.server_address[1]}"
    print(f"{address}\nanswers: {clips.saved}", flush=True)
    if not args.no_open:
        webbrowser.open(address)
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        pass


if __name__ == "__main__":
    main()

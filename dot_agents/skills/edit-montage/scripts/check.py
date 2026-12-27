# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy"]
# ///
"""check.py: test an edit file, and the film made from it, before a person sees it.

  check.py edit.json                                      gaps, short clips, clips used twice
  check.py edit.json --hits hits.json                     how far each contact is from a drum
  check.py edit.json --film preview.mp4                   flashes in one second (limit 3)

The hits must be measured on the film's own sound, so that both use the same clock.
"""

from __future__ import annotations

import argparse
import json
import subprocess
import sys
from collections import Counter

import numpy as np
from montage import Edit, frames


def structure(edit: Edit) -> list[str]:
    problems = []
    for shot, after in zip(edit.shots, edit.shots[1:]):
        gap = after["at"] - shot["to"]
        if abs(gap) > 1e-3:
            problems.append(f"{'gap' if gap > 0 else 'overlap'} of {abs(gap):.3f} s after {shot['to']:.2f}")
    for shot in edit.shots:
        if shot["src"] == "black":
            continue
        have = len(frames(edit.sources[shot["src"]]))
        first = edit.source_frame(shot, edit.frame(shot["at"]))
        last = edit.source_frame(shot, edit.frame(shot["to"]) - 1)
        if first < 1 or last > have:
            problems.append(f"{shot['src']} at {shot['at']:.2f} needs frames {first} to {last}, but has 1 to {have}")
        for contact in edit.contacts(shot):
            if not shot["at"] - 1e-3 <= contact < shot["to"]:
                problems.append(f"{shot['src']} at {shot['at']:.2f}: the contact at {contact:.2f} is outside the shot")
    used = Counter(shot["src"] for shot in edit.shots if shot["src"] != "black" and not shot.get("again"))
    problems += [f"{name} is used {count} times" for name, count in used.items() if count > 1]
    for block in edit.words:
        for line in [block.get("small", [])] + block.get("big", []):
            for word, at in line:
                if at >= block["to"]:
                    problems.append(f"the word {word!r} starts after its block ends")
    return problems


def contacts(edit: Edit, file: str, least: float) -> list[str]:
    with open(file) as handle:
        hits = [hit for hit in json.load(handle) if hit["strength"] >= least]
    late, lines = 0, []
    for shot in edit.shots:
        for contact in edit.contacts(shot):
            shown = edit.frame(contact) / edit.fps
            near = min(hits, key=lambda hit: abs(hit["t"] - shown), default=None)
            if near is None:
                return ["no strong hits in the file"]
            away = shown - near["t"]
            late += abs(away) > 1 / edit.fps
            mark = "" if abs(away) <= 1 / edit.fps else "   <- more than one frame"
            lines.append(f"  {contact:7.2f} s  {shot['src'][:16]:16} {near['kind']:5} {away * 1000:+5.0f} ms{mark}")
    print("contacts against the drums:", *lines, sep="\n")
    return [f"{late} of {len(lines)} contacts are more than one frame from a drum"] if late else []


def flashes(edit: Edit, film: str) -> list[str]:
    """Count large swings in brightness, up and back, in any one second."""
    wide, high = 18, 32
    raw = subprocess.run(
        ["ffmpeg", "-nostdin", "-v", "error", "-i", film, "-an", "-vf", f"scale={wide}:{high}:flags=area",
         "-pix_fmt", "gray", "-f", "rawvideo", "-"],
        capture_output=True, check=True,
    ).stdout
    light = (np.frombuffer(raw, np.uint8).reshape(-1, high, wide) / 255.0) ** 2.2
    change = np.diff(light, axis=0)
    up, down = (change > 0.10).mean((1, 2)) > 0.25, (change < -0.10).mean((1, 2)) > 0.25
    swings, last = [], 0
    for i, way in enumerate(np.where(up, 1, np.where(down, -1, 0))):
        if way and way != last:
            swings.append(i)
            last = way
    swings = np.array(swings)
    rate = round(edit.fps)
    worst = max(((int(((swings >= i) & (swings < i + rate)).sum() // 2), i / rate) for i in swings), default=(0, 0))
    print(f"most flashes in one second: {worst[0]}, near {worst[1]:.1f} s")
    return [f"{worst[0]} flashes in one second near {worst[1]:.1f} s. The safe limit is 3"] if worst[0] > 3 else []


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("edit")
    parser.add_argument("--hits", help="hits.json from hear.py, measured on the film's sound")
    parser.add_argument("--least", type=float, default=0.5, help="weakest drum that counts (0 to 1)")
    parser.add_argument("--film", help="the rendered film")
    args = parser.parse_args()
    edit = Edit(args.edit)
    problems = structure(edit)
    if args.hits:
        problems += contacts(edit, args.hits, args.least)
    if args.film:
        problems += flashes(edit, args.film)
    print(f"{len(edit.shots)} shots, {len(edit.words)} blocks of words, {edit.end:.1f} s")
    for problem in problems:
        print("PROBLEM:", problem)
    if problems:
        sys.exit(1)
    print("no problems found")


if __name__ == "__main__":
    main()

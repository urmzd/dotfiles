# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy", "opencv-python-headless", "pillow"]
# ///
"""sheet.py: put video on one picture, so an agent can look at it.

  sheet.py clip.mp4 --every 1 -o all.jpg          the whole clip, one picture a second
  sheet.py a.mp4:12:14.5 b.mp4:3:5 -o rows.jpg    one row for each span, times in seconds
  sheet.py frames/kick:19:27 -o contact.jpg       frames 19 to 27 of a folder, one by one
  sheet.py film.mp4@32.5 film.mp4@61 -o cut.jpg   consecutive film frames from a time
  sheet.py --board edit.json --film film.mp4 -o board.png   the storyboard, in playing order

Use --zoom to look closer and --ticks to read positions for the camera.
"""

from __future__ import annotations

import argparse
import re
import subprocess
from pathlib import Path

import cv2
import numpy as np
from montage import Edit, fail, frames

YELLOW = (0, 220, 255)


def probe(video: str) -> tuple[int, int, float]:
    fields = "stream=width,height:stream_side_data=rotation:format=duration"
    out = subprocess.run(
        ["ffprobe", "-v", "error", "-select_streams", "v:0", "-show_entries", fields, "-of", "default=nw=1", video],
        capture_output=True, text=True,
    ).stdout
    found = dict(line.split("=", 1) for line in out.splitlines() if "=" in line)
    if "width" not in found:
        fail(f"cannot read {video}")
    wide, high = int(found["width"]), int(found["height"])
    if abs(int(float(found.get("rotation", 0)))) % 180 == 90:
        wide, high = high, wide
    return wide, high, float(found.get("duration", 0))


def grab(video: str, start: float, seconds: float, rate: float, wide: int) -> list[np.ndarray]:
    source_wide, source_high, _ = probe(video)
    wide = min(source_wide, wide) // 2 * 2
    high = round(wide * source_high / source_wide / 2) * 2
    raw = subprocess.run(
        ["ffmpeg", "-nostdin", "-v", "error", "-ss", f"{start:.4f}", "-t", f"{seconds:.4f}", "-i", video, "-an",
         "-vf", f"setpts=PTS-STARTPTS,fps={rate:.5f}:round=up,scale={wide}:{high}", "-f", "rawvideo", "-pix_fmt", "bgr24", "-"],
        capture_output=True,
    ).stdout
    return list(np.frombuffer(raw, np.uint8).reshape(-1, high, wide, 3))


def tile(picture: np.ndarray, label: str, wide: int, zoom, ticks: bool) -> np.ndarray:
    x0, y0, x1, y1 = zoom
    high, full = picture.shape[:2]
    picture = picture[int(y0 * high) : int(y1 * high), int(x0 * full) : int(x1 * full)]
    size = (wide, max(1, round(wide * picture.shape[0] / picture.shape[1])))
    picture = cv2.resize(picture, size, interpolation=cv2.INTER_AREA)
    if ticks:  # marks at every tenth of the full picture
        for i in range(1, 10):
            x, y = (i / 10 - x0) / (x1 - x0) * size[0], (i / 10 - y0) / (y1 - y0) * size[1]
            if 0 < x < size[0]:
                cv2.line(picture, (int(x), size[1] - 8), (int(x), size[1]), YELLOW, 1)
            if 0 < y < size[1]:
                cv2.line(picture, (0, int(y)), (8, int(y)), YELLOW, 1)
    cv2.putText(picture, label, (4, 15), 0, 0.45, (0, 0, 0), 3)
    cv2.putText(picture, label, (4, 15), 0, 0.45, YELLOW, 1)
    return picture


def row(spec: str, args) -> tuple[list[np.ndarray], list[str]]:
    """The pictures and labels of one row."""
    n, sharp = args.n, 1600
    if "@" in spec:
        video, start = spec.rsplit("@", 1)
        start = float(start)
        pictures = grab(video, start, (n * args.step + 2) / args.fps, args.fps, sharp)[:: args.step][:n]
        return pictures, [f"{start + i * args.step / args.fps:.2f}" for i in range(len(pictures))]
    match = re.fullmatch(r"(.+?):([\d.]+):([\d.]+)", spec)
    path, first, last = match.groups() if match else (spec, None, None)
    if Path(path).is_dir():
        files = frames(path)
        low, high = (int(first), int(last)) if match else (1, len(files))
        numbers = range(low, high + 1)
        if len(numbers) > n:
            numbers = [round(low + (high - low) * i / (n - 1)) for i in range(n)]
        numbers = [i for i in numbers if 1 <= i <= len(files)]
        name = Path(path).name
        return [cv2.imread(files[i - 1]) for i in numbers], [
            f"{name} {i}" if k == 0 else str(i) for k, i in enumerate(numbers)
        ]
    if not match:
        length = probe(path)[2]
        pictures = grab(path, 0, length, 1 / args.every, 480)
        return pictures, [f"{i * args.every:.1f}" for i in range(len(pictures))]
    low, high = float(first), float(last)
    pictures = grab(path, low, high - low, n / (high - low), sharp)[:n]
    return pictures, [f"{low + i * (high - low) / n:.2f}" for i in range(len(pictures))]


def sheet(args) -> np.ndarray:
    zoom = [float(part) for part in args.zoom.split(",")] if args.zoom else [0, 0, 1, 1]
    rows = []
    for spec in args.what:
        pictures, labels = row(spec, args)
        if not pictures:
            fail(f"nothing to show for {spec}")
        wide = args.width // args.n
        tiles = [tile(p, label, wide - 2, zoom, args.ticks) for p, label in zip(pictures, labels)]
        tiles = [cv2.copyMakeBorder(t, 0, 2, 0, 2, cv2.BORDER_CONSTANT) for t in tiles]
        tiles += [np.zeros_like(tiles[0])] * (-len(tiles) % args.n)
        rows += [np.hstack(tiles[i : i + args.n]) for i in range(0, len(tiles), args.n)]
    return np.vstack(rows)


def board(edit: Edit, film: str) -> np.ndarray:
    """One picture for each shot, on its contact, with its time and what it is for."""
    from letters import Letters
    from PIL import Image, ImageDraw

    letters = Letters(edit.width, edit.height, edit.font)
    title, small = letters.type(22, 500), letters.type(17, 400)
    shots = [shot for shot in edit.shots if shot["src"] != "black"]
    wide, columns, gap, foot = 170, min(12, len(shots)), 12, 78
    high = round(wide * edit.height / edit.width)
    rows = -(-len(shots) // columns)
    canvas = Image.new("RGB", (columns * (wide + gap) + gap, rows * (high + foot) + gap), "#101111")
    draw = ImageDraw.Draw(canvas)
    for i, shot in enumerate(shots):
        contact = edit.contacts(shot)
        inside = [t for t in contact if shot["at"] <= t < shot["to"]]
        moment = shot.get("show", inside[-1] if inside else shot["at"] * 0.45 + shot["to"] * 0.55)
        picture = grab(film, moment, 1.5 / edit.fps, edit.fps, wide)
        x, y = gap + i % columns * (wide + gap), gap + i // columns * (high + foot)
        if picture:
            canvas.paste(Image.fromarray(picture[0][..., ::-1]).resize((wide, high)), (x, y))
        if inside:
            draw.rectangle((x, y + high, x + wide - 1, y + high + 3), fill="#d4af37")
        minutes, seconds = divmod(shot["at"], 60)
        draw.text((x, y + high + 7), f"{int(minutes)}:{seconds:04.1f}", font=title, fill="#d4af37")
        line, lines = "", []
        for word in str(shot.get("what", "")).split():
            if draw.textlength(f"{line} {word}".strip(), font=small) > wide:
                lines.append(line)
                line = word
            else:
                line = f"{line} {word}".strip()
        for k, text in enumerate((lines + [line])[:2]):
            draw.text((x, y + high + 34 + 19 * k), text, font=small, fill="#f5f2eb")
    return np.asarray(canvas)[..., ::-1]


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("what", nargs="*", help="clips, spans, folders or film times, as above")
    parser.add_argument("-o", "--out", required=True)
    parser.add_argument("--n", type=int, default=14, help="pictures in a row (default 14)")
    parser.add_argument("--every", type=float, default=1.0, help="seconds between pictures of a whole clip")
    parser.add_argument("--step", type=int, default=1, help="film frames between pictures, with @")
    parser.add_argument("--fps", type=float, default=30, help="frame rate of the film, with @")
    parser.add_argument("--zoom", help="part of the picture as x0,y0,x1,y1 from 0 to 1")
    parser.add_argument("--ticks", action="store_true", help="mark every tenth of the picture")
    parser.add_argument("--width", type=int, default=2200, help="width of the sheet")
    parser.add_argument("--board", metavar="EDIT", help="make the storyboard of an edit file")
    parser.add_argument("--film", help="the rendered film, for --board")
    args = parser.parse_args()
    if args.board:
        if not args.film:
            fail("--board needs --film")
        picture = board(Edit(args.board), args.film)
    elif args.what:
        picture = sheet(args)
    else:
        fail("nothing to show. Try --help")
    quality = [cv2.IMWRITE_JPEG_QUALITY, 88] if args.out.lower().endswith((".jpg", ".jpeg")) else []
    cv2.imwrite(args.out, picture, quality)
    print(f"{args.out}: {picture.shape[1]} x {picture.shape[0]}")


if __name__ == "__main__":
    main()

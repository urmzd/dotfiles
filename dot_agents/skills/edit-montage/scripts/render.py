# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy", "opencv-python-headless", "pillow", "scipy"]
# ///
"""render.py: draw a montage from one edit file.

Every picture comes from a real source frame. Nothing is made up between frames.

  uv run render.py edit.json -o preview.mp4            the whole film, with its sound
  uv run render.py edit.json --at 3.2,4.5 -o test.jpg  a few moments on one sheet
"""

from __future__ import annotations

import argparse
import json
import multiprocessing
import os
import subprocess
import sys
import time
from functools import lru_cache
from pathlib import Path

import cv2
import numpy as np
from letters import Letters
from montage import Edit, fail, frames
from scipy.interpolate import PchipInterpolator

LUMA = np.array([0.299, 0.587, 0.114], np.float32)
FLASH = (1, 0.95, 0.80, 0.60, 0.41, 0.26, 0.15, 0.08, 0.03)  # full on the contact, gone in 0.3 s
HEAT = ["#0a0608", "#300a10", "#8a200e", "#e26812", "#fab030", "#ffe280", "#fff8de"]
HEAT_AT = [0, 0.16, 0.36, 0.56, 0.75, 0.90, 1]


def rgb(text: str) -> np.ndarray:
    return np.array([int(text.lstrip("#")[i : i + 2], 16) for i in (0, 2, 4)], np.float32)


def smooth(value, low: float, high: float):
    u = np.clip((value - low) / (high - low), 0, 1)
    return u * u * (3 - 2 * u)


def along(keys: list, at: float) -> list[float]:
    """Follow keyframes [at, value, ...] on a smooth line that never overshoots."""
    keys = sorted(keys)
    if len(keys) == 1:
        return list(map(float, keys[0][1:]))
    xs = [key[0] for key in keys]
    at = min(max(at, xs[0]), xs[-1])
    return [float(PchipInterpolator(xs, column)(at)) for column in list(zip(*keys))[1:]]


@lru_cache(maxsize=4)
def read(path: str) -> np.ndarray:
    image = cv2.imread(path)
    if image is None:
        fail(f"cannot read {path}")
    return cv2.cvtColor(image, cv2.COLOR_BGR2RGB)


class Look:
    """One look for every source: two inks, one heat, and full colour kept for the payoff."""

    def __init__(self, width: int, height: int, colours: dict):
        self.width, self.height = width, height
        self.ink = rgb(colours.get("ink", "#0f1011"))
        self.paper = rgb(colours.get("paper", "#f6f3ec"))
        self.accent = rgb(colours.get("accent", "#ffca54"))
        stops = np.stack([rgb(c) for c in colours.get("heat", HEAT)])
        at = np.linspace(0, 1, len(stops)) if "heat" in colours else HEAT_AT
        fine = np.linspace(0, 1, 1024)
        self.ramp = np.stack([np.interp(fine, at, stops[:, i]) for i in range(3)], 1).astype(np.float32)
        y, x = np.mgrid[0:height, 0:width].astype(np.float32)
        self.x, self.y = x, y
        far = ((x / width - 0.5) * 2) ** 2 * 0.55 + ((y / height - 0.5) * 2) ** 2 * 0.75
        self.edge = np.clip(far - 0.30, 0, 1)[..., None]
        noise = np.random.default_rng(8).normal(0, 1.5, (8, height * 2 // 3, width * 2 // 3))
        self.noise = [cv2.resize(n.astype(np.float32), (width, height)) for n in noise]

    def local(self, y: np.ndarray, sigma: float) -> np.ndarray:
        small = cv2.resize(y, (self.width // 4, self.height // 4), interpolation=cv2.INTER_AREA)
        return cv2.resize(cv2.GaussianBlur(small, (0, 0), sigma), (self.width, self.height))

    def tone(self, picture: np.ndarray, levels: tuple[float, float]) -> np.ndarray:
        """Brightness from 0 to 1, with the shot's own black and white and some local bite."""
        y = (picture @ LUMA) / 255
        y = y + 0.40 * (y - self.local(y, 7))
        y = np.clip((y - levels[0]) / (levels[1] - levels[0]), 1e-4, 1 - 1e-4)
        y = y**1.55 / (y**1.55 + (1 - y) ** 1.55)
        return np.clip(y + 0.30 * self.local(np.clip(y - 0.70, 0, 1), 9), 0, 1)

    def dress(self, picture: np.ndarray, look: str, levels, heat: float = 0) -> np.ndarray:
        if look == "raw":
            return picture
        if look == "colour":
            grey = (picture @ LUMA)[..., None]
            picture = picture + 0.28 * (grey - self.local(grey[..., 0], 7)[..., None])
            low = levels[0] * 0.9
            picture = np.clip((picture / 255 - low) / (levels[1] - low), 0, 1.15)
            grey = (picture @ LUMA)[..., None]
            picture = np.clip(grey + (picture - grey) * 1.10, 1e-4, 1 - 1e-4)
            return 255 * picture**1.28 / (picture**1.28 + (1 - picture) ** 1.28)
        y = self.tone(picture, levels)
        cold = self.ink + (self.paper - self.ink) * y[..., None]
        if look != "heat" and heat <= 0:
            return cold
        hot = self.ramp[(y * 1023).astype(np.int32)]
        return hot if look == "heat" else cold * (1 - heat) + hot * heat

    def grain(self, picture: np.ndarray, n: int, amount: float) -> np.ndarray:
        y = (picture @ LUMA) / 255
        weight = amount * (1 - 0.55 * np.abs(2 * y - 1))
        return picture + (self.noise[(n // 2) % 8] * weight)[..., None]


class Film:
    def __init__(self, edit: Edit):
        cv2.setNumThreads(1)
        self.edit = edit
        self.w, self.h = edit.width, edit.height
        self.look = Look(self.w, self.h, edit.colours)
        self.letters = Letters(self.w, self.h, edit.font) if edit.words else None
        self.first = [edit.frame(shot["at"]) for shot in edit.shots]
        self.blocks = [
            {**block, "laid": self.letters.lay(block)} for block in edit.words
        ]
        self.levels: dict[int, tuple[float, float]] = {}

    # ---- framing -----------------------------------------------------------------

    def camera(self, shot: dict, t: float) -> list[float]:
        """Centre x, centre y and zoom. Zoom 1 fills the frame."""
        if "body" in shot:  # keep a body at one place and one size over several cuts
            return self.locked(shot)
        cam = shot["cam"]
        if isinstance(cam[0], (list, tuple)):  # keyframes: [source frame, x, y, zoom]
            keys = [[self.edit.film_time(shot, key[0]), *key[1:]] for key in cam]
            x, y, zoom = along(keys, t)
        else:
            x, y, zoom = cam
        return [x, y, zoom * (1 + shot["push"] * max(0, t - shot["at"]))]

    def locked(self, shot: dict) -> list[float]:
        if not self.edit.lock:
            fail('a shot has "body" but the edit file has no "lock": [x, y, size]')
        high, wide = read(frames(self.edit.sources[shot["src"]])[0]).shape[:2]
        x, y, size = shot["body"]
        to_x, to_y, to_size = self.edit.lock
        scale = to_size / size
        fill = max(self.w / wide, self.h / high)
        centre_x = (x + (self.w / 2 - to_x) / scale) / wide
        centre_y = (y + (self.h / 2 - to_y) / scale) / high
        return [centre_x, centre_y, scale / fill]

    def plate(self, shot: dict, n: int, masks: str | None = None) -> np.ndarray:
        """One real source frame, reframed for the film. With masks: the mask of that frame."""
        files = frames(self.edit.sources[shot["src"]])
        number = self.edit.source_frame(shot, n)
        file = files[min(len(files), max(1, number)) - 1]
        picture = read(os.path.join(masks, Path(file).stem + ".png") if masks else file)
        if "band" in shot:
            return self.band(shot, picture, n)
        x, y, zoom = self.camera(shot, n / self.edit.fps)
        high, wide = picture.shape[:2]
        scale = max(self.w / wide, self.h / high) * zoom
        if scale < 0.67:  # shrink in two steps, or fine lines shimmer
            half = min(1, scale * 1.5)
            picture = cv2.resize(picture, None, fx=half, fy=half, interpolation=cv2.INTER_AREA)
            high, wide = picture.shape[:2]
            scale /= half
        left = min(max(0, wide * x - self.w / scale / 2), wide - self.w / scale)
        top = min(max(0, high * y - self.h / scale / 2), high - self.h / scale)
        return self.warp(picture, scale, -left * scale, -top * scale)

    def band(self, shot: dict, picture: np.ndarray, n: int) -> np.ndarray:
        """Two people who stand far apart: show both, and run out into the dark."""
        high, wide = picture.shape[:2]
        x0, x1, y0, y1, top = shot["band"]
        x0, x1, y0, y1, top = x0 * wide, x1 * wide, y0 * high, y1 * high, top * self.h
        scale = self.w / (x1 - x0)
        grow = 1 + shot["push"] * max(0, n / self.edit.fps - shot["at"])
        size = (y1 - y0) * scale
        middle = top + size / 2 - (y0 + y1) / 2 * scale * grow
        dx = self.w / 2 - (x0 + x1) / 2 * scale * grow
        out = self.warp(picture[: int(y1)], scale * grow, dx, middle)
        y = self.look.y
        soft = self.h * 0.07
        return out * (smooth(y, top - soft, top + soft) * (1 - smooth(y, top + size - 2 * soft, top + size)))[..., None]

    def warp(self, picture: np.ndarray, scale: float, dx: float, dy: float) -> np.ndarray:
        matrix = np.array([[scale, 0, dx], [0, scale, dy]], np.float32)
        how = cv2.INTER_CUBIC if scale > 1 else cv2.INTER_LINEAR
        return cv2.warpAffine(
            picture, matrix, (self.w, self.h), flags=how, borderMode=cv2.BORDER_REPLICATE
        ).astype(np.float32)

    def zoomed(self, picture: np.ndarray, zoom: float, x: float = 0.5, y: float = 0.42) -> np.ndarray:
        if zoom < 1.0005:
            return picture
        return self.warp(picture, zoom, self.w * x * (1 - zoom), self.h * y * (1 - zoom))

    def level(self, j: int) -> tuple[float, float]:
        """Black and white for one shot, measured over the whole shot so it never pumps."""
        if j not in self.levels:
            shot, start = self.edit.shots[j], self.first[j]
            last = self.edit.frame(shot["to"]) - 1
            seen = [self.plate(shot, round(start + (last - start) * u)) for u in (0.1, 0.35, 0.65, 0.9)]
            y = np.concatenate([(p[::6, ::6] @ LUMA).ravel() for p in seen]) / 255
            low, high = np.percentile(y, [1.5, 98.6])
            self.levels[j] = (float(min(low, 0.22)), float(max(high, 0.42)))
        return self.levels[j]

    # ---- one picture ---------------------------------------------------------------

    def picture(self, j: int, n: int) -> np.ndarray:
        shot, t = self.edit.shots[j], n / self.edit.fps
        if shot["src"] == "black":
            return np.zeros((self.h, self.w, 3), np.float32)
        heat = along(shot["warm"], t)[0] if "warm" in shot else 0.0  # light that grows inside a shot
        zoom = 1.0
        for contact in self.edit.contacts(shot):
            age = n - self.edit.frame(contact)
            step = round(age * 30 / self.edit.fps)
            if shot["flash"] and 0 <= step < len(FLASH):
                heat = max(heat, FLASH[step])
            if age == 0:
                zoom += shot["punch"]
            elif 0 < step < 6:
                zoom += shot["punch"] * (1 - step / 6) ** 2
        out = self.look.dress(self.plate(shot, n), shot["look"], self.level(j), heat)
        if "cut" in shot:
            out = self.in_front(shot, out, n)
        if "blur" in shot:
            out = self.rush(out, along(shot["blur"], t)[0])
        if "dim" in shot:
            out = out * along(shot["dim"], t)[0]
        out = self.zoomed(out, zoom)
        if "open" in shot:
            out = self.opened(j, n, out)
        return out

    def in_front(self, shot: dict, person: np.ndarray, n: int) -> np.ndarray:
        """The cut-out person stands before another picture, with the words in between."""
        cut = shot["cut"]
        back = {**shot, "cam": [0.5, 0.5, 1], "push": 0.0, "step": 1, **cut["back"]}
        for key in ("hit", "on", "body", "band"):
            if key not in cut["back"]:
                back.pop(key, None)
        back.setdefault("from", 1)
        behind = self.look.dress(self.plate(back, n), back["look"], (0.04, 0.92))
        light = self.look.local(behind @ LUMA, 12)[..., None] / 255
        behind = self.write(behind, n, "behind", glow=True)
        mask = self.plate(shot, n, self.edit.beside(cut["masks"]))[..., 0] / 255
        inner = cv2.GaussianBlur(cv2.erode(mask, np.ones((9, 9))), (0, 0), 9)
        rim = np.clip(mask - inner, 0, 1)[..., None] * 1.5  # light from behind wraps the edge
        person = 255 - (255 - person) * (1 - np.clip(rim * light, 0, 1))
        return behind * (1 - mask[..., None]) + person * mask[..., None]

    def rush(self, picture: np.ndarray, amount: float) -> np.ndarray:
        """Blur away from the middle, for a move that travels through the picture."""
        if amount < 0.004:
            return picture
        return sum(self.zoomed(picture, 1 + amount * i / 8, 0.5, 0.5) for i in range(9)) / 9

    # ---- the cut that follows drawn lines ----------------------------------------------

    def opened(self, j: int, n: int, reveal: np.ndarray) -> np.ndarray:
        """The last picture before this shot is cut along its lines and opens onto the shot."""
        cut = self.edit.shots[j]["open"]
        k = (n - self.first[j]) * 30 / self.edit.fps
        if k >= 24 or j == 0:
            return reveal
        lines = self.lines(cut)
        middle = cut.get("middle", len(lines) // 2)
        plate = self.compose(self.first[j] - 1, grain=False)
        plate, glow = self.lit(plate, lines, middle, k)
        if k < 4:
            return plate
        gap = along([[4, 6], [5, 30], [6, 52], [8, 66], [12, 84]], min(k, 12))[0] * self.h / 1280
        reveal = reveal * along([[4, 0.55], [12, 0.85], [20, 1]], min(k, 20))[0]
        warm = np.array([1, 0.56, 0.14], np.float32) * 0.5 * (1 - smooth(k, 10, 19))
        near = np.exp(-np.abs(np.abs(self.look.y - lines[middle]) - gap) / (0.036 * self.h))
        reveal = 255 - (255 - reveal) * (1 - near[..., None] * warm)
        moments = [k] if k < 12 else np.linspace(k - 0.85, k, 11)  # real blur while it flies
        out = sum(self.apart(plate, reveal, lines, middle, float(m)) for m in moments)
        return out / len(moments)

    def lines(self, cut: dict) -> list[np.ndarray]:
        """Each line as a height for every column, from top to bottom."""
        raw = cut["lines"]
        if isinstance(raw, str):
            with open(self.edit.beside(raw)) as file:
                raw = json.load(file)
        across = np.arange(self.w, dtype=np.float32) / self.w
        drawn = [np.interp(across, *zip(*sorted(line))) * self.h for line in raw]
        return sorted((line.astype(np.float32) for line in drawn), key=lambda line: line.mean())

    def lit(self, plate, lines, middle, k):
        """Light runs along the lines from right to left before anything moves."""
        head = along([[0, 1.0], [1, 0.75], [2, 0.35], [3, -0.1], [4, -0.5]], min(k, 4))[0] * self.w
        shown = smooth(self.look.x, head - 10, head + 70)
        glow = np.zeros((self.h, self.w), np.float32)
        core = np.zeros_like(glow)
        for i, line in enumerate(lines):
            away = np.abs(self.look.y - line)
            main = i == middle
            glow = np.maximum(glow, np.exp(-away / (34 if main else 15)) * (0.85 if main else 0.32))
            core = np.maximum(core, np.exp(-((away / (3.4 if main else 1.8)) ** 2)) * (1 if main else 0.75))
        glow, core = (glow * shown)[..., None], (core * shown)[..., None]
        plate = 255 - (255 - plate) * (1 - glow * np.array([1, 0.55, 0.11], np.float32))
        return plate * (1 - core) + np.array([255, 226, 150], np.float32) * core, glow

    def apart(self, plate, reveal, lines, middle, k):
        """The pieces between the lines. Above the middle they go up, below it down."""
        pieces = [(None, lines[0])] + list(zip(lines, lines[1:])) + [(lines[-1], None)]
        fly = max(0, k - 12)
        gap = along([[4, 6], [5, 30], [6, 52], [8, 66], [12, 84]], min(k, 12))[0] * self.h / 1280
        far = 1650 * self.h / 1280 * (min(fly, 12) / 9) ** 1.75
        out = reveal.copy()
        order = sorted(range(len(pieces)), key=lambda i: -abs(i - middle - 0.5))
        for i in order:
            above, below = pieces[i]
            up = i <= middle
            depth = (middle - i) if up else (i - middle - 1)
            most = max(1, middle if up else len(pieces) - middle - 2)
            speed = 0.56 + 0.44 * depth / most
            mask = np.ones((self.h, self.w), np.float32)
            if above is not None:
                mask *= np.clip(self.look.y - above + 0.5, 0, 1)
            if below is not None:
                mask *= np.clip(below - self.look.y + 0.5, 0, 1)
            edge = [line for line in (above, below) if line is not None]
            centre = (self.w / 2, float(np.mean(edge)))
            turn = (2.2 if i % 2 else -2.0) * min(1.6, fly / 9)
            matrix = cv2.getRotationMatrix2D(centre, turn, 1 + 0.30 * min(1.4, fly / 9))
            matrix[1, 2] += (-1 if up else 1) * (gap + speed * far)
            size = (self.w, self.h)
            mask = cv2.warpAffine(mask, matrix, size)[..., None]
            piece = cv2.warpAffine(plate, matrix, size, borderMode=cv2.BORDER_REPLICATE)
            out = out * (1 - mask) + piece * mask
        return out

    # ---- words --------------------------------------------------------------------------

    def write(self, picture: np.ndarray, n: int, layer: str, glow: bool = False) -> np.ndarray:
        for block in self.blocks:
            if block.get("layer", "front") != layer:
                continue
            if not self.edit.frame(block["from"]) <= n < self.edit.frame(block["to"]):
                continue
            plain = np.zeros((self.h, self.w), np.float32)
            heavy = np.zeros_like(plain)
            for word in block["laid"]:
                age = n - self.edit.frame(word["at"])
                target = heavy if word["big"] else plain
                self.letters.draw(target, word, age, block.get("in") == "stamp" and word["big"])
            colour = getattr(self.look, block.get("colour", "ink" if layer == "behind" else "paper"))
            if glow:  # lift the picture around dark words, so they read on any background
                halo = np.clip(cv2.GaussianBlur(heavy, (0, 0), 13) * 1.5, 0, 1)[..., None]
                picture = 255 - (255 - picture) * (1 - 0.55 * halo * np.array([1, 0.86, 0.5], np.float32))
            small = self.look.paper if layer == "front" else colour
            picture = picture * (1 - plain[..., None]) + small * plain[..., None]
            picture = picture * (1 - heavy[..., None]) + colour * heavy[..., None]
        return picture

    @lru_cache(maxsize=8)
    def bed(self, j: int):
        """A dark bed that starts above the highest word of the shot and stays for the whole shot."""
        start, stop = self.first[j], self.edit.frame(self.edit.shots[j]["to"])
        tops = [
            min(word["y"] for word in block["laid"])
            for block in self.blocks
            if block.get("layer", "front") == "front" and block.get("bed", True) and block["laid"]
            and self.edit.frame(block["from"]) < stop and self.edit.frame(block["to"]) > start
        ]
        if not tops:
            return None
        top = min(tops)
        soft = self.h * 0.16
        return (1 - 0.84 * smooth(self.look.y, top - soft, top + self.h * 0.03))[..., None]

    # ---- one film frame -------------------------------------------------------------------

    def compose(self, n: int, grain: bool = True) -> np.ndarray:
        j = max(i for i, start in enumerate(self.first) if start <= n)
        shot = self.edit.shots[j]
        out = self.picture(j, n)
        if shot["look"] != "raw":
            out = out * (1 - 0.75 * self.look.edge)
        bed = self.bed(j)
        if bed is not None:
            out = out * bed
        out = self.write(out, n, "front")
        if grain and shot["look"] != "raw":
            out = self.look.grain(out, n, 4.5 if shot["look"] == "colour" else 7)
        return out

    def jpeg(self, n: int) -> bytes:
        picture = self.compose(n).clip(0, 255).astype(np.uint8)
        picture = cv2.cvtColor(picture, cv2.COLOR_RGB2BGR)
        return cv2.imencode(".jpg", picture, [cv2.IMWRITE_JPEG_QUALITY, 95])[1].tobytes()


FILM: Film | None = None


def draw(n: int) -> bytes:
    return FILM.jpeg(n)


def sheet(edit: Edit, moments: list[float], out: str) -> None:
    tiles = []
    for moment in moments:
        tile = cv2.imdecode(np.frombuffer(FILM.jpeg(edit.frame(moment)), np.uint8), cv2.IMREAD_COLOR)
        tile = cv2.resize(tile, (240, round(240 * edit.height / edit.width)), interpolation=cv2.INTER_AREA)
        cv2.putText(tile, f"{moment:.2f}", (6, 20), 0, 0.6, (0, 200, 255), 2)
        tiles.append(tile)
    row = 9
    tiles += [np.zeros_like(tiles[0])] * (-len(tiles) % row if len(tiles) > row else 0)
    row = min(row, len(tiles))
    rows = [np.hstack(tiles[i : i + row]) for i in range(0, len(tiles), row)]
    cv2.imwrite(out, np.vstack(rows))


def film(edit: Edit, out: str, jobs: int, crf: int) -> None:
    command = ["ffmpeg", "-v", "error", "-y", "-f", "image2pipe", "-c:v", "mjpeg"]
    command += ["-framerate", str(edit.fps), "-i", "-"]
    if edit.audio:
        command += ["-i", edit.audio, "-map", "0:v", "-map", "1:a", "-c:a", "aac", "-b:a", "256k"]
    command += ["-c:v", "libx264", "-preset", "fast", "-crf", str(crf), "-pix_fmt", "yuv420p"]
    command += ["-t", f"{edit.end:.4f}", "-movflags", "+faststart", out]
    began = time.time()
    with multiprocessing.get_context("fork").Pool(jobs) as pool:
        encoder = subprocess.Popen(command, stdin=subprocess.PIPE)
        try:
            for picture in pool.imap(draw, range(edit.total), chunksize=6):
                encoder.stdin.write(picture)
        except BrokenPipeError:
            fail("ffmpeg stopped. Its message is above")
        encoder.stdin.close()
        if encoder.wait():
            fail("ffmpeg failed. Its message is above")
    print(f"{out}: {edit.total} frames in {time.time() - began:.1f} s", file=sys.stderr)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("edit", help="the edit file (JSON)")
    parser.add_argument("-o", "--out", required=True, help="film (.mp4), or a sheet (.jpg) with --at")
    parser.add_argument("--at", help="only these film times, for example 3.2,4.5")
    parser.add_argument("--jobs", type=int, default=max(1, (os.cpu_count() or 4) - 2))
    parser.add_argument("--crf", type=int, default=21, help="smaller is better and bigger")
    args = parser.parse_args()
    global FILM
    edit = Edit(args.edit)
    FILM = Film(edit)
    if args.at:
        sheet(edit, [float(part) for part in args.at.split(",")], args.out)
        return
    for j, shot in enumerate(edit.shots):  # measure once, before the work is shared out
        if shot["src"] != "black" and shot["look"] != "raw":
            FILM.level(j)
    film(edit, args.out, args.jobs, args.crf)


if __name__ == "__main__":
    main()

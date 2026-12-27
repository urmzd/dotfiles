"""Lettering for a montage: one font, one left edge, one baseline.

A small line gives the context. One heavy line carries the weight and fills the width.
Each word appears on the frame it is said. Words never shake.
"""

from __future__ import annotations

from functools import lru_cache
from pathlib import Path

import cv2
import numpy as np
from PIL import Image, ImageDraw, ImageFont

FALLBACK = [
    "/System/Library/Fonts/Supplemental/DIN Condensed Bold.ttf",
    "/System/Library/Fonts/Supplemental/Impact.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSansCondensed-Bold.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
]
RISE = 3  # frames a word needs to rise out of its baseline
STAMP = (1.13, 1.045, 1.012)  # a stamped word lands a little large, then sits


class Letters:
    def __init__(self, width: int, height: int, font: str | None = None):
        self.width, self.height = width, height
        self.font = font or next((f for f in FALLBACK if Path(f).exists()), None)
        if not self.font:
            raise SystemExit('letters: set "font" in the edit file to a .ttf or .otf file')
        self.margin = round(width * 0.061)
        self.column = width - 2 * self.margin
        self.type = lru_cache(maxsize=None)(self._type)
        self.fit = lru_cache(maxsize=None)(self._fit)
        self.masks = lru_cache(maxsize=None)(self._masks)

    def _type(self, size: int, weight: int):
        font = ImageFont.truetype(self.font, size)
        try:
            font.set_variation_by_axes([weight])
        except (OSError, ValueError):  # a font with one fixed weight
            pass
        return font

    def caps(self, size: int, weight: int) -> tuple[int, int]:
        box = self.type(size, weight).getbbox("H")
        return box[1], box[3]

    def _fit(self, text: str, width: int, weight: int, tallest: int) -> int:
        """The size at which a line fills the width, or reaches its tallest."""
        low, high = 8, 1200
        while high - low > 1:
            size = (low + high) // 2
            top, bottom = self.caps(size, weight)
            box = self.type(size, weight).getbbox(text)
            fits = box[2] - box[0] <= width and bottom - top <= tallest
            low, high = (size, high) if fits else (low, size)
        return low

    def _masks(self, line: tuple[str, ...], size: int, weight: int) -> list:
        """For each word: its offset from the left edge and the cap line, and its mask."""
        font = self.type(size, weight)
        left = font.getbbox(line[0])[0]
        top, bottom = self.caps(size, weight)
        pad = int((bottom - top) * 0.24) + 3
        placed, before = [], ""
        for word in line:
            wide = int(font.getlength(word) + size * 0.12) + 14
            image = Image.new("L", (wide, bottom - top + 2 * pad))
            ImageDraw.Draw(image).text((4, pad - top), word, font=font, fill=255)
            x = font.getlength(before) - left - 4
            placed.append((x, -pad, np.asarray(image, np.float32) / 255))
            before += word + " "
        return placed

    def lay(self, block: dict) -> list[dict]:
        """Place a block of words, bottom up from its baseline."""
        baseline = round(block.get("y", 0.844) * self.height)
        tallest = round(block.get("tallest", 0.197) * self.height)
        placed = []
        for line in reversed(block.get("big", [])):
            words = tuple(word for word, _ in line)
            size = self.fit(" ".join(words), self.column, 700, tallest)
            top, bottom = self.caps(size, 700)
            baseline -= bottom - top
            placed += self._place(words, line, size, 700, baseline, True)
            baseline -= int(max(self.height * 0.0156, (bottom - top) * 0.17))
        if block.get("small"):
            words = tuple(word for word, _ in block["small"])
            size = self.fit(" ".join(words), self.column, 500, round(self.height * 0.03))
            top, bottom = self.caps(size, 500)
            baseline -= bottom - top
            placed += self._place(words, block["small"], size, 500, baseline, False)
        return placed

    def _place(self, words, line, size, weight, y, big) -> list[dict]:
        return [
            {"mask": mask, "x": self.margin + dx, "y": y + dy, "at": at, "big": big}
            for (dx, dy, mask), (_, at) in zip(self.masks(words, size, weight), line)
        ]

    def draw(self, layer: np.ndarray, word: dict, age: int, stamp: bool) -> None:
        """Draw one word, age frames after it was said, into a layer of 0 to 1."""
        if age < 0:
            return
        mask, x, y = word["mask"], word["x"], word["y"]
        if stamp and age < len(STAMP):
            grow = STAMP[age]
            high, wide = mask.shape
            mask = cv2.resize(mask, (int(wide * grow), int(high * grow)))
            x -= (mask.shape[1] - wide) / 2
            y -= (mask.shape[0] - high) / 2
        elif not stamp and age < RISE:
            out = int(round((1 - (age + 1) / (RISE + 1)) ** 3 * mask.shape[0] * 0.8))
            risen = np.zeros_like(mask)
            risen[out:] = mask[: mask.shape[0] - out]
            mask = risen
        paste(layer, mask, x, y)


def paste(layer: np.ndarray, mask: np.ndarray, x: float, y: float) -> None:
    left, top = int(np.floor(x)), int(np.floor(y))
    dx, dy = x - left, y - top
    if dx > 0.02 or dy > 0.02:
        padded = np.pad(mask, ((0, 1), (0, 1)))
        shift = np.array([[1, 0, dx], [0, 1, dy]], np.float32)
        mask = cv2.warpAffine(padded, shift, padded.shape[::-1])
    x0, y0 = max(0, left), max(0, top)
    x1, y1 = min(layer.shape[1], left + mask.shape[1]), min(layer.shape[0], top + mask.shape[0])
    if x1 > x0 and y1 > y0:
        part = mask[y0 - top : y1 - top, x0 - left : x1 - left]
        layer[y0:y1, x0:x1] = np.maximum(layer[y0:y1, x0:x1], part)

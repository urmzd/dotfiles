"""Shared parts of the montage tools: time, frame folders and the edit file."""

from __future__ import annotations

import json
import math
import re
import sys
from functools import lru_cache
from pathlib import Path

PICTURES = {".jpg", ".jpeg", ".png"}
SHOT = {"look": "ink", "step": 1, "push": 0.0, "cam": [0.5, 0.5, 1], "flash": False, "punch": 0.05}


def fail(message: str) -> None:
    sys.exit(f"{Path(sys.argv[0]).name}: {message}")


def natural(path: Path) -> list:
    return [int(part) if part.isdigit() else part for part in re.split(r"(\d+)", path.name)]


@lru_cache(maxsize=None)
def frames(folder: str) -> tuple[str, ...]:
    """The pictures of one clip, in order. Frame numbers start at 1."""
    where = Path(folder)
    if not where.is_dir():
        fail(f"no folder {folder}")
    found = sorted((p for p in where.iterdir() if p.suffix.lower() in PICTURES), key=natural)
    if not found:
        fail(f"no pictures in {folder}")
    return tuple(map(str, found))


class Edit:
    """One edit file, with defaults filled in and paths resolved beside it."""

    def __init__(self, path: str | Path):
        self.path = Path(path).resolve()
        try:
            raw = json.loads(self.path.read_text())
        except (OSError, json.JSONDecodeError) as error:
            fail(f"cannot read {path}: {error}")
        self.fps = raw.get("fps", 30)
        self.width, self.height = raw.get("size", [720, 1280])
        self.audio = self.beside(raw["audio"]) if raw.get("audio") else None
        self.font = self.beside(raw["font"]) if raw.get("font") else None
        self.colours = raw.get("colours", {})
        self.lock = raw.get("lock")
        self.words = raw.get("words", [])
        self.sources = {name: self.beside(where) for name, where in raw.get("sources", {}).items()}
        self.shots = [{**SHOT, **shot} for shot in raw.get("shots", [])]
        if not self.shots:
            fail(f"{path} has no shots")
        for shot in self.shots:
            if shot["src"] != "black" and shot["src"] not in self.sources:
                fail(f"shot at {shot['at']} uses the unknown source {shot['src']!r}")
        self.end = raw.get("end", self.shots[-1]["to"])
        self.total = self.frame(self.end)

    def beside(self, where: str) -> str:
        path = Path(where).expanduser()
        return str(path if path.is_absolute() else self.path.parent / path)

    def frame(self, seconds: float) -> int:
        """The film frame that is on screen at a time."""
        return round(seconds * self.fps + 1e-6)

    def source_frame(self, shot: dict, n: int) -> int:
        """The source frame that film frame n shows: tied to the contact when there is one."""
        if "hit" in shot:
            number = shot["hit"] + (n - self.frame(shot["on"])) * shot["step"]
        else:
            number = shot.get("from", 1) + (n - self.frame(shot["at"])) * shot["step"]
        return math.floor(number + 1e-6) if shot["step"] < 1 else round(number)

    def film_time(self, shot: dict, number: float) -> float:
        """When a source frame is on screen."""
        first, start = (shot["hit"], shot["on"]) if "hit" in shot else (shot.get("from", 1), shot["at"])
        return start + (number - first) / self.fps / shot["step"]

    def contacts(self, shot: dict) -> list[float]:
        """The film times of every contact in a shot."""
        main = [shot["on"]] if "hit" in shot else []
        return main + [self.film_time(shot, number) for number in shot.get("hits", [])]

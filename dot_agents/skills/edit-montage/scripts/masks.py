# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy", "opencv-python-headless"]
# ///
"""masks.py: turn raw person masks into one steady cut-out for each frame.

  uv run masks.py frames/walk -o masks/walk --people raw/people --body raw/body --look look.jpg

It joins both kinds of mask, takes the middle value over five frames so edges do not
flicker, keeps the biggest shape, closes gaps, fills holes and softens the edge.
Always open the --look sheet. Bright orange shows what is not him or her.
"""

from __future__ import annotations

import argparse
from pathlib import Path

import cv2
import numpy as np
from montage import fail, frames


def join(name: str, people: str | None, body: str | None, size: tuple[int, int]) -> np.ndarray:
    """Everything the two methods found of the person in the middle of the picture."""
    wide, high = size
    masks = []
    for file in sorted(Path(people).glob(f"{name}_*.png")) if people else []:
        mask = cv2.resize(cv2.imread(str(file), cv2.IMREAD_GRAYSCALE), size, interpolation=cv2.INTER_AREA)
        masks.append(mask)
    if masks:  # small shapes and shapes at the side are other people
        middle = [mask[:, wide // 8 : -wide // 8].sum(dtype=np.int64) for mask in masks]
        masks = [mask for mask, share in zip(masks, middle) if share > 0.25 * max(middle)]
    file = Path(body, f"{name}.png") if body else None
    if file and file.exists():
        masks.append(cv2.resize(cv2.imread(str(file), cv2.IMREAD_GRAYSCALE), size))
    return np.max(masks, 0) if masks else np.zeros((high, wide), np.uint8)


def clean(mask: np.ndarray, soft: float) -> np.ndarray:
    solid = (mask > 95).astype(np.uint8)
    count, labels, stats, _ = cv2.connectedComponentsWithStats(solid)
    if count < 2:
        return np.zeros_like(mask)
    solid = (labels == 1 + stats[1:, cv2.CC_STAT_AREA].argmax()).astype(np.uint8)
    kernel = cv2.getStructuringElement(cv2.MORPH_ELLIPSE, (21, 21))
    padded = cv2.copyMakeBorder(solid, 30, 30, 30, 30, cv2.BORDER_REPLICATE)
    solid = cv2.morphologyEx(padded, cv2.MORPH_CLOSE, kernel)[30:-30, 30:-30]
    outline, _ = cv2.findContours(solid, cv2.RETR_EXTERNAL, cv2.CHAIN_APPROX_NONE)
    full = np.zeros_like(solid)
    cv2.drawContours(full, outline, -1, 1, cv2.FILLED)
    return cv2.GaussianBlur(full * 255.0, (0, 0), soft).clip(0, 255).astype(np.uint8)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("frames", help="folder with the frames")
    parser.add_argument("-o", "--out", required=True, help="folder for the finished masks")
    parser.add_argument("--people", help="folder from: vision people")
    parser.add_argument("--body", help="folder from: vision body")
    parser.add_argument("--steady", type=int, default=5, help="frames in the middle value (odd)")
    parser.add_argument("--soft", type=float, default=1.6, help="softness of the edge in pixels")
    parser.add_argument("--look", help="write a sheet that shows the cut-out")
    args = parser.parse_args()
    if not args.people and not args.body:
        fail("give --people, --body or both")
    files = [Path(file) for file in frames(args.frames)]
    high, wide = cv2.imread(str(files[0])).shape[:2]
    shrink = min(1, 960 / max(wide, high))
    size = (round(wide * shrink), round(high * shrink))
    raw = np.stack([join(file.stem, args.people, args.body, size) for file in files])
    half = args.steady // 2
    padded = np.pad(raw, ((half, half), (0, 0), (0, 0)), mode="edge")
    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    empty = []
    for i, file in enumerate(files):
        steady = np.median(padded[i : i + 2 * half + 1], 0).astype(np.uint8)
        mask = clean(steady, args.soft)
        if not mask.any():
            empty.append(i + 1)
        cv2.imwrite(str(out / f"{file.stem}.png"), mask)
    print(f"{out}: {len(files)} masks" + (f", nobody in frames {empty[:10]}" if empty else ""))
    if args.look:
        tiles = []
        for i in np.linspace(0, len(files) - 1, min(20, len(files))).astype(int):
            picture = cv2.resize(cv2.imread(str(files[i])), size)
            mask = cv2.imread(str(out / f"{files[i].stem}.png"), cv2.IMREAD_GRAYSCALE)[..., None] / 255
            shown = (picture * mask + np.array([40, 170, 255]) * (1 - mask)).astype(np.uint8)
            tile = cv2.resize(shown, (220, round(220 * size[1] / size[0])), interpolation=cv2.INTER_AREA)
            cv2.putText(tile, str(i + 1), (4, 16), 0, 0.5, (0, 0, 255), 1)
            tiles.append(tile)
        tiles += [np.zeros_like(tiles[0])] * (-len(tiles) % 10)
        cv2.imwrite(args.look, np.vstack([np.hstack(tiles[i : i + 10]) for i in range(0, len(tiles), 10)]))


if __name__ == "__main__":
    main()

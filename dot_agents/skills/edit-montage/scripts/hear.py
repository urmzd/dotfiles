# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy", "scipy"]
# ///
"""hear.py: measure sound, so cuts and flashes land where the ear hears them.

  hear.py hits stems/song/drums.wav -o hits.json   when every kick and snare starts
  hear.py strikes clip.mp4                         when something lands in a clip, by its own sound
  hear.py grid hits.json                           where kicks and snares sit on the count
  hear.py splice song.wav --leave 45 --land 182    the best place to jump inside a song
  hear.py check mix.m4a                            loudness, peaks, clicks and holes
"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
from collections import Counter

import numpy as np
from scipy.signal import butter, sosfiltfilt, stft

RATE = 48000


def load(path: str, start: float = 0, seconds: float | None = None) -> np.ndarray:
    span = ["-ss", str(max(0, start))] + (["-t", str(seconds)] if seconds else [])
    raw = subprocess.run(
        ["ffmpeg", "-nostdin", "-v", "error", *span, "-i", path, "-ac", "1", "-ar", str(RATE), "-f", "f32le", "-"],
        capture_output=True,
    )
    if raw.returncode or not raw.stdout:
        sys.exit(f"hear.py: cannot read {path}: {raw.stderr.decode().strip()}")
    return np.frombuffer(raw.stdout, np.float32).astype(float)


def level(sound: np.ndarray, low: float, high: float) -> np.ndarray:
    """Loudness of one band in steps of 1 ms."""
    band = sosfiltfilt(butter(3, [low, high], "band", fs=RATE, output="sos"), sound)
    size = RATE // 250
    return np.sqrt(np.convolve(band**2, np.ones(size) / size, "same")[:: RATE // 1000])


def starts(loud: np.ndarray, apart: int = 60, least: float = 0.35) -> list[tuple[float, float]]:
    """Steep rises in one band: the time each one starts, and how strong it is."""
    top = np.percentile(loud, 99.8) + 1e-9
    curve = np.log10(loud + loud.max() * 0.004 + 1e-12)
    rise = np.pad(np.maximum(0, curve[8:] - curve[:-8]), 4)
    found = []
    for i in range(apart, len(rise) - apart):
        if rise[i] < least or rise[i] < rise[i - apart : i + apart + 1].max():
            continue
        peak = loud[i : i + 45].max()
        if peak < 0.22 * top:
            continue
        begin = max(0, i - 12)
        found.append(((begin + int(np.argmax(loud[begin : i + 45] > 0.35 * peak))) / 1000, peak / top))
    return found


def hits(args) -> None:
    sound = load(args.audio)
    kick = level(sound, 35, 110)
    snare = 0.5 * level(sound, 160, 420) + level(sound, 2500, 9000)
    found = [{"t": round(t, 3), "kind": "kick", "strength": round(float(s), 2)} for t, s in starts(kick)]
    found += [{"t": round(t, 3), "kind": "snare", "strength": round(float(s), 2)} for t, s in starts(snare)]
    found.sort(key=lambda hit: hit["t"])
    count = Counter(hit["kind"] for hit in found)
    print(f"{count['kick']} kicks and {count['snare']} snares", file=sys.stderr)
    text = json.dumps(found)
    if args.out:
        with open(args.out, "w") as file:
            file.write(text)
    else:
        print(text)


def strikes(args) -> None:
    """A glove on a bag is a short sharp sound. It names the frame of contact."""
    found = starts(level(load(args.clip), 1200, 9000), apart=100)
    if not found:
        sys.exit("hear.py: no sharp sounds. The clip may have music over it, or no sound of its own")
    print("  time  frame  strength")
    for t, strength in found:
        print(f"{t:6.2f}  {round(t * args.fps) + 1:5}  {strength:.2f}")
    print("Look at two frames on each side before you trust one: a phone can be a frame out.", file=sys.stderr)


def tempo(times: np.ndarray, weights: np.ndarray, slow: float, fast: float) -> float:
    """The count that the hits repeat on, in seconds."""

    def score(beat: float) -> float:
        turns = np.exp(2j * np.pi * times / beat)
        half = np.exp(4j * np.pi * times / beat)
        return abs((weights * turns).sum()) + 0.5 * abs((weights * half).sum())

    coarse = 60 / np.arange(slow, fast, 0.05)
    best = max(coarse, key=score)
    return max(np.linspace(best * 0.999, best * 1.001, 400), key=score)


def grid(args) -> None:
    with open(args.hits) as file:
        found = [hit for hit in json.load(file) if hit["strength"] >= 0.5]
    if len(found) < 8:
        sys.exit("hear.py: too few strong hits for a grid")
    times = np.array([hit["t"] for hit in found])
    weights = np.array([hit["strength"] for hit in found])
    beat = args.beat or tempo(times, weights, args.slow, args.fast)
    kicks = np.array([hit["t"] for hit in found if hit["kind"] == "kick"])
    start = args.start if args.start is not None else float(kicks[0] if len(kicks) else times[0])
    print(f"count {beat:.5f} s ({60 / beat:.2f} a minute), counted from {start:.3f} s")
    alone = [hit["t"] for hit in found if hit["kind"] == "snare" and np.abs(kicks - hit["t"]).min(initial=1) > 0.06]
    for kind, moments in (("kick", kicks), ("snare", np.array(alone))):
        if not len(moments):
            continue
        place = (moments - start) / beat % 1
        shares = np.histogram((place + 0.125) % 1, bins=4, range=(0, 1))[0] / len(place)
        spots = ", ".join(f"{share:.0%} {name}" for share, name in zip(shares, ("on it", "1/4", "1/2", "3/4")) if share > 0.05)
        print(f"{kind:5} ({len(place):3}): {spots}")
    print("Put contacts and flashes on the measured hits, not on the count.")


def pattern(flux: np.ndarray, rate: float, start: float, stop: float, zero: float, bar: float) -> np.ndarray:
    """The rhythm of one bar as a set of phases, measured from a moment."""
    at = np.arange(int(start * rate), int(stop * rate))
    part = np.maximum(0, flux[at] - np.median(flux[at]))
    phase = np.exp(2j * np.pi * (at / rate - zero) / bar)
    return np.array([(part * phase**-k).sum() / (part.sum() + 1e-9) for k in range(1, 17)])


def splice(args) -> None:
    sound = load(args.audio)
    hop = 240
    _, _, spectrum = stft(sound, RATE, nperseg=1024, noverlap=1024 - hop)
    flux = np.maximum(0, np.diff(np.log1p(1000 * np.abs(spectrum)), axis=1)).sum(0)
    rate = RATE / hop
    span = args.bar * 6
    leave = pattern(flux, rate, args.leave - span, args.leave, args.leave, args.bar)
    best = (-1.0, args.land)
    for shift in np.arange(-args.bar / 2, args.bar / 2, 0.004):
        land = args.land + shift
        after = pattern(flux, rate, land, land + span, land, args.bar)
        fit = float(np.real(np.vdot(after, leave)) / (np.linalg.norm(after) * np.linalg.norm(leave) + 1e-9))
        best = max(best, (fit - 0.05 * abs(shift), land))
    print(f"leave at {args.leave:.3f} s, land at {best[1]:.3f} s, fit {best[0]:.2f} (over 0.8 is safe to listen to)")


def check(args) -> None:
    report = subprocess.run(
        ["ffmpeg", "-hide_banner", "-nostats", "-i", args.audio, "-af", "ebur128=peak=true", "-f", "null", "-"],
        capture_output=True, text=True,
    ).stderr
    loud = re.findall(r"I:\s+(-?[\d.]+) LUFS", report)
    peak = re.findall(r"Peak:\s+(-?[\d.]+) dBFS", report)
    if loud and peak:
        print(f"loudness {loud[-1]} LUFS (aim for -14), highest peak {peak[-1]} dBFS (stay under -1)")
    sound = load(args.audio)
    sharp = np.abs(sosfiltfilt(butter(4, 12000, "high", fs=RATE, output="sos"), sound))
    size = 96
    sharp = sharp[: len(sharp) // size * size].reshape(-1, size).max(1)
    near = np.array([np.median(sharp[max(0, i - 25) : i + 26]) for i in range(len(sharp))]) + 1e-4
    clicks = np.where((sharp > 14 * near) & (sharp > 0.004))[0] * size / RATE
    print("clicks at", [round(float(t), 2) for t in clicks[:12]] or "none")
    step = RATE // 100
    loud = np.sqrt(np.convolve(sound**2, np.ones(step) / step, "same")[::step]) + 1e-7
    holes = [
        round(i / 100, 2)
        for i in range(20, len(loud) - 20)
        if loud[i] < 0.0004 and loud[i - 12 : i - 4].mean() > 0.02 and loud[i + 4 : i + 12].mean() > 0.02
    ]
    print("short holes at", holes[:12] or "none")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    jobs = parser.add_subparsers(dest="job", required=True)
    job = jobs.add_parser("hits", help="kick and snare starts, best from a drum stem")
    job.add_argument("audio")
    job.add_argument("-o", "--out")
    job.set_defaults(run=hits)
    job = jobs.add_parser("strikes", help="frames where something lands, from a clip's own sound")
    job.add_argument("clip")
    job.add_argument("--fps", type=float, default=30, help="frame rate of the frames you cut")
    job.set_defaults(run=strikes)
    job = jobs.add_parser("grid", help="the count, and where the hits sit on it")
    job.add_argument("hits")
    job.add_argument("--beat", type=float, help="seconds for one count, if you know it")
    job.add_argument("--start", type=float, help="a moment that is on the count")
    job.add_argument("--slow", type=float, default=70, help="slowest tempo to try")
    job.add_argument("--fast", type=float, default=200, help="fastest tempo to try")
    job.set_defaults(run=grid)
    job = jobs.add_parser("splice", help="line up two parts of one song")
    job.add_argument("audio")
    job.add_argument("--leave", type=float, required=True, help="where you leave, on a bar line")
    job.add_argument("--land", type=float, required=True, help="about where you land")
    job.add_argument("--bar", type=float, required=True, help="seconds for one bar")
    job.set_defaults(run=splice)
    job = jobs.add_parser("check", help="loudness, peaks, clicks and holes of a finished mix")
    job.add_argument("audio")
    job.set_defaults(run=check)
    args = parser.parse_args()
    args.run(args)


if __name__ == "__main__":
    main()

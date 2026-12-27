# /// script
# requires-python = ">=3.10"
# dependencies = ["faster-whisper", "numpy", "scipy"]
# ///
"""transcribe.py: every spoken word with the moment it really starts.

  uv run transcribe.py stems/scene/vocals.wav -o words.json
  uv run transcribe.py voice.wav --models small.en,medium.en,large-v3-turbo

Speech readers give rough times, often 0.1 to 0.3 s off. Each word is moved to the
steepest rise of the voice near that time, so lettering lands on the word.
With several models it also prints where they disagree. When they do, ask a person
before you put the words on screen.
"""

from __future__ import annotations

import argparse
import difflib
import json
import re
import subprocess
import sys

import numpy as np
from scipy.signal import butter, sosfiltfilt

RATE = 16000


def rises(sound: np.ndarray) -> np.ndarray:
    """How fast the voice gets louder, in steps of 1 ms."""
    band = sosfiltfilt(butter(3, [180, 5000], "band", fs=RATE, output="sos"), sound)
    loud = np.sqrt(np.convolve(band**2, np.ones(160) / 160, "same")[:: RATE // 1000])
    curve = np.log10(loud + 2e-4)
    return np.pad(curve[24:] - curve[:-24], 12)


def snap(rise: np.ndarray, times: list[float], reach: float) -> list[float]:
    """Move each time to the steepest rise near it, and keep the words in order."""
    moved, before = [], -1.0
    for i, t in enumerate(times):
        after = times[i + 1] if i + 1 < len(times) else t + 2 * reach
        low = max(0, int(max(t - reach, before + 0.06) * 1000))
        high = min(len(rise), int(max(t + 0.02, min(t + reach, after - 0.03)) * 1000))
        if high - low > 2 and rise[low:high].max() >= 0.12:
            t = (low + int(np.argmax(rise[low:high]))) / 1000
        before = max(t, before + 0.06)
        moved.append(round(before, 3))
    return moved


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("audio", help="a clean voice, best from stems.py")
    parser.add_argument("-o", "--out", help="write the words as JSON")
    parser.add_argument("--models", default="small.en", help="one or more, separated by commas")
    parser.add_argument("--reach", type=float, default=0.10, help="how far a word may move, in seconds")
    args = parser.parse_args()
    from faster_whisper import WhisperModel

    raw = subprocess.run(
        ["ffmpeg", "-nostdin", "-v", "error", "-i", args.audio, "-ac", "1", "-ar", str(RATE), "-f", "f32le", "-"],
        capture_output=True, check=True,
    ).stdout
    sound = np.frombuffer(raw, np.float32).copy()
    sound = sound / max(0.05, np.abs(sound).max()) * 0.9
    rise = rises(sound.astype(float))
    texts, words = {}, []
    for name in args.models.split(","):
        model = WhisperModel(name, device="cpu", compute_type="int8")
        parts, _ = model.transcribe(sound, beam_size=5, word_timestamps=True, condition_on_previous_text=False)
        heard = [word for part in parts for word in part.words]
        moved = snap(rise, [word.start for word in heard], args.reach)
        words = [
            {"word": word.word.strip(), "t": t, "read": round(word.start, 2)} for word, t in zip(heard, moved)
        ]
        texts[name] = [re.sub(r"[^\w']", "", word["word"]).lower() for word in words]
        print(f"{name}: {' '.join(word['word'] for word in words)}")
    names = list(texts)
    for other in names[:-1]:
        for kind, a, b, c, d in difflib.SequenceMatcher(None, texts[other], texts[names[-1]]).get_opcodes():
            if kind != "equal":
                near = words[min(c, len(words) - 1)]["t"] if words else 0
                mine, last = " ".join(texts[other][a:b]) or "-", " ".join(texts[names[-1]][c:d]) or "-"
                print(f"  disagree near {near:.1f} s: {other} hears {mine!r}, {names[-1]} hears {last!r}")
    if args.out:
        with open(args.out, "w") as file:
            json.dump(words, file, indent=1)
        print(f"{args.out}: {len(words)} words", file=sys.stderr)


if __name__ == "__main__":
    main()

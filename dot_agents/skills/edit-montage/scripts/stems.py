# /// script
# requires-python = ">=3.10,<3.13"
# dependencies = ["demucs==4.1.0", "numpy", "torch<2.9", "torchaudio<2.9"]
# ///
"""stems.py: split a recording into drums, bass, other and vocals.

  uv run stems.py song.m4a -o stems/song
  uv run stems.py scene.wav -o stems/scene --from 20 --to 66

Use the vocals under a song, and the drums to time cuts and flashes.
The first run downloads the model (about 80 MB).
"""

from __future__ import annotations

import argparse
import subprocess
from pathlib import Path

import numpy as np
import torch
from demucs.apply import apply_model
from demucs.pretrained import get_model

RATE = 44100


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("audio", help="any file ffmpeg can read")
    parser.add_argument("-o", "--out", required=True, help="folder for the four files")
    parser.add_argument("--from", dest="start", type=float, default=0, help="start, in seconds")
    parser.add_argument("--to", type=float, help="end, in seconds")
    args = parser.parse_args()
    span = ["-ss", str(args.start)] + (["-t", str(args.to - args.start)] if args.to else [])
    raw = subprocess.run(
        ["ffmpeg", "-nostdin", "-v", "error", *span, "-i", args.audio, "-ac", "2", "-ar", str(RATE), "-f", "f32le", "-"],
        capture_output=True, check=True,
    ).stdout
    sound = torch.tensor(np.frombuffer(raw, np.float32).reshape(-1, 2).T.copy())[None]
    mono = sound.mean(1)
    middle, spread = mono.mean(), mono.std() + 1e-8
    device = "mps" if torch.backends.mps.is_available() else "cuda" if torch.cuda.is_available() else "cpu"
    model = get_model("htdemucs")
    parts = apply_model(model, (sound - middle) / spread, device=device, overlap=0.25)[0] * spread + middle
    folder = Path(args.out)
    folder.mkdir(parents=True, exist_ok=True)
    for name, part in zip(model.sources, parts):
        file = folder / f"{name}.wav"
        subprocess.run(
            ["ffmpeg", "-nostdin", "-v", "error", "-y", "-f", "f32le", "-ar", str(RATE), "-ac", "2", "-i", "-", str(file)],
            input=part.numpy().T.astype(np.float32).tobytes(), check=True,
        )
        print(file)
    if args.start:
        print(f"times in these files start at {args.start} s of the recording")


if __name__ == "__main__":
    main()

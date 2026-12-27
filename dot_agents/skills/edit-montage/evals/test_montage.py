"""Checks with made-up pictures and sounds. Needs ffmpeg.

uv run --no-project --with numpy --with scipy --with opencv-python-headless --with pillow \
    python -m unittest discover -s evals
"""

import contextlib
import io
import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace

import cv2
import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))
import check  # noqa: E402
import hear  # noqa: E402
import masks  # noqa: E402
import montage  # noqa: E402
import pick  # noqa: E402
import render  # noqa: E402
import sheet  # noqa: E402
import transcribe  # noqa: E402


def quiet(job, *args):
    """Run something that prints, and return what it said."""
    said = io.StringIO()
    with contextlib.redirect_stdout(said), contextlib.redirect_stderr(io.StringIO()):
        job(*args)
    return said.getvalue()


def encode(pictures, out, rate=30):
    high, wide = pictures[0].shape[:2]
    command = ["ffmpeg", "-nostdin", "-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", "gray", "-s", f"{wide}x{high}"]
    command += ["-r", str(rate), "-i", "-", "-c:v", "libx264", "-crf", "8", "-pix_fmt", "yuv420p", str(out)]
    subprocess.run(command, input=b"".join(p.tobytes() for p in pictures), check=True)


class Case(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.dir = Path(folder.name)
        montage.frames.cache_clear()
        render.read.cache_clear()

    def clip(self, name, count=40):
        """A clip whose brightness is its own frame number, times five."""
        (self.dir / name).mkdir()
        for i in range(1, count + 1):
            cv2.imwrite(str(self.dir / name / f"{i:03d}.png"), np.full((64, 36, 3), i * 5, np.uint8))

    def edit(self, shots, **more):
        names = {shot["src"] for shot in shots} - {"black"}
        for name in names:
            if not (self.dir / name).exists():
                self.clip(name)
        path = self.dir / "edit.json"
        path.write_text(json.dumps({"size": [36, 64], "sources": {n: n for n in names}, "shots": shots, **more}))
        return montage.Edit(path)


class ContactTests(Case):
    def test_contact_frame_is_on_screen_when_the_drum_sounds(self):
        for step in (1, 0.5):
            edit = self.edit([{"at": 0, "to": 1, "src": "kick", "hit": 20, "on": 0.4, "step": step, "look": "raw", "punch": 0}])
            film = render.Film(edit)
            seen = round(film.picture(0, edit.frame(0.4)).mean() / 5)
            self.assertEqual(seen, 20)
            before = round(film.picture(0, edit.frame(0.4) - 2).mean() / 5)
            self.assertEqual(before, 18 if step == 1 else 19)

    def test_flash_is_full_on_the_contact_and_gone_in_nine_frames(self):
        shot = {"at": 0, "to": 1, "src": "kick", "hit": 20, "on": 0.4, "punch": 0}
        plain, lit = (render.Film(self.edit([{**shot, "flash": flash}])) for flash in (False, True))
        away = [float(np.abs(lit.picture(0, 12 + k) - plain.picture(0, 12 + k)).mean()) for k in (-1, 0, 4, 9)]
        self.assertEqual((away[0], away[3]), (0, 0))
        self.assertGreater(away[1], away[2])
        self.assertGreater(away[2], 1)

    def test_light_can_grow_inside_a_shot(self):
        edit = self.edit([{"at": 0, "to": 1, "src": "sun", "from": 20, "step": 0.1, "warm": [[0, 0], [0.9, 1]]}])
        film = render.Film(edit)
        spread = [np.ptp(film.picture(0, n).mean((0, 1))) for n in (0, 14, 27)]
        self.assertLess(spread[0], spread[1])
        self.assertLess(spread[1], spread[2])


class SoundTests(Case):
    def track(self, moments, make, seconds=4.0):
        rate, sound = hear.RATE, np.random.default_rng(1).normal(0, 0.0005, int(seconds * hear.RATE))
        for t in moments:
            part = make(np.arange(int(0.12 * rate)) / rate)
            i = int(t * rate)
            sound[i : i + len(part)] += part[: len(sound) - i]
        path = self.dir / "sound.wav"
        raw = ["ffmpeg", "-nostdin", "-v", "error", "-y", "-f", "f32le", "-ar", str(rate), "-ac", "1", "-i", "-", str(path)]
        subprocess.run(raw, input=sound.astype(np.float32).tobytes(), check=True)
        return str(path)

    def test_kicks_and_snares_are_found_within_ten_milliseconds(self):
        noise = np.random.default_rng(2).normal(0, 1, hear.RATE)
        both = {"kick": [0.5, 1.5, 2.5], "snare": [1.0, 2.0, 3.0]}
        make = {
            "kick": lambda u: 0.8 * np.sin(2 * np.pi * 62 * u) * np.exp(-u * 28),
            "snare": lambda u: 0.5 * noise[: len(u)] * np.exp(-u * 45),
        }
        for kind, moments in both.items():
            out = self.dir / "hits.json"
            quiet(hear.hits, SimpleNamespace(audio=self.track(moments, make[kind]), out=str(out)))
            found = [hit["t"] for hit in json.loads(out.read_text()) if hit["kind"] == kind and hit["strength"] > 0.5]
            self.assertEqual(len(found), len(moments), kind)
            for real, heard in zip(moments, found):
                self.assertAlmostEqual(real, heard, delta=0.010)

    def test_strikes_name_the_frame(self):
        noise = np.random.default_rng(3).normal(0, 1, hear.RATE)
        path = self.track([0.6, 1.4, 2.7], lambda u: 0.4 * noise[: len(u)] * np.exp(-u * 60))
        rows = quiet(hear.strikes, SimpleNamespace(clip=path, fps=30)).splitlines()[1:]
        self.assertEqual([int(row.split()[1]) for row in rows], [19, 43, 82])

    def test_words_keep_their_order_when_two_want_one_moment(self):
        rise = np.zeros(2000)
        rise[1000] = 1
        moved = transcribe.snap(rise, [0.95, 1.05], 0.1)
        self.assertLess(moved[0], moved[1])
        self.assertAlmostEqual(moved[0], 1.0, places=2)


class CheckTests(Case):
    def test_problems_in_the_edit_are_named(self):
        shots = [
            {"at": 0, "to": 1, "src": "a", "from": 1},
            {"at": 1.2, "to": 2, "src": "b", "from": 30},
            {"at": 2, "to": 2.5, "src": "a", "from": 5},
        ]
        said = " | ".join(check.structure(self.edit(shots)))
        self.assertIn("gap of 0.200 s", said)
        self.assertIn("b at 1.20 needs frames 30 to 53, but has 1 to 40", said)
        self.assertIn("a is used 2 times", said)

    def test_a_clean_edit_has_no_problems(self):
        shots = [{"at": 0, "to": 1, "src": "a"}, {"at": 1, "to": 1.5, "src": "black"}, {"at": 1.5, "to": 2, "src": "b"}]
        self.assertEqual(check.structure(self.edit(shots)), [])

    def test_a_strobe_is_refused_and_a_fade_is_not(self):
        edit = self.edit([{"at": 0, "to": 1, "src": "a"}])
        dark, light = np.full((64, 36), 20, np.uint8), np.full((64, 36), 235, np.uint8)
        encode([light if (i // 3) % 2 else dark for i in range(60)], self.dir / "strobe.mp4")
        encode([np.full((64, 36), 20 + 3 * i, np.uint8) for i in range(60)], self.dir / "fade.mp4")
        with contextlib.redirect_stdout(io.StringIO()):
            self.assertTrue(check.flashes(edit, str(self.dir / "strobe.mp4")))
            self.assertEqual(check.flashes(edit, str(self.dir / "fade.mp4")), [])


class SheetTests(Case):
    def test_labels_tell_the_true_time(self):
        encode([np.full((64, 36), i * 2, np.uint8) for i in range(110)], self.dir / "count.mp4")
        seen = sheet.grab(str(self.dir / "count.mp4"), 1.0, 2.0, 2, 36)
        for k, picture in enumerate(seen[:4]):
            self.assertAlmostEqual(picture.mean() / 2, 30 + 15 * k, delta=1.5)


class PersonTests(Case):
    def test_an_old_tab_never_removes_an_answer(self):
        (self.dir / "a.mp4").write_bytes(b"x")
        (self.dir / "clips.json").write_text(json.dumps([{"id": i, "file": "a.mp4"} for i in ("one", "two")]))
        clips = pick.Clips(self.dir / "clips.json")
        clips.keep({"one": {"answer": "yes"}})
        clips.keep({"two": {"answer": "no"}, "stranger": {"answer": "yes"}})
        self.assertEqual(clips.answers(), {"one": {"answer": "yes"}, "two": {"answer": "no"}})

    def test_the_cut_out_keeps_one_body_without_holes(self):
        mask = np.zeros((400, 300), np.uint8)
        cv2.rectangle(mask, (80, 60), (220, 340), 255, -1)
        cv2.circle(mask, (150, 200), 9, 0, -1)
        cv2.rectangle(mask, (5, 5), (30, 40), 255, -1)
        out = masks.clean(mask, 1.6)
        self.assertGreater(out[200, 150], 250)
        self.assertEqual(out[20, 15], 0)


if __name__ == "__main__":
    unittest.main()

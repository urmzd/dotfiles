"""Offline regression checks for interrupted writes and incomplete sources."""

import contextlib
import io
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))
import executable_changelogs as cl  # noqa: E402


class ChangelogTests(unittest.TestCase):
    def test_interrupted_write(self):
        with tempfile.TemporaryDirectory() as tmp:
            ledger = Path(tmp) / "entries.jsonl"
            with patch.multiple(cl, DATA_DIR=Path(tmp), LEDGER=ledger):
                cl.record([{"source": "a", "id": "1"}])
                with ledger.open("ab") as stream:
                    stream.write(b'{"title":"\xe2')
                cl.record([{"source": "a", "id": "2"}])
                self.assertEqual(cl.ledger_keys(), {("a", "1"), ("a", "2")})

    def test_coverage(self):
        for rows, code, warning in [
            ([], 1, "unavailable"),
            ([{"date": ""}], 1, "unavailable"),
            ([{"date": "2026-12-15", "source": "a", "id": "1"}], 0, "incomplete"),
        ]:
            errors = io.StringIO()
            with (
                self.subTest(rows=rows),
                patch.object(cl, "load_sources", return_value=[{"id": "a", "kind": "feed"}]),
                patch.dict(cl.FETCHERS, feed=lambda _: rows),
                patch.object(sys, "argv", ["cl", "--all", "--since", "2026-12-01"]),
                patch.object(cl, "print_entries"),
                contextlib.redirect_stderr(errors),
            ):
                self.assertEqual(cl.main(), code)
                self.assertIn(warning, errors.getvalue())

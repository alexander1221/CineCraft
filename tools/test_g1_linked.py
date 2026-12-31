"""Public synthetic tests. No private G1 data and no real admission."""
import copy
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

import check_g1_linked as gate


class Linked(unittest.TestCase):
    def test_main_entry(self):
        tool = Path(__file__).with_name("check_g1.py")
        for flag in ("--evidence-only", "--current"):
            cmd = [sys.executable, "-B", str(tool), "--linked", "missing-input", flag]
            if flag == "--current":
                cmd.append("missing-registry")
            result = subprocess.run(cmd, capture_output=True, text=True)
            self.assertEqual(result.returncode, 1, result.stderr)
            self.assertIn("BLOCKED", result.stderr)

    def test_external_registry(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)/"evidence"
            root.mkdir()
            with self.assertRaisesRegex(ValueError, "external registry"):
                gate.check_admission(root, root/"current.json")

    def test_matrix(self):
        rows = [{"ID": name, "FR/SC": " ".join(gate.FR), "Задачи": " ".join(gate.TASKS)}
                for name in gate.GROUPS]
        gate.matrix(rows)
        for bad in (rows[:-1], rows + rows[:1], rows[:-1] + rows[:1],
                    rows[:-1] + [dict(rows[-1], ID="replacement")],
                    [dict(r, **{"FR/SC": "001"}) for r in rows]):
            with self.assertRaises(ValueError):
                gate.matrix(bad)

    def test_chronology(self):
        a = dict(received_utc="2026-12-31T01:21:54Z", verified_utc="2026-12-31T01:22:02Z")
        b = dict(received_utc="2026-12-31T01:25:49Z", verified_utc="2026-12-31T01:26:25Z")
        times = [a, b, "2026-12-31T01:26:26Z", "2026-12-31T01:34:06.784945+00:00",
                 "2026-12-31T01:35:03Z"]
        gate.chronology(*times)
        for i, bad in [(0, dict(a, verified_utc=times[2])),
                       (1, dict(b, verified_utc=a["verified_utc"])),
                       (2, b["verified_utc"]), (3, times[2]), (3, times[4]),
                       (4, times[2]), (4, "2027-01-01T00:00:00Z")]:
            with self.subTest(i=i, value=bad), self.assertRaises(ValueError):
                gate.chronology(*times[:i], bad, *times[i+1:])

    def test_delta(self):
        old = {"REPORT.md": "a", "SHA256SUMS": "b", "result": "c"}
        new = dict(old, **{"REPORT.md": "d", "SHA256SUMS": "e"})
        gate.delta(old, new)
        for wrong in (old, dict(new, result="d"), dict(new, extra="x"),
                      {"REPORT.md": "d", "SHA256SUMS": "e"}):
            with self.assertRaises(ValueError):
                gate.delta(old, wrong)

    def test_rows(self):
        original, revised, detail = [], [], []
        for n in range(1, 10247):
            key = gate.FIX if n == 4 else f"test/{n}"
            status = "FAIL" if n == 4 else "PASS"
            ref = f"detail.jsonl#L{n}"
            original.append(dict(id=key, status=status, evidence=ref))
            revised.append(dict(id=key, status="PASS",
                                evidence="review.md#L3" if n == 4 else "../audit/"+ref))
            detail.append(dict(id=key, status=status))
        gate.rows(original, revised, detail)
        for bad in (revised[:-1], revised[1:] + revised[1:2],
                    revised[:-1]+[dict(revised[-1], id="alien")],
                    revised[:-1]+[dict(revised[-1], status="FAIL")],
                    revised[:-1]+[dict(revised[-1], evidence="../audit/detail.jsonl#L1")]):
            with self.assertRaises(ValueError):
                gate.rows(original, bad, detail)
        original[3]["status"] = "PASS"
        with self.assertRaises(ValueError):
            gate.rows(original, revised, detail)

    def test_admission(self):
        # Use a fictitious trust anchor, even for the positive case.
        now = gate.utc("2026-12-31T11:00:00Z")
        with patch.object(gate, "INVENTORY", "a"*64):
            r = dict(gate.binding(), approved_by="fixture", approved_utc="2026-12-31T10:41:00Z",
                     signature="fixture", decision_id="test", G1_6="PASS")
            pin = dict(gate.binding(), active=True, decision_id="test", admission_sha256="b"*64)
            gate.decision(pin, r, "b"*64, now)
            for bad in [dict(pin, active=False), dict(pin, active=1),
                        dict(pin, revoked_utc="2026-12-31T10:52:00Z"),
                        dict(pin, decision_id="old"), dict(pin, admission_sha256="c"*64),
                        dict(pin, inventory_sha256="c"*64)]:
                with self.assertRaises(ValueError):
                    gate.decision(bad, r, "b"*64, now)
            for key, value in [("signature", ""), ("approved_by", None), ("G1_6", "NOT_RUN"),
                               ("tasks", ["T003"]), ("fr_sc", ["001"]), ("original", "old"),
                               ("approved_utc", "2026-12-31T01:26:26Z"),
                               ("approved_utc", "2027-01-01T10:00:00Z")]:
                bad = copy.deepcopy(r)
                bad[key] = value
                with self.subTest(field=key), self.assertRaises(ValueError):
                    gate.decision(pin, bad, "b"*64, now)


if __name__ == "__main__":
    unittest.main()

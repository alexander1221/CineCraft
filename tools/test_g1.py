"""Synthetic gate tests only. Never issue an admission."""
import json
import tempfile
import unittest
from pathlib import Path

from check_g1 import check, digest, read


class Gate(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.current = self.root / "current.json"
        r = read(Path(__file__).resolve().parents[1] / "docs/g1/admission.json")
        self.r = r
        r.update(attempt="test", normative_sha="1"*40, methodology_sha="2"*40,
                 input_revision="test-v1", scope=["test-task"], isolation_required="test",
                 stages=dict.fromkeys(r["stages"], "PASS"), approved_by="owner",
                 approved_utc="2026-01-02T00:00:00Z", signature="test-only",
                 disclosed_utc="2026-01-01T12:00:00Z", probes=["p", "q"])
        for name in r["hashes"]:
            (self.root / name).write_bytes(name.encode())
        report = dict(attempt="test", rows=[dict(id=k, status="PASS", evidence="ref")
                                            for k in r["probes"]])
        (self.root / "comparison.json").write_text(json.dumps(report))
        for role in "AB":
            receipt = dict(attempt="test", role=role, commit=role.lower()*40,
                           received_utc="2026-01-01T00:00:00Z", signed_by="custodian",
                           package_sha256=digest(self.root / (role+".zip")),
                           manifest_sha256=digest(self.root / "manifest.json"))
            (self.root / f"receipt-{role}.json").write_text(json.dumps(receipt))
        for name in r["hashes"]:
            r["hashes"][name] = digest(self.root / name)
        self.pin = {key: r[key] for key in ("attempt", "normative_sha", "methodology_sha",
                                            "input_revision", "scope", "isolation_required", "hashes")}
        self.pin.update(active=True, required_ids=["p", "q"])

    def run_check(self):
        path = self.root / "admission.json"
        path.write_text(json.dumps(self.r))
        self.pin["admission_sha256"] = digest(path)
        self.current.write_text(json.dumps(self.pin))
        check(self.current, self.root)

    def test_complete(self):
        self.run_check()

    def test_incomplete(self):
        for key, value in (("probes", ["p"]), ("probes", ["p", "q", "q"]),
                           ("input_revision", "old"), ("open_discrepancies", ["p"]),
                           ("signature", ""), ("approved_by", None),
                           ("disclosed_utc", "2025-01-01T00:00:00Z"), ("stages", {})):
            with self.subTest(key=key, value=value):
                original = self.r[key]
                self.r[key] = value
                with self.assertRaises(ValueError):
                    self.run_check()
                self.r[key] = original

    def test_no_b(self):
        (self.root / "receipt-B.json").unlink()
        with self.assertRaises(FileNotFoundError):
            self.run_check()

    def test_hash(self):
        (self.root / "A.zip").write_bytes(b"changed")
        with self.assertRaises(ValueError):
            self.run_check()

    def test_linked_attempts_require_separate_checker(self):
        for suffix in ("SA1", "SA2"):
            self.pin["attempt"] = self.r["attempt"] = "SPEC-003-G1-R2-" + suffix
            with self.assertRaisesRegex(ValueError, "linked delivery"):
                self.run_check()

    def test_revoked(self):
        self.pin["active"] = False
        with self.assertRaises(ValueError):
            self.run_check()


if __name__ == "__main__":
    unittest.main()

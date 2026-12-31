"""Check private G1 evidence against an independently authenticated owner record."""
import argparse
import hashlib
import json
import re
import sys
from datetime import datetime
from pathlib import Path


def require(condition, label):
    if not condition:
        raise ValueError(label)


def digest(path):
    h = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            h.update(chunk)
    return h.hexdigest()


def read(path):
    def unique(pairs):
        require(len(pairs) == len(dict(pairs)), "duplicate JSON key")
        return dict(pairs)
    return json.loads(path.read_bytes(), object_pairs_hook=unique)


def filled(value):
    return isinstance(value, str) and bool(value.strip())


def ids(items):
    require(isinstance(items, list) and items and all(map(filled, items)), "empty list")
    require(len(items) == len(set(items)), "duplicate ID")
    return set(items)


def utc(value):
    return datetime.strptime(value, "%Y-%m-%dT%H:%M:%SZ")


def check(current, root):
    pin = read(current)
    require(pin["active"] is True, "inactive")
    require(pin["attempt"] not in ("SPEC-003-G1-R2-SA1", "SPEC-003-G1-R2-SA2"),
            "linked delivery requires check_g1_linked.py")
    record = root / "admission.json"
    require(digest(record) == pin["admission_sha256"], "admission hash")
    r = read(record)
    for key in ("attempt", "normative_sha", "methodology_sha", "input_revision",
                "scope", "isolation_required", "hashes"):
        require(r[key] == pin[key], key)
    for key in ("normative_sha", "methodology_sha"):
        require(re.fullmatch("[0-9a-f]{40}", r[key]), key)
    for key in ("attempt", "input_revision", "isolation_required", "signature", "approved_by"):
        require(filled(r[key]), key)
    ids(r["scope"])
    require(ids(r["probes"]) == ids(pin["required_ids"]), "coverage")
    require(r["open_discrepancies"] == [], "discrepancies")
    require(r["stages"] == {f"G1.{i}": "PASS" for i in range(1, 7)}, "stages")
    files = r["hashes"]
    required = read(Path(__file__).resolve().parents[1] / "docs/g1/admission.json")["hashes"]
    require(set(files) == set(required), "file set")
    for name in required:
        path = root / name
        require(not path.is_symlink() and path.stat().st_size and digest(path) == files[name], name)
    comparison = read(root / "comparison.json")
    require(comparison["attempt"] == r["attempt"], "comparison attempt")
    rows = comparison["rows"]
    require(ids([row["id"] for row in rows]) == set(r["probes"]), "comparison coverage")
    for row in rows:
        require(row["status"] == "PASS" and filled(row["evidence"]), row["id"])
    require(files["A.zip"] != files["B.zip"], "same delivery")
    disclosure = utc(r["disclosed_utc"])
    require(disclosure <= utc(r["approved_utc"]), "decision date")
    commits = set()
    for role in "AB":
        receipt = read(root / f"receipt-{role}.json")
        require(receipt["role"] == role and receipt["attempt"] == r["attempt"], role)
        require(filled(receipt["signed_by"]) and utc(receipt["received_utc"]) < disclosure, role)
        require(receipt["manifest_sha256"] == files["manifest.json"], role)
        require(receipt["package_sha256"] == files[role + ".zip"], role)
        require(re.fullmatch("[0-9a-f]{40}", receipt["commit"]), role)
        commits.add(receipt["commit"])
    require(len(commits) == 2, "same commit")


if __name__ == "__main__":
    if sys.argv[1:2] == ["--linked"]:
        from check_g1_linked import main
        sys.exit(main(sys.argv[2:]))
    parser = argparse.ArgumentParser(
        description=__doc__,
        epilog="For SPEC-003 SA1 + SA2 use check_g1.py --linked --help.",
    )
    parser.add_argument("current", type=Path)
    parser.add_argument("root", type=Path)
    args = parser.parse_args()
    try:
        check(args.current, args.root)
    except (OSError, KeyError, TypeError, ValueError) as error:
        parser.exit(1, f"BLOCKED: {error}\n")
    print("Complete record only. Verify signature, independence and correctness separately.")

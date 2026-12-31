"""Private SPEC-003 SA1 + SA2 checks. Read only. No execution of evidence."""
import argparse
import csv
import hashlib
import json
import zipfile
from collections import Counter
from datetime import datetime, timezone
from pathlib import Path

from check_g1 import digest, filled, ids, read, require, utc

SA1 = "SPEC-003-G1-R2-SA1"
SA2 = "SPEC-003-G1-R2-SA2"
FIX = "AUDIT/A-group-count"
# SHA256 of the original owner's SHA256SUMS, not a hash supplied by the caller.
INVENTORY = "24a1bae2604581aacc57ccddb9d3c891ff173c33ef7b3ecae89de3367242bdc4"
GROUPS = set("OPT SENSOR RASTER DEPTH POSE EDGE NUM MOVE SELECT HISTORY LEGACY "
             "TOKEN LOOK FORMAT STATE BYTES ERROR".split())
FR = {f"{i:03}" for i in range(1, 10)}
TASKS = {f"T{i:03}" for i in range(3, 10)}
AUDIT_TIME = utc("2026-12-31T01:32:17Z")
REVIEW_END = utc("2026-12-31T10:40:08Z")


def binding():
    return dict(original=SA1, amendment=SA2, inventory_sha256=INVENTORY,
                fr_sc=sorted(FR), tasks=sorted(TASKS))


def inventory(root):
    listing = root / "SHA256SUMS"
    require(not listing.is_symlink() and digest(listing) == INVENTORY, "wrong delivery")
    files = {}
    for line in listing.read_text(encoding="utf-8").splitlines():
        expected, name = line.split("  ", 1)
        path = root / name
        require(not path.is_symlink() and path.resolve() == path and path.is_file()
                and digest(path) == expected, "changed file: " + name)
        files[name] = expected
    require(len(files) == 43, "inventory")
    return files


def matrix(records):
    require(ids([r["ID"] for r in records]) == GROUPS, "matrix groups")
    for field, expected in (("FR/SC", FR), ("Задачи", TASKS)):
        require(all(filled(r[field]) for r in records), field)
        require({s for r in records for s in r[field].split()} == expected, field)


def chronology(a, b, disclosed, created, corrected):
    # The correction manifest uses ISO UTC with fractional seconds.
    created = datetime.strptime(created, "%Y-%m-%dT%H:%M:%S.%f+00:00")
    require(utc(a["received_utc"]) <= utc(a["verified_utc"]) <
            utc(b["received_utc"]) <= utc(b["verified_utc"]) <
            utc(disclosed) < AUDIT_TIME < created < utc(corrected) < REVIEW_END,
            "receipt, disclosure, audit or correction chronology")


def delta(original, corrected):
    require(original.keys() == corrected.keys(), "changed package membership")
    changes = {name for name in original if original[name] != corrected[name]}
    require(changes == {"REPORT.md", "SHA256SUMS"}, "non-editorial change")


def rows(old, new, detail):
    require(len(old) == len(new) == len(detail) == 10246, "comparison count")
    require(FIX in ids([r["id"] for r in old]), "missing correction")
    for i, (a, b, proof) in enumerate(zip(old, new, detail), 1):
        key = a["id"]
        ref = f"detail.jsonl#L{i}"
        require(key == b["id"] == proof["id"], "comparison identity")
        require(a["status"] == proof["status"] == ("FAIL" if key == FIX else "PASS"),
                "historical status")
        require(b["status"] == "PASS", "unresolved comparison")
        require(a["evidence"] == ref and b["evidence"] ==
                ("review.md#L3" if key == FIX else "../audit/" + ref), "evidence link")


def sha(data):
    return hashlib.sha256(data).hexdigest()


def package(path, receipt, files, role):
    with zipfile.ZipFile(path) as z:
        require(z.comment.decode() == receipt["commit"], "commit")
        require(len(z.namelist()) == len(set(z.namelist())), "duplicate member")
        contents = {n: sha(z.read(n)) for n in z.namelist() if not n.endswith("/")}
        require(contents["SHA256SUMS"] == receipt["inventory_sha256"], "inner inventory")
        lines = z.read("SHA256SUMS").decode().splitlines()
        require(len(lines) == len(contents)-1 and
                {s[66:].removeprefix("./"): s[:64] for s in lines} ==
                {n: h for n, h in contents.items() if n != "SHA256SUMS"}, "member hashes")
        for name in ("manifest.json", "inputs.zip"):
            require(contents["supplied/"+name] == files[name], "blind input changed")
        plan, log = (("plan.json", "events") if role == "A" else ("registry.json", "answers"))
        keys = ids([json.loads(line)["id"] for line in z.open("results/"+log+".jsonl")])
        require(keys == set(json.loads(z.read(plan))), "registry mismatch")
        return contents, keys


def verify(root):
    root = root.resolve()
    files = inventory(root)
    m, patch = read(root/"manifest.json"), read(root/"manifest-SA2.json")
    disclosure = read(root/"disclosure.json")
    require(m["attempt"] == patch["supersedes"] == SA1 and patch["attempt"] == SA2,
            "wrong attempts")
    require(patch["disclosure"] == disclosure and disclosure["granted_to"] == "B", "disclosure")
    require(m["files"] == patch["files"] and
            m["zip_sha256"] == patch["zip_sha256"] == files["inputs.zip"], "inputs")
    with zipfile.ZipFile(root/"inputs.zip") as z:
        require(len(z.namelist()) == 3, "input count")
        for name, h in m["files"].items():
            require(sha(z.read(name)) == h == digest(Path(__file__).resolve().parents[1]/name),
                    "stale normative input: "+name)
    with (root/"matrix.csv").open(encoding="utf-8-sig", newline="") as stream:
        matrix(list(csv.DictReader(stream)))
    a, b, correction = [read(root/f"receipt-{n}.json") for n in ("A", "B", "correction")]
    chronology(a, b, disclosure["utc"], patch["created_utc"], correction["received_utc"])
    plans = {}
    packages = {}
    for name, role, r in (("A", "A", a), ("B", "B", b), ("A-corrected", "A", correction)):
        revised = name == "A-corrected"
        require(r["attempt"] == (SA2 if revised else SA1) and r["role"] == role
                and filled(r["signed_by"]), "receipt identity")
        require(r["manifest_sha256"] == files["manifest-SA2.json" if revised else "manifest.json"]
                and r["package_sha256"] == files[name+".zip"], "receipt binding")
        if not revised:
            require(disclosure["receipt_sha256"][role] == files[f"receipt-{role}.json"]
                    and disclosure["packages"][role] == r["package_sha256"]
                    and files[f"keeper/{role}.bundle"] == r["bundle_sha256"], "blind evidence")
        packages[name], plans[name] = package(root/(name+".zip"), r, files, role)
    delta(packages["A"], packages["A-corrected"])
    old, new = read(root/"audit/comparison.json"), read(root/"amendment/comparison.json")
    require(old["attempt"] == SA1 and new["attempt"] == SA2 and
            [r["id"] for r in old["open_discrepancies"]] == [FIX]
            and new["open_discrepancies"] == [], "discrepancies")
    with (root/"audit/detail.jsonl").open(encoding="utf-8") as stream:
        detail = [json.loads(line) for line in stream]
    rows(old["rows"], new["rows"], detail)
    require((root/"amendment/review.md").read_text(encoding="utf-8").splitlines()[2]
            .startswith(FIX+" — PASS"), "correction proof")
    counts = Counter(d["id"].split("/")[0] for d in detail)
    require(counts == {"A": 9074, "B": 1151, "MUT": 17, "AUDIT": 4}, "row categories")
    observations = [d for d in detail if d["id"].startswith(("A/", "B/"))]
    for role in "AB":
        require({d[role] for d in observations} == plans[role], "unmapped observations")
        require({key.split("/")[0] for key in plans[role]} == GROUPS, "registry groups")
    return counts


def decision(pin, admission, actual_hash, now):
    require(pin["active"] is True and pin.get("revoked_utc") is None, "inactive or revoked")
    require(pin["admission_sha256"] == actual_hash, "wrong admission hash")
    for key, value in binding().items():
        require(admission[key] == pin[key] == value, key)
    require(filled(pin["decision_id"]) and pin["decision_id"] == admission["decision_id"],
            "stale decision")
    require(admission["G1_6"] == "PASS" and filled(admission["approved_by"])
            and filled(admission["signature"]), "missing G1.6 decision or signature")
    require(REVIEW_END < utc(admission["approved_utc"]) <= now,
            "approval chronology")


def check_admission(root, current):
    require(root.resolve() not in current.resolve().parents, "external registry required")
    record = root/"admission.json"
    require(not record.is_symlink(), "admission link")
    decision(read(current), read(record), digest(record),
             datetime.now(timezone.utc).replace(tzinfo=None))


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--evidence-only", action="store_true")
    mode.add_argument("--current", type=Path, help="independently authenticated owner registry")
    args = parser.parse_args(argv)
    try:
        verify(args.root)
        print("Evidence complete: 17 groups, 10246 comparison IDs. SA1 FAIL preserved.")
        if args.evidence_only:
            print("Evidence only. G1.6 NOT CHECKED. No authorization.")
        else:
            check_admission(args.root, args.current)
            print("Complete decision record. Verify authority and signature externally.")
    except (OSError, KeyError, TypeError, ValueError, IndexError, zipfile.BadZipFile) as error:
        parser.exit(1, f"BLOCKED: {error}\n")


if __name__ == "__main__":
    main()

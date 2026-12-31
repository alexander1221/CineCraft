"""Private regression tests for the owner archive. Never mutate the source."""
import argparse
import json
from pathlib import Path
import tempfile
import zipfile

from check_g1 import digest, require
from check_g1_linked import verify

ARCHIVE = "b4df6c5d47f3bb8d661b758846cdef2167fee23615209361e906042fcf14324f"


def exercise(archive):
    require(digest(archive) == ARCHIVE, "wrong owner ZIP")
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        with zipfile.ZipFile(archive) as z:
            z.extractall(root)
        verify(root)
        print("Original verified")
        changes = {
            "A.zip": None,
            "B.zip": None,
            "A-corrected.zip": None,
            "inputs.zip": None,
            "manifest-SA2.json": None,
            "receipt-correction.json": ("attempt", "SPEC-003-G1-R2-SA1"),
            "receipt-A.json": ("commit", "0"*40),
            "receipt-B.json": ("verified_utc", "2026-12-31T01:26:27Z"),
            "disclosure.json": ("utc", "2026-12-31T01:26:25Z"),
            "matrix.csv": None,
            "audit/detail.jsonl": None,
            "audit/comparison.json": ("open_discrepancies", []),
            "amendment/comparison.json": ("rows", []),
            "keeper/A.bundle": None,
            "SHA256SUMS": None,
        }
        for name, change in changes.items():
            path = root/name
            original = path.read_bytes()
            if change:
                data = json.loads(original)
                data[change[0]] = change[1]
                changed = json.dumps(data).encode()
            else:
                changed = original[:-1]
            path.write_bytes(changed)
            try:
                verify(root)
            except ValueError as error:
                print("Rejected", name, str(error))
            else:
                raise RuntimeError("tampering accepted: " + name)
            finally:
                path.write_bytes(original)
        verify(root)
        print(len(changes), "tamper cases rejected, restored copy verified")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path)
    exercise(parser.parse_args().archive)

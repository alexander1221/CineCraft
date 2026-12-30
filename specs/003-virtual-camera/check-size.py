"""Measure existing v2 save and count proposed v3 JSON bytes. No v3 application."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile

if not __debug__:
    raise SystemExit("Run without -O")
cli = Path(sys.argv[1]).resolve()
limit = 2**20
pose = dict(translation_m=[0, 0, -2.5], rotation_xyzw=[0, 0, 0, 1], scale=1)
camera = dict(id="A", position_m=[0, 0, 0], sensor_mm=[36, 20.25], focal_mm=18)


def compact(value):
    return json.dumps(value, ensure_ascii=False, separators=(",", ":")).encode()


def sample(name, version):
    node = dict(kind="cube", id=name, parent_id=None, side_m=1, transform=pose)
    if version == 2:
        return compact(dict(version=2, camera=camera, nodes=[node]))
    moved = dict(camera, position_m=[1, 0, 0], rotation_xyzw=[0, 0, 0, 1],
                 recording_mm=[36, 20.25])
    return compact(dict(version=3, cameras=[moved], frame_ratio=[16, 9], nodes=[node]))


with tempfile.TemporaryDirectory() as root:
    for size in [limit, limit + 1]:
        prefix = 'я"\\'
        name = prefix + "x" * (size - len(sample(prefix, 3)))
        old, proposed = sample(name, 2), sample(name, 3)
        assert len(proposed) == size and len(old) < limit
        (Path(root) / "in.cinecraft").write_bytes(old)
        out = str(size) + ".cinecraft"
        lines = [dict(op=op, args=dict(file=file))
                 for op, file in [("open", "in.cinecraft"), ("save", out)]]
        run = subprocess.run([cli, "--root", root, "--scene-core"],
                             input=b"".join(compact(x) + b"\n" for x in lines),
                             stdout=subprocess.PIPE, check=True)
        assert all("result" in json.loads(x) for x in run.stdout.splitlines())
        saved = (Path(root) / out).read_bytes()
        assert saved == old
        print("v2 actual", len(saved), "v3 design", len(proposed), "growth", size-len(saved))

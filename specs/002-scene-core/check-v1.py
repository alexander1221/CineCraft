"""G13. Сравнение исполняемых файлов по stdio без импорта CineCraft."""
import argparse
import json
import math
from pathlib import Path
import subprocess
import tempfile


def call(binary, root, commands, extended=False):
    mcp = binary.stem == "cinecraft-mcp"
    argv = [binary, "--root", root]
    if extended:
        argv.append("--scene-core")
    requests = []
    if mcp:
        params = dict(protocolVersion="2025-03-26", capabilities={},
                      clientInfo=dict(name="g13", version="1"))
        requests = [dict(jsonrpc="2.0", id=0, method="initialize", params=params),
                    dict(jsonrpc="2.0", method="notifications/initialized")]
    for i, (op, args) in enumerate(commands, 1):
        if mcp:
            requests.append(dict(jsonrpc="2.0", id=i, method="tools/call",
                                 params=dict(name=op, arguments=args)))
        else:
            requests.append(dict(op=op, args=args))
    data = "".join(json.dumps(r) + "\n" for r in requests).encode()
    p = subprocess.run(argv, input=data, stdout=subprocess.PIPE, timeout=30)
    replies = list(map(json.loads, p.stdout.splitlines()))
    if mcp:
        assert replies.pop(0)["result"]["protocolVersion"] == "2025-03-26"
        for i, reply in enumerate(replies):
            assert reply["id"] == i + 1
            r = reply["result"]
            key = "error" if r["isError"] else "result"
            replies[i] = {key: json.loads(r["content"][0]["text"])}
    assert len(replies) == len(commands)
    assert p.returncode == (0 if mcp else int(any("error" in r for r in replies)))
    return replies


def fixture(limit):
    doc = dict(version=1, camera=dict(id="é", position_m=[0, 0, 0],
               sensor_mm=[36, 20.25], focal_mm=18),
               cube=dict(id="e\u0301", center_m=[0, 0, -2.5], side_m=1))

    def encode():
        return json.dumps(doc, ensure_ascii=False, separators=(",", ":")).encode()

    if limit:
        doc["cube"]["id"] += "x" * (65536 - len(encode()))
    else:
        doc["camera"]["position_m"][0] = -0.0
        doc["camera"]["focal_mm"] = 18.000000000000004
    data = encode()
    doc["camera"]["position_m"][0] = 0
    return data, doc


def check(old, binary, extended, legacy):
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        src = root / "in.cinecraft"
        load = ("open", dict(file=src.name))
        for raw, code, field in [
            (b'{"version":4294967295}', "unsupported_version", "version"),
            (b'{"version":1,"version":2}', "validation", "version"),
            (fixture(True)[0] + b" ", "validation", "file"),
        ]:
            src.write_bytes(raw)
            error = call(binary, root, [load], extended)[0]["error"]
            assert (error["code"], error["field"]) == (code, field)
        if not extended:
            src.write_bytes(b'{"version":2}')
            error = call(binary, root, [load])[0]["error"]
            assert (error["code"], error["field"]) == ("unsupported_version", "version")
        for limit in (False, True):
            raw, expected = fixture(limit)
            src.write_bytes(raw)
            dst = root / f"copy{int(limit)}.cinecraft"
            result = call(binary, root, [load, ("inspect", {}),
                          ("save", dict(file=dst.name))], extended)
            assert result[0]["result"] == expected
            view = result[1]["result"]
            assert view["scene"] == expected and view["center_px"] == [320, 180]
            for key in ("can_undo", "can_redo"):
                if extended:
                    assert view[key] is False
                else:
                    assert key not in view
            assert src.read_bytes() == raw
            saved = json.loads(dst.read_bytes())
            assert saved == expected
            assert math.copysign(1, saved["camera"]["position_m"][0]) == 1
            size = dst.stat().st_size
            back = call(old, root, [("open", dict(file=dst.name))])[0]
            print(binary.name, "extended", extended, len(raw), "->", size)
            if legacy and limit:
                assert size == 65552 and back["error"]["field"] == "file"
                print("v0.1: copy exceeds read limit")
            else:
                assert size <= 65536 and back["result"] == expected
            if not legacy and not limit:
                old_copy = "legacy.cinecraft"
                call(old, root, [load, ("save", dict(file=old_copy))])
                opened = call(binary, root, [("open", dict(file=old_copy))], extended)
                assert opened[0]["result"] == expected
            if not legacy and limit:
                edit = ("set_focal", dict(focal_mm=18.000000000000004))
                _, failed, after = call(binary, root, [load, edit, ("inspect", {})], extended)
                assert failed["error"]["code"] == "validation"
                assert failed["error"]["field"] == "scene"
                assert after["result"] == view
            if extended:
                migrate(old, binary, root, load, expected)
                assert src.read_bytes() == raw


def migrate(old, binary, root, load, doc):
    name = "v2-" + str(doc["camera"]["focal_mm"]) + ".cinecraft"
    save = ("save", dict(file=name))
    results = call(binary, root, [load, ("add_group", dict(id="A", parent_id=None)),
                   save, ("undo", {}), ("inspect", {}), ("redo", {})], True)
    project = json.loads((root / name).read_bytes())
    assert (root / name).stat().st_size <= 1048576
    assert project == results[1]["result"] == results[5]["result"]
    assert project["version"] == 2 and project["camera"] == doc["camera"]
    cube, = [n for n in project["nodes"] if n["kind"] == "cube"]
    assert cube["id"] == doc["cube"]["id"] and cube["parent_id"] is None
    assert cube["side_m"] == 1 and cube["transform"] == dict(
        translation_m=[0, 0, -2.5], rotation_xyzw=[0, 0, 0, 1], scale=1)
    assert results[3]["result"] == doc and results[4]["result"]["can_redo"] is True
    reopen = ("open", dict(file=name))
    move = ("reparent", dict(id=cube["id"], parent_id="A", mode="keep_local"))
    opened, moved = call(binary, root, [reopen, move], True)
    assert opened["result"] == project
    child, = [n for n in moved["result"]["nodes"] if n["kind"] == "cube"]
    assert child["id"] == cube["id"] and child["parent_id"] == "A"
    error = call(old, root, [reopen])[0]["error"]
    assert error["code"] == ("validation" if (root / name).stat().st_size > 65536
                             else "unsupported_version")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("accepted", type=Path)
    parser.add_argument("--candidate", type=Path)
    parser.add_argument("--legacy-only", action="store_true",
                        help="Сравнить только обычный профиль до подключения T008")
    args = parser.parse_args()
    for name in ("cinecraft-cli", "cinecraft-mcp"):
        old = args.accepted / name
        check(old, old, False, True)
        if args.candidate:
            for profile in ((False,) if args.legacy_only else (False, True)):
                check(old, args.candidate / name, profile, False)

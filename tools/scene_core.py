"""SPEC-002. Прогон quickstart в обоих направлениях через CLI и MCP SDK."""
import asyncio
import json
from pathlib import Path
import tempfile

from PIL import Image
from acceptance import offline, session


def commands():
    text = Path("specs/002-scene-core/quickstart.md").read_text(encoding="utf-8")
    return [[json.loads(line) for line in block.split("~~~", 1)[0].splitlines() if line]
            for block in text.split("~~~json")[1:]]


def masks(root):
    # Полосы M4 и M5 заданы отдельно от трассировки лучей.
    black = bytes(640 * 3)
    def row(left, right):
        return bytes(left*3) + b"\xff"*((right-left)*3) + bytes((640-right)*3)

    base = black*100 + row(240, 400)*160 + black*100
    shift = black*80 + row(280, 440)*160 + black*120
    union = black*80 + row(280, 440)*20 + row(240, 440)*140 + row(240, 400)*20 + black*100
    for name, pixels in [("shift", shift), ("base", base), ("again", base),
                         ("union", union), ("single", base), ("restored", union)]:
        with Image.open(root / (name + ".png")) as image:
            assert (image.format, image.mode, image.size) == ("PNG", "RGB", (640, 360))
            assert image.tobytes() == pixels, name


async def scenario(root, writer, reader):
    root.mkdir()
    logs = []
    for steps, kind, failure in zip(commands(), [writer, reader, writer],
                                    [None, (3, "state", "op"), (8, "validation", "id")],
                                    strict=True):
        rows = []
        async with session(kind, root, int(failure is not None), scene_core=True) as call:
            for i, step in enumerate(steps):
                reply = await call(step["op"], **step["args"])
                if failure and i == failure[0]:
                    error = reply["error"]
                    assert (error["code"], error["field"]) == failure[1:]
                else:
                    assert "result" in reply, reply
                rows.append(reply)
        logs.append(rows)
    (root / "responses.json").write_text(json.dumps(logs, indent=2), encoding="utf-8")
    first, restart, pair = logs
    for row, center in zip([first[4], first[7], first[11], restart[1]],
                           [[352, 164], [320, 180], [352, 164], [320, 180]], strict=True):
        world = {n["id"]: n for n in row["result"]["world"]}
        assert world["cube-1"]["center_px"] == center
    opened = restart[1]["result"]
    assert opened["can_undo"] is False and opened["can_redo"] is False
    saved = json.loads((root / "План 1.cinecraft").read_bytes())
    assert saved == first[7]["result"]["scene"] == restart[0]["result"] == opened["scene"]
    assert {n["id"]: n["parent_id"] for n in saved["nodes"]} == {"A": None, "cube-1": "A"}
    for key in ("scene", "world"):
        assert pair[6]["result"][key] == pair[14]["result"][key]
    assert pair[14]["result"]["can_redo"] is True
    masks(root)
    return logs


async def main():
    directory = Path(tempfile.mkdtemp(dir="target", prefix="scene-core-")).resolve()
    print(directory, flush=True)
    cli = await scenario(directory / "Планы CLI", "cli", "mcp")
    mcp = await scenario(directory / "Планы MCP", "mcp", "cli")
    assert cli == mcp
    print("PASS CLI ↔ MCP, 64 calls, 12 RGB masks, IPv4/IPv6 EPERM")


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("assertions required")
    offline()
    asyncio.run(main())

"""SPEC-001, Linux. Run from repository root with the test-only dependencies."""
import asyncio
import ctypes as c
import errno
import json
from pathlib import Path
import socket
import subprocess
import tempfile
from contextlib import asynccontextmanager

from mcp import ClientSession, StdioServerParameters
from mcp.client.stdio import stdio_client
from PIL import Image

BIN = Path("target/debug").resolve()
PROJECT = "take.cinecraft"
TOOLS = {"create", "inspect", "render", "set_focal", "save", "open"}


def offline():
    # Inherited across exec. asyncio uses a local socketpair for wakeups.
    lib = c.CDLL("libseccomp.so.2")
    lib.seccomp_init.restype = c.c_void_p
    ctx = c.c_void_p(lib.seccomp_init(0x7FFF0000))  # SCMP_ACT_ALLOW
    if not ctx:
        raise RuntimeError("seccomp_init")
    try:
        for name in (b"socket", b"connect", b"io_uring_setup"):
            nr = lib.seccomp_syscall_resolve_name(name)
            if nr < 0 or lib.seccomp_rule_add(ctx, 0x50000 | errno.EPERM, nr, 0):
                raise RuntimeError(name)
        if lib.seccomp_attr_set(ctx, 4, 1) or lib.seccomp_load(ctx):  # TSYNC
            raise RuntimeError("seccomp_load")
    finally:
        lib.seccomp_release(ctx)
    for family in (socket.AF_INET, socket.AF_INET6):
        try:
            socket.socket(family).close()
        except PermissionError as error:
            assert error.errno == errno.EPERM
        else:
            raise RuntimeError("network available")


@asynccontextmanager
async def session(kind, root, expected_exit, *, scene_core=False):
    cmd = str(BIN / f"cinecraft-{kind}")
    args = ["--root", str(root)]
    expected = TOOLS
    if scene_core:
        args.append("--scene-core")
        expected = TOOLS | {"add_group", "add_cube", "remove_node", "set_local",
                            "reparent", "undo", "redo"}
    if kind == "cli":
        with subprocess.Popen([cmd, *args], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                              encoding="utf-8") as process:
            async def call(op, **args):
                print(json.dumps(dict(op=op, args=args)), file=process.stdin, flush=True)
                return json.loads(process.stdout.readline())

            yield call
            process.stdin.close()
            assert process.wait(timeout=10) == expected_exit
        return

    params = StdioServerParameters(command=cmd, args=args)
    async with stdio_client(params) as streams, ClientSession(*streams) as client:
        assert (await client.initialize()).protocolVersion == "2025-03-26"
        tools = (await client.list_tools()).tools
        assert len(tools) == len(expected) and {t.name for t in tools} == expected

        async def invoke(op, **args):
            reply = await client.call_tool(op, args)
            assert len(reply.content) == 1
            return {"error" if reply.isError else "result": json.loads(reply.content[0].text)}

        yield invoke


def mask(path):
    with Image.open(path) as image:
        assert (image.format, image.mode, image.size) == ("PNG", "RGB", (640, 360))
        black = bytes(640 * 3)
        middle = bytes(240 * 3) + b"\xff" * (160 * 3) + bytes(240 * 3)
        assert image.tobytes() == black * 100 + middle * 160 + black * 100, path


async def scenario(kind, base):
    log = []
    project = base / "Мои планы" / PROJECT
    for stage, status in [("US1", 0), ("Мои планы", 1), ("Мои планы", 0)]:
        reopen = stage != "US1" and status == 0
        root = base / stage
        if not reopen:
            root.mkdir()
        async with session(kind, root, status) as call:
            async def result(op, **args):
                row = await call(op, **args)
                log.append([op, row])
                return row["result"]

            scene = await result("open", file=PROJECT) if reopen else await result("create")
            if reopen:
                assert scene == saved
            camera, cube = scene["camera"], scene["cube"]
            assert camera["id"] and cube["id"] and camera["id"] != cube["id"]
            assert scene == {
                "version": 1,
                "camera": dict(id=camera["id"], position_m=[0, 0, 0],
                               sensor_mm=[36, 20.25], focal_mm=18),
                "cube": dict(id=cube["id"], center_m=[0, 0, -2.5], side_m=1),
            }
            view = await result("inspect")
            assert view["scene"] == scene and view["center_px"] == [320, 180]
            assert abs(view["horizontal_fov_deg"] - 90) <= 6e-14
            name = "again.png" if reopen else "first.png"
            assert await result("render", file=name) == dict(file=name, width=640, height=360)
            mask(root / name)
            if status:
                assert await result("save", file=PROJECT) == {"file": PROJECT}
                before = project.read_bytes()
                saved = json.loads(before)
                assert saved == scene
                error = await call("set_focal", focal_mm=0)
                log.append(["set_focal", error])
                assert error["error"]["code"] == "validation"
                assert error["error"]["field"] == "focal_mm" and error["error"]["message"]
                assert await result("inspect") == view
                assert project.read_bytes() == before
    (base / "responses.json").write_text(json.dumps(log, indent=2), encoding="utf-8")
    # IDs must survive a restart, but may differ between independent projects.
    for _, row in log:
        value = row.get("result", {})
        scene = value.get("scene", value)
        if "camera" in scene:
            for role in ("camera", "cube"):
                scene[role]["id"] = role
    return log


async def main():
    directory = Path(tempfile.mkdtemp(dir="target", prefix="acceptance-")).resolve()
    print(directory, flush=True)
    logs = []
    for kind in ("cli", "mcp"):
        base = directory / kind
        base.mkdir()
        logs.append(await scenario(kind, base))
    assert logs[0] == logs[1]
    print("PASS SC-001–006, 6 RGB masks, IPv4/IPv6 EPERM")


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("assertions required")
    offline()
    asyncio.run(main())

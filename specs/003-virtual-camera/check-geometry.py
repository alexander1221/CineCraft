"""Check SPEC-003 draft examples with exact similar triangles, without CineCraft."""

from fractions import Fraction as F


def project(point, pitch, focal):
    x, y, z = point
    if z >= 0:
        return None
    factor = F(focal) / pitch / -z
    return 320 + x * factor, 180 - y * factor


if not __debug__:
    raise SystemExit("Run without -O or PYTHONOPTIMIZE")

point = F(1, 4), F(1, 8), F(-5, 2)
for width, height, focal, expected, area in [
    (36, 24, 18, (352, 164), 25600),
    (36, 24, 36, (384, 148), 102400),
    (24, F(27, 2), 12, (352, 164), 25600),
    (48, 18, 32, (384, 148), 102400),
]:
    pitch = min(F(width, 640), F(height, 360))
    assert project(point, pitch, focal) == expected
    # Pixel centres on the near face, counted separately along both axes.
    half = focal / (4 * pitch)
    nx, ny = (sum(abs(F(2 * i + 1 - n, 2)) <= half for i in range(n)) for n in (640, 360))
    assert nx * ny == area

pitch = F(36, 640)
assert [project((F(-1, 2), 0, -d), pitch, 18)[0] for d in (F(5, 2), 5)] == [256, 288]
dx, dy, dz = F(-3, 2) - 1, F(9, 4) - 2, F(25, 8) - 3
assert (dy, dz, dx) == point
assert all(project((0, 0, z), pitch, 18) is None for z in (0, 1))
assert project((3, 0, F(-5, 2)), pitch, 18) == (704, 180)
# Pixel (639,179) intersects the interior at depth 11/4.
assert F(5, 2) < F(639, 2) * pitch * F(11, 4) / 18 < F(7, 2)
assert F(1, 2) * pitch * F(11, 4) / 18 < F(1, 2)
print("C1-C7 arithmetic PASS")

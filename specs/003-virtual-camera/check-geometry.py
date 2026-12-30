"""Check SPEC-003 draft examples with exact similar triangles, without CineCraft."""

import math
import sys
from decimal import Decimal as D, localcontext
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

# C8 and the two limits of each crop branch.

assert project(point, F(24, 640), 18) == (368, 156)
assert (480 // 2)**2 == 57600
for height in (math.nextafter(20.25, 0), 20.25, math.nextafter(20.25, math.inf)):
    assert (F(height) / 360 < F(36, 640)) == (height < 20.25)
assert min(F(1000, 640), F(1, 360)) * 640 == F(16, 9)


def angular_degrees(x):
    # Independent high precision check by a reduced alternating series.
    def atan(y):
        z = y / (1 + (1 + y*y).sqrt())
        return 2 * sum((-1)**k * z**(2*k+1) / (2*k+1) for k in range(120))
    with localcontext() as ctx:
        ctx.prec = 70
        pi = 16 * atan(D(1)/5) - 4 * atan(D(1)/239)
        return 360 * atan(D(x.numerator)/x.denominator) / pi


for focal in [320, 640, 480]:
    angles = [angular_degrees(F(a, focal)) for a in [320, 180]]
    print(focal, *(format(v, '.15f') for v in angles))
    for a, angle in zip([320, 180], angles):
        assert abs(D(math.degrees(2 * math.atan(a / focal))) - angle) < D('6e-14')

# C5/C9. For each column intersect the depth interval with the X slab.
# At the smallest such depth the symmetric interval along Y is widest.
def columns(offset, depth):
    heights = []
    for i in range(640):
        left = F(639 - 2*i, 640)
        if left <= 0:
            heights.append(0)
            continue
        lo = max(depth - F(1, 2), (offset - F(1, 2)) / left)
        hi = min(depth + F(1, 2), (offset + F(1, 2)) / left)
        heights.append(0 if lo > hi else 2 * min(180, int(160 / lo + F(1, 2))))
    return heights


for offset in (F(1, 2), F(3, 2)):
    near, far = [columns(offset, d) for d in (F(5, 2), F(5))]
    extra = sum(max(0, b-a) for a, b in zip(near, far))
    assert (extra > 0) == (offset == F(3, 2))
    print("offset", offset, "near", sum(near), "far only", extra, "union", sum(near)+extra)
assert [project((F(-3, 2), 0, -d), pitch, 18)[0] for d in (F(5, 2), 5)] == [128, 224]

# C10. Columns of the rational rotation for q = (1,2,2,4)/5.
axes = [(9, 20, -12), (-12, 15, 16), (20, 0, 15)]
for i, a in enumerate(axes):
    for j, b in enumerate(axes):
        assert sum(x*y for x,y in zip(a,b)) == (625 if i == j else 0)
world = tuple(sum(F(a[i], 25)*v for a,v in zip(axes, point)) for i in range(3))
print("C10 rotated point", *world)
assert tuple(sum(F(x, 25)*v for x,v in zip(a,world)) for a in axes) == point

# B-02 to B-04. Arithmetic counterexamples, no product under test.
c = -0.4677734375
tangent = (c + .5) / 5.5
assert tangent == 1.875 / 320
assert (math.nextafter(c, -math.inf)+.5)/5.5 < tangent < (math.nextafter(c, math.inf)+.5)/5.5
assert (c + .5) / (5.5/320) < 1.875
tiny = 2.0**-1074
assert 640*.028125/36 == .5 and .5*tiny/tiny == 0
assert F(320) + F(1, 2)*F(tiny)/F(tiny) == F(641, 2)
assert math.isinf(2.0**1016 * 1024) and F(2**1016)*1024/1024 == 2**1016
assert F(320)/F(tiny) > F(sys.float_info.max)

# R1, isolating dimension, area and ratio.
assert 4096 * 2048 == 8388608 < 4096 * 2049
assert 4097 * 1 < 8388608
assert F(32,18) == F(16,9) != F(178,100)
assert F(641,359) != F(16,9)
u, v = project(point, pitch/2, 18)
assert (u + 320, v + 180) == (2*352, 2*164)
print("C1-C10 selected arithmetic, B-02-B-04, R1 PASS")

# B-12. Preserve the two rounding points even when the first exponent is too large.
old_f = 2.0**1014
assert math.isfinite(640 * old_f) and math.isinf(1280 * old_f)
control = (640 * old_f) / 36
extra = math.ldexp((1280 * math.ldexp(old_f, -3)) / 36, 3)
assert control == float(F(640 * 2**1014, 36))
assert extra == float(F(1280 * 2**1014, 36)) == 2 * control
assert control > sys.float_info.max / 8192
assert 5.5 / control > 0 and 0 < 1 / extra < 1 / control
# Independent unbounded-exponent reference for the first rounding.
for f in [2.0**1012, math.nextafter(old_f, 0), old_f, math.nextafter(old_f, math.inf)]:
    for width in range(656, 4097, 16):
        if width * (width * 9 // 16) > 8388608:
            break
        product = width * F(f)
        step = 1 << (product.numerator.bit_length() - 53)
        rounded = round(product / step) * step
        assert math.ldexp((width * math.ldexp(f, -3)) / 36, 3) == float(F(rounded, 36))
print("B-12 arithmetic PASS", control.hex(), extra.hex())

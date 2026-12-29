"""Независимые матрицы M7. На входе строки cargo run --example m7."""
import sys
from decimal import Decimal as D, getcontext

getcontext().prec = 60


def matrix(values):
    a, b, c, x, y, z, w, s = map(D, values)
    k = 2*s / (x*x+y*y+z*z+w*w)
    return ((s-k*(y*y+z*z), k*(x*y-z*w), k*(x*z+y*w), a),
            (k*(x*y+z*w), s-k*(x*x+z*z), k*(y*z-x*w), b),
            (k*(x*z-y*w), k*(y*z+x*w), s-k*(x*x+y*y), c),
            (0, 0, 0, 1))


def mul(a, b):
    return tuple(tuple(sum(x*y for x, y in zip(row, col))
                       for col in zip(*b)) for row in a)


def probes(matrices):
    return tuple(row[3] + offset for m in matrices for row in m[:3]
                 for offset in (0, *row[:3]))


def distance(a, b):
    return max(abs(x-y) for x, y in zip(a, b, strict=True))


identity = matrix([0, 0, 0, 0, 0, 0, 1, 1])
children = [matrix([x, 0, 0, 0, 0, 0, 1, 1]) for x in (-9, 9)]
for case, scales in enumerate([(1/1024,)*2, (1, 1), (1024, 1024), (2, 0.5)]):
    parents = []
    for side, scale in enumerate(scales):
        m = identity
        for i in range(14):
            q = [0, 0, 0, 0.8]
            q[(14*side+i) % 3 if case == 3 else 2] = -0.6 if side else 0.6
            t = [9999, -9999, 0] if not i and not case else [0]*3
            m = mul(m, matrix([*t, *q, scale if not i else 1]))
        parents.append(m)
    peak = drift = error = D(0)
    for step in range(1002):
        c, n, *data = next(sys.stdin).split()
        assert (int(c), int(n), len(data)) == (case, step, 32)
        local, *world = [matrix(map(float, data[i:i+8])) for i in range(0, 32, 8)]
        group = mul(identity if step == 1001 else parents[step % 2], local)
        current = probes([group, *(mul(group, child) for child in children)])
        if not step:
            initial = previous = current
        delta = distance(previous, current)
        total = distance(initial, current)
        reported = distance(current, probes(world))
        print(case, step, delta, total, reported)
        peak, drift, error = max(peak, delta), max(drift, total), max(error, reported)
        previous = current
    print(case, f'step={peak:.6E} drift={drift:.6E} world={error:.6E}', file=sys.stderr)
    assert peak <= D('1e-9') and error <= D('1e-9')
assert not sys.stdin.read()

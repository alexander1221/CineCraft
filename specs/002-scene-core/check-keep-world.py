"""M7. Численный опыт в плоскости XY, без зависимостей от CineCraft."""
from decimal import Decimal as D, getcontext
from math import sqrt

getcontext().prec = 60


def unit(q):
    return q / sqrt(q.real**2 + q.imag**2)


def chain(scale, side):
    # Комплексное w + iz задаёт кватернион (0,0,z,w).
    for i in range(14):
        yield (complex(9999, -9999) if i == 0 and scale < 1 else 0j,
               complex(0.8, 0.6 * side), scale if i == 0 else 1.0)


def compose(a, b):
    t, q, s = a
    u, r, k = b
    return t + s * (q * q * u), unit(q * unit(r)), s * k


def parent(nodes):
    result = (0j, 1 + 0j, 1.0)
    for node in nodes:
        result = compose(result, node)
    return result


def relative(world, other):
    t, q, s = world
    u, r, k = other
    inv = r.conjugate()
    rotation = unit(inv * q)
    if rotation.real < 0 or (rotation.real == 0 and rotation.imag < 0):
        rotation = -rotation
    return inv * inv * (t - u) / k, rotation + 0j, s / k


def matrix(node):
    # Матрица из исходных f64, без вычисления половинных углов и корня.
    t, q, s = node
    w, z = D(q.real), D(q.imag)
    f = D(s) / (w*w + z*z)
    a, b = f * (w*w - z*z), f * 2 * w * z
    return ((a, -b, D(t.real)), (b, a, D(t.imag)), (0, 0, 1))


def multiply(a, b):
    return tuple(tuple(sum(x*y for x, y in zip(row, col))
                       for col in zip(*b)) for row in a)


def probes(m):
    for row in m[:2]:
        yield row[2]
        yield row[2] + row[0]
        yield row[2] + row[1]


def distance(a, b):
    return max(abs(x-y) for x, y in zip(a, b, strict=True))


def experiment(scale):
    paths = [list(chain(scale, side)) for side in (1, -1)]
    parents = list(map(parent, paths))
    refs = []
    for path in paths:
        m = matrix((0j, 1+0j, 1.0))
        for node in path:
            m = multiply(m, matrix(node))
        refs.append(m)
    children = [(complex(x, 0), 1+0j, 1.0) for x in (-9, 9)]

    def sample(i, local):
        group = multiply(refs[i], matrix(local))
        return tuple(v for m in [group] + [multiply(group, matrix(c)) for c in children]
                     for v in probes(m))

    local = (0.25+0.125j, 0.8+0.6j, 1.0)
    initial = previous = sample(0, local)
    step = drift = D(0)
    for n in range(1000):
        i = n % 2
        local = relative(compose(parents[i], local), parents[1-i])
        assert max(abs(local[0].real), abs(local[0].imag)) <= 10000
        assert local[2] == 1 and abs(abs(local[1])**2 - 1) <= 2**-40
        current = sample(1-i, local)
        step = max(step, distance(previous, current))
        drift = max(drift, distance(initial, current))
        previous = current
    print(f'{scale}: step={step:.6E}, drift={drift:.6E}')
    assert step <= D('1e-9')


for factor in (1/1024, 1.0, 1024.0):
    experiment(factor)

# Два противоположных предела переноса, оси параллельны.
for side in (-1, 1):
    a = (side * 10000 + 0j, 1+0j, 1.0)
    b = (-a[0], 1+0j, 1.0)
    origin = compose(a, b)
    assert origin[0] == 0 and relative(origin, b) == a
    assert relative(a, b)[0] == side * 20000
    assert matrix((0j, 0.8+0.6j, 1.0)) == matrix((0j, -0.8-0.6j, 1.0))
print("Translation limits and opposite rotations PASS")

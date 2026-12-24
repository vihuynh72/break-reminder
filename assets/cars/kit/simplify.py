"""Fewer triangles for the same shape: the edge whose loss changes the surface least goes first, again
and again (quadric error metrics, Garland and Heckbert 1997). Blender's own decimation does not know
where one color ends and the next begins; this one holds on to those lines as it does to open edges,
and no two parts drift apart, for they share their points.

    blender -b -P assets/cars/kit/simplify.py      runs its check
"""
import heapq
import math

BORDER = 6.0       # how much more a color's edge counts than the surface beside it


def _plane(nx, ny, nz, d, w):
    return (w * nx * nx, w * nx * ny, w * nx * nz, w * nx * d, w * ny * ny, w * ny * nz, w * ny * d, w * nz * nz,
            w * nz * d, w * d * d)


def _add(p, q):
    return (p[0] + q[0], p[1] + q[1], p[2] + q[2], p[3] + q[3], p[4] + q[4], p[5] + q[5], p[6] + q[6], p[7] + q[7],
            p[8] + q[8], p[9] + q[9])


def _error(q, x, y, z):
    return (q[0] * x * x + 2 * q[1] * x * y + 2 * q[2] * x * z + 2 * q[3] * x + q[4] * y * y + 2 * q[5] * y * z
            + 2 * q[6] * y + q[7] * z * z + 2 * q[8] * z + q[9])


def _best(q):
    """The point where the error is least, or None where the surface is too flat to say."""
    a, b, c, d, e, f, g, h, i, _ = q
    m0, m1, m2 = e * h - f * f, c * f - b * h, b * f - c * e
    det = a * m0 + b * m1 + c * m2
    if abs(det) < 1e-6 * (a + e + h) ** 3 or det == 0:
        return None
    return (-(d * m0 + g * m1 + i * m2) / det, -(d * m1 + g * (a * h - c * c) + i * (b * c - a * f)) / det,
            -(d * m2 + g * (b * c - a * f) + i * (a * e - b * b)) / det)


def _cross(p, q, r):
    ux, uy, uz, vx, vy, vz = q[0] - p[0], q[1] - p[1], q[2] - p[2], r[0] - p[0], r[1] - p[1], r[2] - p[2]
    return uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx


def simplify(points, faces, tags, targets, weight=lambda face: 1.0):
    """The mesh at each of `targets`, triangles, in turn: a list of (points, faces, tags).

    points: (x, y, z) tuples; faces: triples of them by number; tags: what each face is, where they
    differ is a border. `weight(face number)` is how much that face matters."""
    P, F = list(points), [tuple(f) for f in faces]
    around = [set() for _ in P]
    Q = [(0.0,) * 10] * len(P)
    edges = {}
    normals = []
    for k, (a, b, c) in enumerate(F):
        nx, ny, nz = _cross(P[a], P[b], P[c])
        long = math.sqrt(nx * nx + ny * ny + nz * nz)
        if long < 1e-14 or len({a, b, c}) < 3:
            F[k] = None
            normals.append(None)
            continue
        n = (nx / long, ny / long, nz / long)
        normals.append(n)
        q = _plane(*n, -(n[0] * P[a][0] + n[1] * P[a][1] + n[2] * P[a][2]), long / 2 * weight(k))
        for v in (a, b, c):
            around[v].add(k)
            Q[v] = _add(Q[v], q)
        for e in ((a, b), (b, c), (c, a)):
            edges.setdefault((min(e), max(e)), []).append(k)
    # The lines to keep: open edges and borders, each held by a plane standing on the surface along it.
    line = [set() for _ in P]
    for (a, b), at in edges.items():
        if len(at) == 2 and tags[at[0]] == tags[at[1]]:
            continue
        line[a].add(b)
        line[b].add(a)
        dx, dy, dz = (P[b][i] - P[a][i] for i in range(3))
        for k in at:
            n = normals[k]
            mx, my, mz = dy * n[2] - dz * n[1], dz * n[0] - dx * n[2], dx * n[1] - dy * n[0]
            long = math.sqrt(mx * mx + my * my + mz * mz)
            if long < 1e-12:
                continue
            m = (mx / long, my / long, mz / long)
            q = _plane(*m, -(m[0] * P[a][0] + m[1] * P[a][1] + m[2] * P[a][2]), long * long * BORDER * weight(k))
            Q[a], Q[b] = _add(Q[a], q), _add(Q[b], q)
    stamp = [0] * len(P)
    heap = []

    def offer(a, b):
        """Puts the edge in line with what its loss would cost and where its one point would lie, the
        best place first and others in case that one would turn a triangle over."""
        la, lb = line[a], line[b]
        along = b in la
        q = _add(Q[a], Q[b])
        pa, pb = P[a], P[b]
        span = (pa[0] - pb[0]) ** 2 + (pa[1] - pb[1]) ** 2 + (pa[2] - pb[2]) ** 2
        lost = 0.0
        middle = tuple((x + y) / 2 for x, y in zip(pa, pb))
        places = [pa, pb, middle]
        ca, cb = len(la) != 2, len(lb) != 2          # corners, where lines meet or end
        if (along and ca and cb) or (la and lb and not along):
            # Two lines are pinched together, or a patch of color goes: a line as long as the edge
            # moves by as much.
            lost = BORDER * span * span * max(weight(k) for k in around[a] & around[b])
        elif ca != cb if along else la or lb:
            places = [pa if (ca if along else la) else pb]
        else:
            best = _best(q)
            if best and sum((x - y) ** 2 for x, y in zip(best, middle)) <= 4 * span:
                places.append(best)
        costs = sorted((max(0.0, _error(q, *p)) + lost + 1e-10 * span, p) for p in places)
        heapq.heappush(heap, (costs[0][0], a, b, stamp[a], stamp[b], costs))

    def offer_all():
        for a, b in sorted({(min(e), max(e)) for f in F if f for e in ((f[0], f[1]), (f[1], f[2]), (f[2], f[0]))}):
            offer(a, b)
    offer_all()
    count = before = sum(f is not None for f in F)
    out = []
    for target in targets:
        while count > target:
            if not heap:
                # Edges refused before may do now that all round them has changed.
                if count == before:
                    break
                before = count
                offer_all()
            _, a, b, sa, sb, costs = heapq.heappop(heap)
            if sa != stamp[a] or sb != stamp[b]:
                continue
            to = costs[0][1]
            shared = around[a] & around[b]
            near_a = {v for k in around[a] for v in F[k]}
            near_b = {v for k in around[b] for v in F[k]}
            if not shared or len(near_a & near_b) - 2 != len(shared):
                continue                              # the surface would fold onto itself
            turned = False
            for v in (a, b):
                for k in around[v] - shared:
                    n = _cross(*(to if u == v else P[u] for u in F[k]))
                    long = math.sqrt(n[0] * n[0] + n[1] * n[1] + n[2] * n[2])
                    o = normals[k]
                    if long < 1e-12 or n[0] * o[0] + n[1] * o[1] + n[2] * o[2] < 0.35 * long:
                        turned = True
                        break
                if turned:
                    break
            if turned:
                if len(costs) > 1:
                    heapq.heappush(heap, (costs[1][0], a, b, sa, sb, costs[1:]))
                continue
            for k in shared:
                for v in F[k]:
                    around[v].discard(k)
                F[k] = None
            count -= len(shared)
            for k in around[b]:
                F[k] = tuple(a if v == b else v for v in F[k])
                around[a].add(k)
            around[b] = set()
            P[a] = to
            Q[a] = _add(Q[a], Q[b])
            for v in line[b]:
                line[v].discard(b)
                if v != a:
                    line[v].add(a)
                    line[a].add(v)
            line[b] = set()
            line[a].discard(a)
            stamp[b] += 1
            stamp[a] += 1
            for k in around[a]:
                n = _cross(*(P[v] for v in F[k]))
                long = math.sqrt(n[0] * n[0] + n[1] * n[1] + n[2] * n[2])
                normals[k] = (n[0] / long, n[1] / long, n[2] / long)
            for v in sorted({v for k in around[a] for v in F[k]} - {a}):
                offer(a, v)
        used, points_, faces_, tags_ = {}, [], [], []
        for k, f in enumerate(F):
            if f is None:
                continue
            for v in f:
                if v not in used:
                    used[v] = len(points_)
                    points_.append(P[v])
            faces_.append(tuple(used[v] for v in f))
            tags_.append(tags[k])
        out.append((points_, faces_, tags_))
    return out


def _check():
    """A ball of two colors loses nine tenths of its triangles, and neither its size, nor its skin's
    closure, nor the line between the colors."""
    n, m = 64, 32
    points = [(0.0, 0.0, 1.0)]
    for i in range(1, m):
        t = math.pi * i / m
        points += [(math.sin(t) * math.cos(2 * math.pi * j / n), math.sin(t) * math.sin(2 * math.pi * j / n), math.cos(t))
                   for j in range(n)]
    points.append((0.0, 0.0, -1.0))
    at = lambda i, j: 1 + (i - 1) * n + j % n         # noqa: E731
    faces = [(0, at(1, j), at(1, j + 1)) for j in range(n)] + [(len(points) - 1, at(m - 1, j + 1), at(m - 1, j)) for j in range(n)]
    for i in range(1, m - 1):
        for j in range(n):
            faces += [(at(i, j), at(i + 1, j), at(i + 1, j + 1)), (at(i, j), at(i + 1, j + 1), at(i, j + 1))]
    ball = faces
    tags = ["up" if sum(points[v][2] for v in f) > 0 else "down" for f in faces]
    (p, f, t), (p2, f2, _) = simplify(points, faces, tags, (400, 120))
    assert 380 <= len(f) <= 400 and 100 <= len(f2) <= 120, (len(f), len(f2))
    for pts, fs in ((p, f), (p2, f2)):
        ends = {}
        for a, b, c in fs:
            for e in ((a, b), (b, c), (c, a)):
                ends[e] = ends.get(e, 0) + 1
        assert all(k == 1 and ends.get((b, a)) == 1 for (a, b), k in ends.items()), "the skin has a hole or a fold"
    volume = sum(sum(x * y for x, y in zip(p[a], _cross((0, 0, 0), p[b], p[c]))) for a, b, c in f) / 6
    assert abs(volume / (4 / 3 * math.pi) - 1) < 0.03, volume
    line = {v for k, face in enumerate(f) for v in face if t[k] == "up"} & {v for k, face in enumerate(f) for v in face if t[k] == "down"}
    assert len(line) >= 8 and all(abs(p[v][2]) < 0.02 for v in line), [p[v] for v in line]
    # A thin blade beside a box of the same size: neither gets stuck and leaves the other to pay.
    loop = [(math.cos(2 * math.pi * k / 40), 0.03 * math.sin(2 * math.pi * k / 40)) for k in range(40)]
    points = [(x / 10, y, z) for y in range(41) for x, z in loop]
    faces = [t for y in range(40) for k in range(40)
             for a, b, c, d in [(y * 40 + k, y * 40 + (k + 1) % 40, y * 40 + 40 + (k + 1) % 40, y * 40 + 40 + k)]
             for t in ((a, b, c), (a, c, d))]
    few = simplify(points, faces, [0] * len(faces), (150,))[0][1]
    assert len(few) <= 150, len(few)
    print("simplify holds: ball of", len(ball), "triangles in", len(f), "and", len(f2), f"volume {volume / (4 / 3 * math.pi):.3f};",
          "blade of", len(faces), "in", len(few))


if __name__ == "__main__":
    _check()

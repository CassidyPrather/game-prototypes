"""The outside of the ship: an anglerfish somebody welded together, wrapped round the same rooms.

`python3 vessel.py` takes the hull off `assets/submarine/ship.*` and puts this one on. The inside
(`sub.py`, `export.py`) is not touched, so nothing the rules care about can move. No Blender needed:

    pip install numpy scipy scikit-image fast-simplification

Everything is a signed distance or a polygon. A vertex carries a room, and glass in a room is lit
while that room's lamp is, so the portholes and the eyes (weapons) tell on them. The lure has no
room: it is lit when somebody has lit it, at the lever in weapons, which this makes too, and it is
a chunk of its own, because it can be bitten off.
"""
import json, math, os, sys
import numpy as np
from scipy.interpolate import PchipInterpolator
from skimage.measure import marching_cubes
import fast_simplification

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'assets', 'submarine')
CY = 4.5
V = lambda *a: np.array(a, np.float64)

# ---------------------------------------------------------------- the body, as a section at every x
XS = [-4.4, -3.4, -1.6, 0.0, 2.6, 5.0, 10.0, 15.0, 18.0, 21.0, 23.0, 24.4, 25.3]
half = PchipInterpolator(XS, [.22, .55, 1.75, 3.25, 4.55, 5.30, 5.55, 5.60, 5.25, 4.40, 3.45, 2.35, .25])
top = PchipInterpolator(XS, [3.2, 3.5, 4.9, 6.10, 6.45, 6.60, 7.05, 7.35, 7.15, 6.35, 5.30, 4.25, 3.0])
bot = PchipInterpolator(XS, [2.4, 1.9, .5, -.75, -1.05, -1.15, -1.45, -1.80, -1.95, -1.75, -1.25, -.45, .9])
full = PchipInterpolator(XS, [2.0, 2.2, 2.8, 3.6, 3.6, 3.6, 3.4, 3.3, 3.1, 2.9, 2.6, 2.4, 2.2])


def body(P, grow=0.):
    x = np.clip(P[..., 0], XS[0], XS[-1])
    w, t, b, n = np.maximum(half(x) + grow, .05), top(x) + grow, bot(x) - grow, full(x)
    t = np.maximum(t, b + .1)
    a = np.abs(P[..., 1] - CY) / w
    c = np.abs(P[..., 2] - (t + b) / 2) / ((t - b) / 2)
    r = (a ** n + c ** n) ** (1 / n)
    d = (r - 1) * np.minimum(w, (t - b) / 2)
    return np.maximum(d, np.maximum(XS[0] - P[..., 0], P[..., 0] - XS[-1] - grow))


def smin(a, b, k):
    h = np.clip(.5 + .5 * (b - a) / k, 0, 1)
    return b * (1 - h) + a * h - k * h * (1 - h)


def smax(a, b, k): return -smin(-a, -b, k)


def ell(P, c, r):
    q = P - V(*c); r = V(*r)
    k0 = np.sqrt(((q / r) ** 2).sum(-1)); k1 = np.sqrt(((q / (r * r)) ** 2).sum(-1)) + 1e-9
    return k0 * (k0 - 1) / k1


def cone(P, a, b, ra, rb):
    a, b = V(*a), V(*b); ab = b - a
    t = np.clip(((P - a) @ ab) / (ab @ ab), 0, 1)
    return np.sqrt(((P - (a + t[..., None] * ab)) ** 2).sum(-1)) - (ra + (rb - ra) * t)


# ---- the mouth: a sulk, running up from behind the cheeks to a jaw that sticks out in front
lip = PchipInterpolator([16.6, 18.5, 21.0, 23.5, 27.0], [-.10, .42, 1.12, 1.62, 1.85])
gape = PchipInterpolator([16.6, 17.4, 19.5, 22.0, 24.5, 27.0], [.02, .20, .46, .70, .86, .90])


def chin(P):
    d = ell(P, (21.8, CY, -.55), (4.15, 3.85, 1.75))
    return smin(d, ell(P, (24.1, CY, .10), (1.95, 2.55, 1.25)), .5)


def hull(P):
    d = body(P)
    # a brow that hangs over the eyes, and cheeks under them
    for s in (1, -1):
        d = smin(d, ell(P, (19.3, CY + s * 3.2, 5.75), (2.5, 1.55, .80)), .45)
        d = smin(d, ell(P, (17.4, CY + s * 3.95, 1.55), (2.1, 1.60, 1.1)), .8)
    d = smin(d, chin(P), .35)
    x = np.clip(P[..., 0], 16.6, 27)
    m = np.abs(P[..., 2] - lip(x)) - gape(x)
    inner = body(P, -.85)
    inner = np.minimum(inner, np.maximum(P[..., 0] - 22.2, body(P, -.3)))
    cut = np.maximum(np.maximum(m, 16.6 - P[..., 0]), -inner)
    return smax(d, -cut, .10)


# ---------------------------------------------------------------- pieces, each a soup of triangles
KEYS = None
OUT = []  # (positions n*3, normals n*3, key, room) with n = 3 * triangles


def put(v, n, f, key, room=''):
    OUT.append((np.asarray(v, 'f4')[f].reshape(-1, 3), np.asarray(n, 'f4')[f].reshape(-1, 3), key, room))


def flat(v, f, key, room=''):
    v = np.asarray(v, float); t = v[np.asarray(f)]
    n = np.cross(t[:, 1] - t[:, 0], t[:, 2] - t[:, 0]); n /= np.linalg.norm(n, axis=1, keepdims=True) + 1e-12
    OUT.append((t.reshape(-1, 3).astype('f4'), np.repeat(n, 3, 0).astype('f4'), key, room))


def sdf(fn, lo, hi, res, faces, key, room='', split=None, crease=None):
    lo, hi = V(*lo), V(*hi); n = np.ceil((hi - lo) / res).astype(int) + 1
    ax = [lo[i] + np.arange(n[i]) * res for i in range(3)]
    P = np.stack(np.meshgrid(*ax, indexing='ij'), -1); d = fn(P)
    d = np.pad(d, 1, constant_values=1.)
    v, f, _, _ = marching_cubes(d, 0, spacing=(res,) * 3); v = v + lo - res; f = f[:, ::-1]
    if len(f) > faces: v, f = fast_simplification.simplify(v.astype('f4'), f.astype('i4'), 1 - faces / len(f), agg=3)
    e = res * .5; g = np.stack([fn(v + V(*(e * (i == k) for k in range(3)))) - fn(v - V(*(e * (i == k) for k in range(3)))) for i in range(3)], -1)
    g /= np.linalg.norm(g, axis=1, keepdims=True) + 1e-12
    t = v[f]; fn_ = np.cross(t[:, 1] - t[:, 0], t[:, 2] - t[:, 0]); bad = (fn_ * g[f].mean(1)).sum(-1) < 0
    f[bad] = f[bad][:, ::-1]
    if split is None: put(v, g, f, key, room)
    else:
        for k, m in split(v[f].mean(1), g[f].mean(1)).items():
            if m.any(): put(v, g, f[m], k, room)


def tube(pts, r, key, room='', n=8, closed=False, r2=None):
    P = np.array(pts, float); m = len(P); rad = np.linspace(r, r if r2 is None else r2, m)
    T = np.roll(P, -1, 0) - np.roll(P, 1, 0) if closed else np.gradient(P, axis=0)
    T /= np.linalg.norm(T, axis=1, keepdims=True); up = V(.123, .456, .881); vs = []; ns = []
    side = np.cross(T[0], up); side /= np.linalg.norm(side)
    for p, t, q in zip(P, T, rad):
        side = side - t * (side @ t); side /= np.linalg.norm(side); o = np.cross(t, side)
        for k in range(n):
            a = 2 * math.pi * k / n; d = side * math.cos(a) + o * math.sin(a); vs.append(p + d * q); ns.append(d)
    f = []
    for i in range(m if closed else m - 1):
        j = (i + 1) % m
        for k in range(n):
            a, b, c, d = i * n + k, i * n + (k + 1) % n, j * n + (k + 1) % n, j * n + k; f += [(a, b, c), (a, c, d)]
    f = np.array(f); t = np.array(vs)[f]; w = np.cross(t[:, 1] - t[:, 0], t[:, 2] - t[:, 0])
    if (w * np.array(ns)[f].mean(1)).sum() < 0: f = f[:, ::-1]
    put(vs, ns, f, key, room)
    if not closed:
        for c, t, q in ((P[0], -T[0], rad[0]), (P[-1], T[-1], rad[-1])):
            if q > .05: disc(c, t, q, key, room, n)


def frame(n):
    n = V(*n) / np.linalg.norm(n); a = np.cross(n, V(0, 0, 1) if abs(n[2]) < .9 else V(0, 1, 0)); a /= np.linalg.norm(a); return n, a, np.cross(n, a)


def disc(c, n, r, key, room='', k=20, sx=1., sy=1.):
    n, a, b = frame(n); v = [V(*c)] + [V(*c) + a * r * sx * math.cos(t) + b * r * sy * math.sin(t) for t in np.linspace(0, 2 * math.pi, k, endpoint=False)]
    f = np.array([(0, 1 + i, 1 + (i + 1) % k) for i in range(k)]); v = np.array(v); t = v[f[0]]
    if np.cross(t[1] - t[0], t[2] - t[0]) @ n < 0: f = f[:, ::-1]
    flat(v, f, key, room)


def ring(c, n, R, r, key, room='', k=28, m=8):
    n, a, b = frame(n); tube([V(*c) + (a * math.cos(t) + b * math.sin(t)) * R for t in np.linspace(0, 2 * math.pi, k, endpoint=False)], r, key, room, m, True)


def dome(c, n, r, key, room='', high=1., rows=7, k=20, cut=0., cap=90., where=None):
    """A bulge of radius r out along n. `cut` and `cap` are degrees from the pole."""
    n, a, b = frame(n); v = []; ns = []
    for i in range(rows + 1):
        t = math.radians(cut + (cap - cut) * i / rows)
        for j in range(k):
            p = 2 * math.pi * j / k; d = (a * math.cos(p) + b * math.sin(p)) * math.sin(t)
            v.append(V(*c) + d * r + n * math.cos(t) * r * high); q = d * high + n * math.cos(t); ns.append(q / np.linalg.norm(q))
    f = []
    for i in range(rows):
        for j in range(k):
            p, q, s, u = i * k + j, i * k + (j + 1) % k, (i + 1) * k + (j + 1) % k, (i + 1) * k + j; f += [(p, u, s), (p, s, q)]
    f = np.array(f); v = np.array(v); ns = np.array(ns); t = v[f]; w = np.cross(t[:, 1] - t[:, 0], t[:, 2] - t[:, 0]); bad = (w * ns[f].mean(1)).sum(-1) < 0; f[bad] = f[bad][:, ::-1]
    f = f[np.linalg.norm(w, axis=1) > 1e-9]
    if where is not None: f = f[where(v[f].mean(1))]
    put(v, ns, f, key, room)


def slab(poly, thick, key, at=lambda u, w, s: (u, CY + s, w), room=''):
    """A polygon given a thickness, placed by `at(u, w, side)`."""
    n = len(poly); A = [at(u, w, thick / 2) for u, w in poly]; B = [at(u, w, -thick / 2) for u, w in poly]
    tri = ears(poly); v = np.array(A + B, float); f = [(a, b, c) for a, b, c in tri] + [(a + n, c + n, b + n) for a, b, c in tri]
    t = v[list(tri[0])]; out = np.cross(t[1] - t[0], t[2] - t[0]) @ (v[0] - v[n])
    f += [q for i in range(n) for j in [(i + 1) % n] for q in ((i, i + n, j), (j, i + n, j + n))]
    f = np.array(f)
    if out < 0: f = f[:, ::-1]
    flat(v, f, key, room)


def ears(p):
    p = [tuple(q) for q in p]; ix = list(range(len(p))); area = sum(p[i][0] * p[(i + 1) % len(p)][1] - p[(i + 1) % len(p)][0] * p[i][1] for i in ix)
    if area < 0: ix.reverse()
    cr = lambda a, b, c: (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]); out = []
    while len(ix) > 3:
        for k in range(len(ix)):
            a, b, c = ix[k - 1], ix[k], ix[(k + 1) % len(ix)]
            if cr(p[a], p[b], p[c]) <= 1e-12: continue
            if any(cr(p[a], p[b], p[q]) >= 0 and cr(p[b], p[c], p[q]) >= 0 and cr(p[c], p[a], p[q]) >= 0 for q in ix if q not in (a, b, c)): continue
            out.append((a, b, c)); ix.pop(k); break
        else: break
    return out + [tuple(ix)]


# ---------------------------------------------------------------- where the hull is
def skin(x, z, s, off=0.):
    """The point of the side of the hull at this x and height, and which way it faces."""
    ys = np.linspace(0, 7.5, 1500); P = np.stack([np.full_like(ys, x), CY + s * ys, np.full_like(ys, z)], -1); d = SOLID(P)
    i = len(ys) - 1 - np.argmax((d < 0)[::-1]); p = P[i]; e = .02
    g = np.array([(SOLID(p + V(*(e * (i == k) for k in range(3)))) - SOLID(p - V(*(e * (i == k) for k in range(3))))) for i in range(3)]); g /= np.linalg.norm(g)
    return p + g * off, g


def solid_no_mouth(P):
    d = body(P)
    for s in (1, -1):
        d = smin(d, ell(P, (19.3, CY + s * 3.2, 5.75), (2.5, 1.55, .80)), .45)
        d = smin(d, ell(P, (17.4, CY + s * 3.95, 1.55), (2.1, 1.60, 1.1)), .8)
    return smin(d, chin(P), .35)


SOLID = solid_no_mouth


def section(x, grow=0., n=72, z0=None):
    """Once round the hull at this x."""
    w, t, b, e = half(x) + grow, top(x) + grow, bot(x) - grow, full(x); out = []
    for a in np.linspace(0, 2 * math.pi, n, endpoint=False):
        c, s = math.cos(a), math.sin(a); r = (abs(c / w) ** e + abs(s / ((t - b) / 2)) ** e) ** (-1 / e); out.append((x, CY + r * c, (t + b) / 2 + r * s))
    return out


# ---------------------------------------------------------------- rivets
def rivet(p, n, r=.085, key='brass'): dome(p, n, r, key, rows=2, k=6, high=.8)


def band(x, wide=.42, key='brass', rivets=22, proud=.07):
    """A strap round the hull."""
    n = 72; a = section(x - wide / 2, proud, n); b = section(x + wide / 2, proud, n); a0 = section(x - wide / 2, -.05, n); b0 = section(x + wide / 2, -.05, n)
    v = np.array(a0 + a + b + b0); f = []
    for i in range(3):
        for j in range(n): k = (j + 1) % n; p, q, s, u = i * n + j, i * n + k, (i + 1) * n + k, (i + 1) * n + j; f += [(p, q, s), (p, s, u)]
    f = np.array(f); t = v[f]; w = np.cross(t[:, 1] - t[:, 0], t[:, 2] - t[:, 0]); mid = t.mean(1) - V(x, CY, 2.6)
    if (w[2 * n:4 * n] * mid[2 * n:4 * n]).sum() < 0: f = f[:, ::-1]
    flat(v, f, key)
    ring_ = section(x, proud, 360); m = np.array(ring_); L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(m, axis=0), axis=1))]
    for q in np.linspace(0, L[-1], rivets, endpoint=False):
        p = m[np.searchsorted(L, q)]; d = p - V(x, CY, 2.6); d[0] = 0; rivet(p, d / np.linalg.norm(d))


def patch(x, z, s, w, h, turn=0., key='metal', bolts=True):
    """A plate somebody welded over a hole."""
    p, n = skin(x, z, s, .0); n_, a, b = frame(n); c, d = math.cos(turn), math.sin(turn); a, b = a * c + b * d, b * c - a * d
    grid = [(u, v) for v in np.linspace(-h / 2, h / 2, 5) for u in np.linspace(-w / 2, w / 2, 5)]; pts = []
    for u, v in grid:
        q = p + a * u + b * v; k, _ = skin(q[0], q[2], s, .07); pts.append(k)
    f = [t for i in range(4) for j in range(4) for t in ((i * 5 + j, i * 5 + j + 1, i * 5 + j + 6), (i * 5 + j, i * 5 + j + 6, i * 5 + j + 5))]
    f = np.array(f); t = np.array(pts)[f]; g = np.cross(t[0][1] - t[0][0], t[0][2] - t[0][0])
    if g @ n < 0: f = f[:, ::-1]
    put(pts, np.repeat(n[None], 25, 0), f, key)
    edge = [0, 1, 2, 3, 4, 9, 14, 19, 24, 23, 22, 21, 20, 15, 10, 5]; tube([pts[i] for i in edge], .035, 'cap', n=5, closed=True)
    if bolts:
        for i in (0, 2, 4, 14, 24, 22, 20, 10): rivet(pts[i] * .86 + np.mean(pts, 0) * .14 + n * .02, n, .07)


# ---------------------------------------------------------------- the pieces of a fish
def fin(root, tips, ribs, web=.86, thick=.10, rib=.13, place=None, scallop=.80, key='fin', bone='brass'):
    """Ribs fanning from points along `root` to `tips`, with skin between that sags."""
    place = place or (lambda u, w, s: (u, CY + s, w)); R = [np.array(r, float) for r in root]; T = [np.array(t, float) for t in tips]; edge = []
    for i, (r, t) in enumerate(zip(R, T)):
        edge.append(r + (t - r) * web)
        if i + 1 < len(T):
            m = (R[i] + R[i + 1]) / 2; q = (T[i] + T[i + 1]) / 2
            for k in (.25, .5, .75):
                sag = 1 - (1 - scallop) * math.sin(math.pi * k); a = R[i] + (R[i + 1] - R[i]) * k; b = T[i] + (T[i + 1] - T[i]) * k; edge.append(a + (b - a) * web * sag)
    slab(edge + R[::-1], thick, key, place)
    if ribs:
        for r, t in zip(R, T):
            pts = [place(*(r + (t - r) * k), 0) for k in np.linspace(0, 1, 5)]; tube(pts, rib, bone, n=7, r2=rib * .28)


def tooth(p, d, n, long, wide, bend=.0):
    """A long thin one. d is which way it grows, n is outwards."""
    d = V(*d) / np.linalg.norm(d); n = V(*n) / np.linalg.norm(n); pts = [V(*p) - d * long * .12 + (d * long * k * 1.12 + n * bend * math.sin(k * math.pi * .9)) for k in np.linspace(0, 1, 6)]
    m = len(pts); t = np.array(pts); r = wide * (1 - np.linspace(0, 1, m) ** 1.6) + .012; tube(t, 1, 'tooth', n=7) if False else None
    side = np.cross(d, n); vs = []; ns = []
    for q, w in zip(t, r):
        for k in range(8): a = 2 * math.pi * k / 8; o = side * math.cos(a) + n * math.sin(a) * .7; vs.append(q + o * w); ns.append(o)
    f = []
    for i in range(m - 1):
        for k in range(8): a, b, c, e = i * 8 + k, i * 8 + (k + 1) % 8, (i + 1) * 8 + (k + 1) % 8, (i + 1) * 8 + k; f += [(a, b, c), (a, c, e)]
    f = np.array(f); g = np.array(vs)[f]; w = np.cross(g[:, 1] - g[:, 0], g[:, 2] - g[:, 0])
    if (w * np.array(ns)[f].mean(1)).sum() < 0: f = f[:, ::-1]
    put(vs, ns, f, 'tooth')


def build():
    # the skin. Its belly is ruled in by the shader, by height, so that the line is clean.
    def split(c, n):
        gum = (SOLID(c) < -.13) & (c[:, 0] > 16.5); return {'dark': gum, 'hull': ~gum}
    sdf(hull, (-4.6, -1.6, -2.6), (26.6, 10.6, 8.2), .125, 15000, 'hull', split=split)

    # teeth, growing out of both lips, no two the same
    rng = np.random.default_rng(11)
    for up in (1, 0):
        xs = [17.7, 18.5, 19.35, 20.25, 21.2, 22.15, 23.05, 23.85] if up else [18.1, 18.95, 19.8, 20.75, 21.7, 22.65, 23.5]
        for s in (1, -1):
            for x in xs:
                z = float(lip(x) + (gape(x) if up else -gape(x))); p, n = skin(x, z, s, -.16)
                long = float(gape(x)) * (1.45 if up else 1.6) * rng.uniform(.72, 1.18); tooth(p, V(.10 * rng.normal(), -s * .06, -1 if up else 1), n, long, .13 + .20 * float(gape(x)), .10)
        for a in ((-.9, .0, .9) if up else (-1.25, -.42, .45, 1.3)):
            zz = float(lip(24.8) + (gape(24.8) if up else -gape(24.8))); xs_ = np.linspace(21, 27, 900); P = np.stack([xs_, np.full(900, CY + a), np.full(900, zz)], -1); i = 899 - np.argmax((SOLID(P) < 0)[::-1]); tooth(P[i] - V(.18, 0, 0), (.05, 0, -1 if up else 1), (1, 0, 0), 1.35 if up else 1.6 * (1 if abs(a) > 1 else .8), .27, .10)

    # eyes that go out with the lamp in the weapons room, under heavy lids
    for s in (1, -1):
        c, n = skin(20.15, 4.55, s, -.18); n = n + V(.42, 0, .02); n /= np.linalg.norm(n); c = c + n * .12
        ring(c + n * .12, n, 1.10, .17, 'brass', k=32); ring(c - n * .10, n, 1.22, .20, 'hull', k=32)
        dome(c, n, 1.03, 'lampcol', 'weapons', high=.62, rows=7, k=28)
        # a slit of a pupil, sitting on the glass, looking down its nose
        look = n * .9 + V(.36, 0, -.16); look /= np.linalg.norm(look); _, a, b = frame(n); q = c + look * 0; e = [(-.36, 0), (-.25, .42), (0, .60), (.25, .42), (.36, 0), (.25, -.42), (0, -.60), (-.25, -.42)]
        off = V(look @ a, look @ b, 0) * 1.0; pts = []
        for u, w in [(0, 0)] + e:
            u, w = u * .86 + off[0] * .55, w * .92 + off[1] * .55; h = math.sqrt(max(1 - (u * u + w * w) / 1.03 ** 2, 0)) * 1.03 * .62; pts.append(c + a * u + b * w + n * (h + .035))
        f = np.array([(0, 1 + i, 1 + (i + 1) % 8) for i in range(8)]); t = np.array(pts)[f[0]]
        if np.cross(t[1] - t[0], t[2] - t[0]) @ n < 0: f = f[:, ::-1]
        flat(pts, f, 'dark')
        # the lid: more of the same dome, a size up, above a line that slopes to the nose
        def lid(P, c=c, n=n, a=a, b=b):
            q = P - c; h = q @ n; u = np.stack([q @ a, q @ b], -1); r = np.sqrt((u ** 2).sum(-1) / 1.15 ** 2 + (h / .80) ** 2)
            slope = V(.44, 0, 1) / math.hypot(.44, 1)
            return smax(np.maximum((r - 1) * .80, -h - .05), .26 - q @ slope, .05)
        sdf(lid, c - 1.35, c + 1.35, .055, 2600, 'hull')
        for i in range(10):
            t = 2 * math.pi * i / 10 + .2; rivet(c + n * .24 + (a * math.cos(t) + b * math.sin(t)) * 1.12, n, .075)

    # nostrils: the two torpedo tubes, where the rules' weapons room has them
    for y in (3.2, 5.8):
        xs_ = np.linspace(21, 26, 900); P = np.stack([xs_, np.full(900, y), np.full(900, 4.15)], -1); x = xs_[899 - np.argmax((SOLID(P) < 0)[::-1])]
        tube([(x - .7, y, 4.12), (x + .16, y, 4.18)], .40, 'metal', n=18); ring((x + .17, y, 4.18), (1, 0, .07), .40, .085, 'brass', k=22); disc((x + .18, y, 4.18), (1, 0, .07), .33, 'dark')

    # the lure
    boom = [(16.2, CY, 6.9), (17.3, CY, 8.3), (19.0, CY, 9.35), (21.2, CY, 9.85), (23.4, CY, 9.75), (25.2, CY, 9.05), (26.35, CY, 8.0)]
    t = np.linspace(0, 1, len(boom)); B = PchipInterpolator(t, np.array(boom)); pts = B(np.linspace(0, 1, 26)); tube(pts, .30, 'fin', n=10, r2=.10)
    for k in (.10, .28, .46, .64, .82):
        i = int(k * 25); ring(pts[i], pts[i + 1] - pts[i], .335 - .19 * k, .07, 'brass', k=14, m=6)
    L = V(26.5, CY, 6.75); at = len(OUT); tube([boom[-1], (26.5, CY, 7.75)], .06, 'brass', n=6)
    dome(L, (0, 0, 1), .56, 'lampcol', high=1., rows=12, k=20, cap=180)
    dome(L + V(0, 0, .52), (0, 0, 1), .52, 'brass', high=.9, rows=5, k=16); disc(L + V(0, 0, .53), (0, 0, -1), .52, 'brass', k=16); ring(L + V(0, 0, -.60), (0, 0, 1), .22, .10, 'brass', k=14)
    for a in np.linspace(0, 2 * math.pi, 6, endpoint=False): tube([L + V(math.cos(a) * r, math.sin(a) * r, z) for r, z in ((.50, .50), (.64, .10), (.58, -.30), (.24, -.62))], .045, 'brass', n=5)
    for a, l in ((.3, 1.0), (2.5, 1.35), (4.4, .85)): tube([L + V(math.cos(a) * .15 + .05 * math.sin(k * 5 + a), math.sin(a) * .15, -.62 - l * k) for k in np.linspace(0, 1, 7)], .055, 'fin', n=5, r2=.02)
    LANTERN.extend(OUT[at:]); del OUT[at:]

    # conning tower: a raked blade with a bridge at the front, and two periscopes that do not agree
    def sail(P):
        q = P.copy(); k = np.clip((P[..., 2] - 6.4) / 2.6, 0, 1.15); q[..., 0] += .75 * k; w = .98 - .26 * k; a = np.abs(q[..., 1] - CY) / w; u = (q[..., 0] - 10.35) / (2.05 - .45 * k); d = ((np.abs(u) ** 2.4 + a ** 2.4) ** (1 / 2.4) - 1) * w
        return np.maximum(smax(d, P[..., 2] - 9.0, .22), 6.2 - P[..., 2])
    sdf(sail, (6.8, 3.2, 6.1), (13.2, 5.8, 9.3), .085, 1500, 'hull')
    ringz = lambda z, g: [(10.35 - .75 * ((z - 6.4) / 2.6) + (2.05 - .45 * ((z - 6.4) / 2.6) + g) * np.sign(math.cos(t)) * abs(math.cos(t)) ** (2 / 2.4), CY + (.98 - .26 * ((z - 6.4) / 2.6) + g) * np.sign(math.sin(t)) * abs(math.sin(t)) ** (2 / 2.4), z) for t in np.linspace(0, 2 * math.pi, 40, endpoint=False)]
    for z in (7.25, 8.88): tube(ringz(z, .02), .085, 'brass', n=6, closed=True)
    for t in (0, .42, -.42, .86, -.86, 1.25, -1.25):
        z = 8.35; k = (z - 6.4) / 2.6; x = 10.35 - .75 * k + (2.05 - .45 * k) * abs(math.cos(t)) ** (2 / 2.4); y = CY + (.98 - .26 * k) * np.sign(math.sin(t)) * abs(math.sin(t)) ** (2 / 2.4); n = V(math.cos(t) / 1.5, math.sin(t) * 1.4, .15); n /= np.linalg.norm(n); disc(V(x, y, z) + n * .05, n, .23, 'lampcol', 'command', k=14); ring(V(x, y, z) + n * .04, n, .24, .05, 'brass', k=14, m=6)
    tube([(9.1, 4.25, 8.8), (9.05, 4.25, 10.6)], .13, 'metal', n=10); tube([(9.05, 4.25, 10.55), (9.30, 4.25, 10.75), (9.75, 4.25, 10.72)], .19, 'brass', n=10); disc((9.77, 4.25, 10.72), (1, 0, 0), .15, 'lampcol', 'command', k=12)
    tube([(8.45, 4.80, 8.7), (8.40, 4.80, 9.75)], .10, 'metal', n=10); tube([(8.40, 4.80, 9.70), (8.22, 4.95, 9.92), (8.0, 5.25, 9.92)], .15, 'brass', n=10); disc((7.99, 5.26, 9.92), (-.5, .86, 0), .11, 'lampcol', 'command', k=12)
    tube([(10.4, 4.5, 8.9), (10.42, 4.5, 11.0)], .035, 'metal', n=5)

    # spines down its back, and one behind the tower that broke
    root = [(8.3, 6.6), (7.1, 6.6), (5.9, 6.5), (4.6, 6.4), (3.2, 6.3), (1.8, 6.2), (.4, 5.9)]
    tips = [(7.1, 9.0), (5.6, 9.75), (3.9, 9.85), (2.1, 9.55), (.35, 9.0), (-1.2, 8.15), (-2.4, 7.0)]
    fin(root, tips, True, web=.88, thick=.10, rib=.15, scallop=.74)

    # hands: fans on the cheeks, held a little open
    for s in (1, -1):
        def place(u, w, t, s=s): return (13.2 - u, CY + s * (5.25 + w * .80 + t * .4), .55 - w * .52 + t * .9 + .02 * u)
        fin([(0, 0), (.45, 0), (.95, 0), (1.45, 0), (1.95, 0)], [(-.55, 3.3), (.75, 3.75), (2.1, 3.6), (3.3, 2.95), (4.1, 1.9)], True, place=place, thick=.12, rib=.14, scallop=.80, web=.90)
        tube([(14.1, CY + s * 5.25, .62), (10.9, CY + s * 5.25, .62)], .26, 'brass', n=10)

    # the tail, with a screw in the middle of it
    for up in (1, -1):
        z0 = 2.75 + up * .55; fin([(-2.0, z0 + up * .75), (-2.45, z0 + up * .55), (-2.9, z0 + up * .35), (-3.3, z0 + up * .15)], [(-3.3, 2.75 + up * 5.0), (-4.9, 2.75 + up * 4.9), (-6.2, 2.75 + up * 4.0), (-6.9, 2.75 + up * 2.7)], True, scallop=.80, web=.90, rib=.16, thick=.14)
    ring((-5.0, CY, 2.75), (1, 0, 0), 2.05, .20, 'brass', k=40, m=8); ring((-4.6, CY, 2.75), (1, 0, 0), 2.08, .13, 'metal', k=40, m=6)
    for a in (math.pi / 4, 3 * math.pi / 4, 5 * math.pi / 4, 7 * math.pi / 4): tube([(-3.2, CY + .5 * math.cos(a), 2.75 + .5 * math.sin(a)), (-4.7, CY + 2.03 * math.cos(a), 2.75 + 2.03 * math.sin(a))], .10, 'metal', n=6)
    tube([(-4.0, CY, 2.75), (-5.35, CY, 2.75)], .40, 'brass', n=14, r2=.30); dome((-5.35, CY, 2.75), (-1, 0, 0), .30, 'brass', rows=4, k=14, high=1.4)
    for k in range(5):
        A = 2 * math.pi * k / 5 + .35; o = V(0, math.cos(A), math.sin(A)); e = V(0, -math.sin(A), math.cos(A)); poly = [(.25, -.10), (.9, -.36), (1.55, -.42), (1.78, -.10), (1.62, .30), (.95, .32), (.25, .12)]
        slab(poly, .07, 'metal', lambda u, w, t, o=o, e=e: V(-5.0, CY, 2.75) + o * u + e * w * .78 + V(-w * .62 + t, 0, 0))

    # straps, plates, and glass over every room that has a side to put it in
    for x, k in ((1.7, 20), (5.0, 26), (11.55, 30), (16.2, 0)):
        if k: band(x, rivets=k)
    for x, z, s, w, h, t in ((9.0, 5.7, -1, 1.5, .95, .10), (3.3, 2.5, 1, 1.25, 1.05, -.14), (14.6, 2.75, -1, 1.35, .85, -.08), (13.5, 5.9, 1, 1.2, .8, .16), (7.6, .35, 1, 1.3, .8, .05), (3.4, 4.6, -1, .95, .85, .22)): patch(x, z, s, w, h, t)
    port = [('command', 1, (6.4, 8.1, 9.8), 4.45), ('mess', -1, (6.4, 8.1, 9.8), 4.45), ('dorms', 1, (12.9, 14.6), 4.55), ('comms', -1, (12.9, 14.6), 4.55), ('life', 1, (7.0, 9.4), 1.45), ('brig', -1, (7.0, 9.4), 1.45), ('ballastP', 1, (13.0, 14.9), 1.55), ('ballastS', -1, (13.0, 14.9), 1.55), ('engineU', 1, (2.9,), 4.55), ('engineU', -1, (2.9,), 3.2)]
    for room, s, xs, z in port:
        for x in xs:
            p, n = skin(x, z, s, .02); disc(p + n * .06, n, .43, 'lampcol', room, k=20); ring(p + n * .05, n, .47, .105, 'brass', k=22, m=7); disc(p - n * .15, -n, .47, 'dark', room, k=20)
            for i in range(6): a = 2 * math.pi * i / 6; _, u, w = frame(n); rivet(p + n * .02 + (u * math.cos(a) + w * math.sin(a)) * .68, n, .055)
    # a line of rivets where the back is joined on
    for s in (1, -1):
        for x in np.arange(-.6, 16.4, .62):
            if min(abs(x - b) for b in (1.7, 5.0, 11.55)) < .4: continue
            p, n = skin(x, float(top(x)) * .60 + 2.05, s); rivet(p, n, .06)


# ---------------------------------------------------------------- and one thing inside it
def lever():
    """What lights the lure, and looks like it, on tile (20, 2). Its glass is a screen: on when the lure is."""
    c, z = V(20.45, 6.55, 0), 3.1; at = lambda x, y, h: c + V(-x, y, z + h); W = 'weapons'
    tube([at(0, 0, 0), at(0, 0, .16)], .36, 'console', W, n=18); tube([at(0, 0, .16), at(0, 0, .22)], .30, 'brass', W, n=18)
    tube([at(0, 0, .2), at(0, 0, .78)], .15, 'metal', W, n=12, r2=.12)
    # the quadrant the lever runs in, square to whoever is looking in from the near side
    tube([at(0, -.15, .98), at(0, .15, .98)], .33, 'console', W, n=22); ring(at(0, -.15, .98), (0, 1, 0), .33, .035, 'brass', W, k=22, m=6); ring(at(0, .15, .98), (0, 1, 0), .33, .035, 'brass', W, k=22, m=6)
    disc(at(0, -.155, .98), (0, -1, 0), .27, 'paper', W)
    tube([at(0, -.20, .98), at(.17, -.22, 1.24), at(.32, -.22, 1.46)], .032, 'metal', W, n=8); dome(at(.34, -.22, 1.49), (-.6, 0, .8), .07, 'accent', W, high=1., rows=6, k=12, cap=180); dome(at(0, -.17, .98), (0, -1, 0), .07, 'brass', W, rows=4, k=12)
    # the lure again, small
    arc = [at(-.06, .10, 1.26), at(-.16, .10, 1.62), at(-.10, .06, 1.92), at(.12, 0, 2.04), at(.34, -.04, 1.96), at(.42, -.05, 1.84)]
    t = np.linspace(0, 1, len(arc)); tube(PchipInterpolator(t, np.array(arc))(np.linspace(0, 1, 16)), .05, 'fin', W, n=8, r2=.022)
    b = at(.42, -.05, 1.66); dome(b, (0, 0, 1), .13, 'screen', W, high=1., rows=8, k=14, cap=180); dome(b + V(0, 0, .10), (0, 0, 1), .13, 'brass', W, high=.9, rows=4, k=12); ring(b + V(0, 0, -.13), (0, 0, 1), .055, .025, 'brass', W, k=10, m=6)


# ---------------------------------------------------------------- putting it on
VT = np.dtype([('p', '<f4', 3), ('n', 'i1', 3), ('key', 'u1'), ('room', 'u1'), ('part', 'u1'), ('pad', '<u2')])
TALLY = {}
NEW = ['brass', 'fin', 'tooth']
LANTERN = []      # what hangs off the end of the lure, which something can take


def fit():
    J = os.path.join(ROOT, 'ship.json'); doc = json.load(open(J)); old = open(os.path.join(ROOT, 'ship.bin'), 'rb').read(); keys = doc['keys'] = [k for k in doc['keys'] if k not in NEW] + NEW; blob = bytearray(); chunks = []
    assert len(keys) <= 64
    def add(c, v, i):
        c = dict(c, vertex_offset=len(blob), vertices=len(v) // 20); blob.extend(v); c.update(index_offset=len(blob), indices=len(i) // 2); blob.extend(i); blob.extend(b'\0' * (-len(blob) % 4)); chunks.append(c)
    for c in doc['chunks']:
        if c['part'] != 'outside' and c['name'] != 'lever': add(c, old[c['vertex_offset']:][:c['vertices'] * 20], old[c['index_offset']:][:c['indices'] * 2])
    def pack(some, part):
        A = np.zeros(sum(len(p) for p, *_ in some), VT); at = 0
        for p, n, key, room in some:
            TALLY[key] = TALLY.get(key, 0) + len(p) // 3
            s = A[at:at + len(p)]; s['p'] = p; s['n'] = np.round(n * 127); s['key'] = keys.index(key); s['room'] = doc['rooms'].index(room); s['part'] = doc['parts'].index(part); at += len(p)
        return A
    lever(); u, ix = np.unique(pack(OUT, 'prop'), return_inverse=True); add(dict(name='lever', room='weapons', part='prop'), u.tobytes(), ix.astype('<u2').tobytes()); OUT.clear()
    build(); total = 0
    # What only shows from the sea is a chunk of its own: from in a room, where the wall the camera is behind is not drawn, a tail or a strap would show through it. The brass that stays is the rims of the portholes.
    juts = lambda o: o[2] in ('fin', 'tooth') or (o[0][:, 0].max() < -1.9) or (o[0][:, 0].min() > 24) or (o[0][:, 2].min() > 7) or (o[2] in ('brass', 'metal', 'cap') and not .8 < np.ptp(o[0], 0).max() < 1.3)
    for name in ('hull', 'vessel', 'lantern'):
        A = pack(LANTERN if name == 'lantern' else [o for o in OUT if juts(o) == (name == 'vessel')], 'outside'); total += len(A) // 3
        for s in range(0, len(A), 54000):
            u, ix = np.unique(A[s:s + 54000], return_inverse=True); add(dict(name=name, room='', part='outside'), u.tobytes(), ix.astype('<u2').tobytes())
    doc['chunks'] = chunks; open(os.path.join(ROOT, 'ship.bin'), 'wb').write(blob); json.dump(doc, open(J, 'w'), indent=0); print(TALLY, total, 'triangles outside,', len(blob) // 1024, 'KB')


# The inks of the outside, deep to high, in each palette's own names. `back` and `push` are pal.py's:
# how far, and towards what, the ship's inks are pulled so that people stand out from it.
TIDE = dict(back='#6d9a8c', push=.22, brass=('walnut', 'wood', 'brass', 'cream'), fin=('ink', 'walnut', 'wood', 'brass'), tooth=('teal', 'sage', 'cream', 'cream'), keel=('ink', 'pine', 'sage', 'cream'))
PAINT = dict(
    tideh=TIDE, tide=TIDE, tidep=TIDE,
    fire=dict(back='#6f9cc4', push=.38, brass=('abyss', 'sea', 'lamp', 'paper'), fin=('ink', 'plum', 'shallows', 'foam'), tooth=('sea', 'shallows', 'paper', 'paper'), keel=('abyss', 'sea', 'foam', 'paper')),
    night=dict(back='#4b3f8f', push=.42, brass=('indigo', 'plum', 'amber', 'cream'), fin=('ink', 'indigo', 'plum', 'lilac'), tooth=('violet', 'lilac', 'cream', 'cream'), keel=('indigo', 'violet', 'lilac', 'cream')),
    nook=dict(back='#a9a2ee', push=.35, brass=('violet', 'iris', 'peach', 'white'), fin=('ink', 'violet', 'iris', 'lav'), tooth=('iris', 'lav', 'white', 'white'), keel=('blue', 'iris', 'ice', 'white')),
    five=dict(back='#5f9aa6', push=.25, brass=('ink', 'blue', 'sand', 'sand'), fin=('ink', 'ink', 'aqua', 'sand'), tooth=('blue', 'aqua', 'sand', 'sand'), keel=('ink', 'blue', 'aqua', 'sand')),
)


def paint():
    f = os.path.join(ROOT, 'palettes.json'); doc = json.load(open(f)); rgb = lambda h: V(*(int(h[i:i + 2], 16) for i in (1, 3, 5)))
    for p in doc['palettes']:
        w = PAINT[p['id']]
        for key in ('brass', 'fin', 'tooth', 'keel'): p['ship'][key] = ['#%02x%02x%02x' % tuple(int(round(v)) for v in rgb(p['inks'][k]) * (1 - w['push']) + rgb(w['back']) * w['push']) for k in w[key]]
    json.dump(doc, open(f, 'w'), indent=1, ensure_ascii=False)


if __name__ == '__main__': fit(); paint()

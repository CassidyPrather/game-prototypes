"""The six of them, as signed distances: who they are, what they wear, how they stand.

`sheets.py` draws what comes out of here. Nothing in this file is a picture.

Everybody has the same bones and the same poses, stretched to fit. What makes them different is
the outline, on purpose: a wedge, a bell, a stick, a barrel, a lollipop and a brick. You should be
able to tell who it is from the shadow alone, at the size of a thumbnail.

Metres. They face -y, stand on z=0, and +x is their left.
"""
import math
import numpy as np
from skimage.measure import marching_cubes

V = lambda *a: np.array(a, np.float32)

# ---------------------------------------------------------------- shapes


def smin(a, b, k):
    h = np.clip(.5 + .5 * (b - a) / k, 0, 1)
    return b * (1 - h) + a * h - k * h * (1 - h)


def smax(a, b, k):
    return -smin(-a, -b, k)


def cone(P, a, b, ra, rb, sq=(1, 1, 1)):
    a, b = np.asarray(a, np.float32), np.asarray(b, np.float32)
    ab = b - a
    t = np.clip(((P - a) @ ab) / max(float(ab @ ab), 1e-9), 0, 1)
    d = (P - (a + t[..., None] * ab)) / np.asarray(sq, np.float32)
    return np.sqrt((d * d).sum(-1)) - (ra + (rb - ra) * t)


def ell(P, c, r):
    q, r = P - np.asarray(c, np.float32), np.asarray(r, np.float32)
    k0 = np.sqrt(((q / r) ** 2).sum(-1))
    return k0 * (k0 - 1) / (np.sqrt(((q / (r * r)) ** 2).sum(-1)) + 1e-9)


def box(P, c, h, R=None, r=.01):
    q = P - np.asarray(c, np.float32)
    if R is not None:
        q = q @ R
    q = np.abs(q) - (np.asarray(h, np.float32) - r)
    return np.sqrt((np.maximum(q, 0) ** 2).sum(-1)) + np.minimum(q.max(-1), 0) - r


def cyl(P, a, b, r, rd=.006):
    a, b = np.asarray(a, np.float32), np.asarray(b, np.float32)
    ab = b - a
    L = np.linalg.norm(ab)
    q = P - a
    h = q @ (ab / L)
    rad = np.sqrt(np.maximum((q * q).sum(-1) - h * h, 0))
    dx, dy = rad - r + rd, np.abs(h - L / 2) - L / 2 + rd
    return np.minimum(np.maximum(dx, dy), 0) + np.hypot(np.maximum(dx, 0), np.maximum(dy, 0)) - rd


def tor(P, c, n, R, r, sq=1.):
    n = np.asarray(n, np.float32) / np.linalg.norm(n)
    q = P - np.asarray(c, np.float32)
    h = q @ n
    rad = np.sqrt(np.maximum((q * q).sum(-1) - h * h, 0))
    return np.hypot(rad - R, h / sq) - r


def rot(yaw=0, pitch=0, roll=0):
    y, p, r = np.radians([yaw, pitch, roll])
    c, s = np.cos, np.sin
    Rz = np.array([[c(y), -s(y), 0], [s(y), c(y), 0], [0, 0, 1]])
    Rx = np.array([[1, 0, 0], [0, c(p), -s(p)], [0, s(p), c(p)]])
    Ry = np.array([[c(r), 0, s(r)], [0, 1, 0], [-s(r), 0, c(r)]])
    return (Rz @ Rx @ Ry).astype(np.float32)


def unit(v):
    return v / max(float(np.linalg.norm(v)), 1e-9)


def frame(z, x):
    """Axes with the third along `z` and the first as near `x` as it can be."""
    z = unit(np.asarray(z, np.float32))
    x = np.asarray(x, np.float32)
    x = x - (x @ z) * z
    x = unit(x if np.linalg.norm(x) > 1e-4 else V(z[2], 0, -z[0]) + 1e-3)
    return np.stack([x, np.cross(z, x), z], 1).astype(np.float32)


def ik(a, t, l1, l2, pole):
    a, t, pole = (np.asarray(v, np.float32) for v in (a, t, pole))
    d = t - a
    L = np.linalg.norm(d)
    if L > (l1 + l2) * .999:
        t = a + d / L * (l1 + l2) * .999
        d = t - a
        L = np.linalg.norm(d)
    u = d / L
    x = (l1 * l1 - l2 * l2 + L * L) / (2 * L)
    h = math.sqrt(max(l1 * l1 - x * x, 0))
    p = pole - (pole @ u) * u
    n = np.linalg.norm(p)
    return a + u * x + (p / n if n > 1e-6 else V(1, 0, 0)) * h, t


def mesh(f, lo, hi, res):
    """Surface of `f`, with normals from the distance itself, so a coarse mesh still shades smooth."""
    lo, hi = np.asarray(lo, float), np.asarray(hi, float)
    n = np.maximum(((hi - lo) / res).astype(int), 4)
    ax = [np.linspace(lo[i], lo[i] + n[i] * res, n[i] + 1, dtype=np.float32) for i in range(3)]
    d = f(np.stack(np.meshgrid(*ax, indexing='ij'), -1)).astype(np.float32)
    # Whatever runs off the edge of the grid is closed there.
    for i in range(3):
        for e in (0, -1):
            s = [slice(None)] * 3
            s[i] = e
            d[tuple(s)] = np.maximum(d[tuple(s)], res * .3)
    if d.min() > 0:
        return None
    v, t, _, _ = marching_cubes(d, 0, spacing=(res,) * 3)
    v = (v + lo).astype(np.float32)
    e = max(res * .6, .003)
    g = np.stack([f(v + e * a) - f(v - e * a) for a in np.eye(3, dtype=np.float32)], -1)
    return v, g / (np.linalg.norm(g, axis=-1, keepdims=True) + 1e-9), t[:, ::-1].astype(np.int32)


# ---------------------------------------------------------------- poses, for somebody 1.7 tall
POSES = {
    'stand': dict(pel=(0, 0, .86), chest=(0, -.01, 1.2), sy=0, head=(0, -4, 0), hL=(.30, -.04, .80), hR=(-.30, -.04, .80), fL=(.13, .0, .07), fR=(-.13, .02, .07), ty=(18, -18)),
    'run': dict(pel=(0, .02, .82), chest=(0, -.18, 1.12), sy=26, head=(-8, -2, 0), hL=(.22, -.46, 1.08), hR=(-.30, .30, .86), fL=(.07, .52, .34), fR=(-.06, -.42, .10), ty=(0, 0), tp=(62, -12), eL=(.4, .2, -1), eR=(-.6, 1, .1)),
    'swing': dict(pel=(0, .06, .78), chest=(.03, -.14, 1.10), sy=38, head=(-14, -8, -6), hL=(.10, -.42, 1.40), hR=(-.16, -.16, 1.50), fL=(.28, -.38, .07), fR=(-.28, .38, .07), ty=(10, -60), eL=(1, .2, .4), eR=(-1, .2, .7)),
    'type': dict(pel=(0, .05, .84), chest=(0, -.07, 1.17), sy=0, head=(0, -16, 0), hL=(.16, -.42, 1.02), hR=(-.16, -.42, 1.02), fL=(.15, .05, .07), fR=(-.15, .0, .07), ty=(16, -16), eL=(.9, .6, -.5), eR=(-.9, .6, -.5)),
    'reach': dict(pel=(0, .0, .82), chest=(.02, -.18, 1.14), sy=-34, head=(10, -4, 6), hL=(.36, .22, 1.02), hR=(-.06, -.66, 1.30), fL=(.18, .30, .07), fR=(-.14, -.34, .07), ty=(40, -8)),
    'kneel': dict(pel=(0, .10, .50), chest=(0, -.06, .82), sy=-10, head=(6, -18, 0), hL=(.18, -.42, .58), hR=(-.16, -.46, .66), fL=(.16, -.22, .07), fR=(-.14, .42, .10), ty=(10, 0), tp=(0, 60), kR=(0, -1, -1)),
    'stagger': dict(pel=(.06, .10, .78), chest=(-.02, .36, 1.05), sy=24, head=(-20, 26, -16), hL=(.54, -.06, 1.40), hR=(-.52, .06, 1.24), fL=(.22, -.40, .16), fR=(-.18, .14, .07), ty=(20, -30), tp=(-34, 0), eL=(.6, .4, -.6), eR=(-.6, .6, -.6)),
    'shoot': dict(pel=(0, .06, .81), chest=(0, -.03, 1.15), sy=-50, head=(6, -4, 8), hL=(.07, -.50, 1.24), hR=(-.04, -.30, 1.22), fL=(.24, -.30, .07), fR=(-.20, .28, .07), ty=(8, -50), eL=(1, 0, -1), eR=(-1, .2, -.4)),
    'point': dict(pel=(0, -.02, .85), chest=(0, -.08, 1.19), sy=-26, head=(0, -2, 0), hL=(.28, -.02, .92), hR=(-.16, -.66, 1.32), fL=(.18, .14, .07), fR=(-.15, -.18, .07), ty=(30, -10), eL=(1, .9, .1)),
    'crouch': dict(pel=(0, .12, .54), chest=(0, -.12, .82), sy=12, head=(-4, 4, 0), hL=(.22, -.32, .56), hR=(-.28, -.28, .60), fL=(.24, -.12, .07), fR=(-.22, .14, .07), ty=(30, -30)),
    'brace': dict(pel=(0, .12, .74), chest=(0, -.04, 1.04), sy=0, head=(0, 8, 0), hL=(.22, -.50, 1.16), hR=(-.22, -.50, 1.16), fL=(.24, -.20, .07), fR=(-.22, .44, .07), ty=(14, -28), eL=(.9, 0, -.8), eR=(-.9, 0, -.8)),
    # On the floor against whatever is behind them, with nothing left.
    'down': dict(pel=(0, .16, .15), chest=(.05, .22, .49), sy=14, head=(-14, -26, -20), hL=(.40, -.04, .07), hR=(-.36, -.10, .07), fL=(.24, -.62, .09), fR=(-.16, -.44, .07), ty=(28, -20), tp=(-60, -8), kL=(.4, -.2, 1), kR=(-.3, -.1, 1), eL=(1, .4, 0), eR=(-1, .4, 0)),
    'cheer': dict(pel=(.03, 0, .86), chest=(0, .03, 1.2), sy=-10, head=(6, 12, 6), hL=(.30, -.10, 1.02), hR=(-.30, -.10, 1.74), fL=(.20, -.02, .07), fR=(-.17, .05, .07), ty=(26, -26), eL=(1, .5, -.2), eR=(-1, 0, .1)),
}


def pose(name, **ov):
    return {**POSES[name], **ov}


def mix(a, b, t):
    """Part of the way from one pose to another."""
    out = {}
    for k in {**a, **b}:
        x, y = a.get(k, b.get(k)), b.get(k, a.get(k))
        if isinstance(x, str):
            out[k] = y
        elif np.ndim(x):
            out[k] = tuple(p + (q - p) * t for p, q in zip(x, y))
        else:
            out[k] = x + (y - x) * t
    return out


# ---------------------------------------------------------------- who they are
# leg, torso, arm: lengths against the usual. shw, hipw: half the width at the shoulders and hips.
# hs: head. hand, boot: how big. chest, belly: (half width, half depth, half height).
WHO = {
    'breaker': dict(leg=1.02, torso=1.08, arm=1.06, shw=.270, hipw=.090, hs=1.22, hand=1.50, boot=1.18,
                    skin='deep', limb=(.098, .084, .072), thigh=(.108, .078, .064), nk=.080),
    'splicer': dict(leg=.66, torso=.86, arm=.80, shw=.140, hipw=.075, hs=1.28, hand=1.10, boot=1.24,
                    skin='fair', limb=(.066, .062, .056), thigh=(.072, .062, .056), nk=.050),
    'medic': dict(leg=1.14, torso=1.02, arm=1.08, shw=.150, hipw=.070, hs=1.18, hand=1.06, boot=.92,
                  skin='tan', limb=(.056, .050, .044), thigh=(.070, .054, .044), nk=.046),
    'captain': dict(leg=.70, torso=1.20, arm=.96, shw=.215, hipw=.110, hs=1.30, hand=1.26, boot=1.10,
                    skin='fair', limb=(.092, .084, .076), thigh=(.105, .085, .074), nk=.085),
    'signals': dict(leg=.98, torso=.90, arm=.92, shw=.140, hipw=.085, hs=1.22, hand=1.04, boot=1.0,
                    skin='brown', limb=(.058, .052, .046), thigh=(.086, .066, .060), nk=.048),
    'engineer': dict(leg=.72, torso=1.02, arm=1.00, shw=.235, hipw=.125, hs=1.30, hand=1.50, boot=1.34,
                     skin='tan', limb=(.092, .086, .080), thigh=(.115, .098, .090), nk=.090),
}

# How each of them stands when nothing is happening.
IDLE = {
    'breaker': pose('stand', pel=(.03, 0, .86), chest=(-.01, -.02, 1.2), sy=-14, head=(14, 0, 2), hL=(.24, -.04, .90), hR=(-.27, -.13, 1.16), fL=(.22, -.06, .07), fR=(-.18, .08, .07), ty=(30, -32), eL=(1, .7, .1), eR=(-1, .1, -.6)),
    'splicer': pose('stand', pel=(0, .03, .84), chest=(0, -.06, 1.15), sy=8, head=(-10, -10, 6), hL=(.16, -.32, 1.02), hR=(-.16, -.32, 1.02), fL=(.12, .02, .07), fR=(-.12, .0, .07), ty=(-6, 8), eL=(1, .3, -.4), eR=(-1, .3, -.4)),
    'medic': pose('stand', pel=(-.03, 0, .86), chest=(.02, .02, 1.2), sy=12, head=(-10, 6, -5), hL=(.30, -.22, 1.12), hR=(-.20, -.03, .92), fL=(.09, -.08, .07), fR=(-.07, .04, .07), ty=(24, -20), eL=(.6, .4, -.9), eR=(-1, .7, 0)),
    'captain': pose('stand', pel=(0, -.02, .86), chest=(0, .02, 1.2), sy=0, head=(6, 4, 0), hL=(.12, .22, .92), hR=(-.12, .22, .92), fL=(.15, .0, .07), fR=(-.15, .02, .07), ty=(34, -34), eL=(1, .3, -.2), eR=(-1, .3, -.2)),
    'signals': pose('stand', pel=(.05, 0, .85), chest=(-.02, -.01, 1.19), sy=10, head=(-6, -2, 9), hL=(.24, -.04, .92), hR=(-.21, -.10, 1.44), fL=(.16, .0, .07), fR=(-.16, -.08, .07), ty=(22, -34), eL=(1, .7, .1), eR=(-1, .1, -.4)),
    'engineer': pose('stand', pel=(0, 0, .86), chest=(0, -.02, 1.19), sy=10, head=(-6, -2, -3), hL=(.30, -.10, .92), hR=(-.30, -.20, 1.22), fL=(.20, -.02, .07), fR=(-.20, .04, .07), ty=(28, -30), eL=(1, .6, .2), eR=(-1, .1, -.7)),
}


class Bones:
    """A pose, fitted to somebody."""

    def __init__(self, name, p):
        w = self.w = WHO[name]
        self.p = p
        a = lambda k: np.asarray(p[k], np.float32)
        leg, tor_, arm = w['leg'], w['torso'], w['arm']
        self.pel = a('pel') * V(1, 1, 0) + V(0, 0, max((p['pel'][2] - .07) * leg + .07, .12))
        self.chest = self.pel + (a('chest') - a('pel')) * tor_
        self.up = unit(self.chest - self.pel)
        self.Rs = rot(p['sy'])
        self.Rh = rot(p['sy'] * .25)
        # The chest's own axes, leaning with the spine.
        self.Rt = frame(self.up, self.Rs[:, 0])
        shw, hipw = w['shw'], w['hipw']
        self.shL = self.chest + self.Rs @ V(shw, 0, 0) + self.up * .06
        self.shR = self.chest - self.Rs @ V(shw, 0, 0) + self.up * .06
        self.neck = self.chest + self.up * .125
        self.hipL = self.pel + self.Rh @ V(hipw, 0, 0)
        self.hipR = self.pel - self.Rh @ V(hipw, 0, 0)
        l1, l2 = .285 * arm, .265 * arm
        grow = V(shw - .185, 0, 0)
        floor = lambda v: np.maximum(v, V(-9, -9, .06))
        hL = floor(self.chest + (a('hL') - a('chest')) * arm + grow * (1 if p['hL'][0] > .12 else .4))
        hR = floor(self.chest + (a('hR') - a('chest')) * arm - grow * (1 if p['hR'][0] < -.12 else .4))
        self.elL, self.hL = ik(self.shL, hL, l1, l2, p.get('eL', (.7, .9, -.5)))
        self.elR, self.hR = ik(self.shR, hR, l1, l2, p.get('eR', (-.7, .9, -.5)))
        wide = 1 + (hipw - .085) * 4
        foot = lambda k: V(p[k][0] * wide, p[k][1] * leg, .07 + (p[k][2] - .07) * leg) + V(0, 0, .03)
        self.knL, self.fL = ik(self.hipL, foot('fL'), .41 * leg, .40 * leg, p.get('kL', (.25, -1, 0)))
        self.knR, self.fR = ik(self.hipR, foot('fR'), .41 * leg, .40 * leg, p.get('kR', (-.25, -1, 0)))
        self.RH = rot(*p['head'])
        self.hc = self.neck + self.up * .045 + self.RH @ V(0, -.015, .165 * w['hs'])
        # The hands' axes: third along the forearm, first out to the side.
        self.RL = frame(self.hL - self.elL, V(1, 0, 0) if abs(unit(self.hL - self.elL)[0]) < .8 else V(0, 0, 1))
        self.RR = frame(self.hR - self.elR, V(1, 0, 0) if abs(unit(self.hR - self.elR)[0]) < .8 else V(0, 0, 1))

    def arms(self):
        return (self.shL, self.elL, self.hL, self.RL, 1), (self.shR, self.elR, self.hR, self.RR, -1)

    def legs(self):
        t, tp = self.p['ty'], self.p.get('tp', (0, 0))
        return (self.hipL, self.knL, self.fL, rot(t[0], tp[0]), 1), (self.hipR, self.knR, self.fR, rot(t[1], tp[1]), -1)


class Kit:
    """Collects the parts of one person in one pose. Rigid parts are made once and carried about."""
    RIGID = {}

    def __init__(self, name, bones, res, expr):
        self.n, self.b, self.res, self.expr, self.parts = name, bones, res, expr, []

    def add(self, f, pts, pad, ink, res=None, face=False):
        p = np.array(pts, float).reshape(-1, 3)
        m = mesh(f, p.min(0) - pad, p.max(0) + pad, res or self.res)
        if m is not None:
            self.parts.append((*m, ink, face, m[0]))

    def rigid(self, tag, f, lo, hi, ink, R, t, s=1., res=None, face=False):
        """`f` is in the part's own space; `R`, `t` and `s` put it where it goes."""
        res = (res or self.res) / s
        key = (self.n, tag, round(res, 5))
        if key not in self.RIGID:
            self.RIGID[key] = mesh(f, lo, hi, res)
        m = self.RIGID[key]
        if m is not None:
            v, n, t_ = m
            self.parts.append(((v * s) @ R.T + t, n @ R.T, t_, ink, face, v))

    def head(self, tag, f, r, ink, res=None, face=False):
        b, s = self.b, self.b.w['hs']
        lo, hi = r if isinstance(r, tuple) else ((-r, -r, -r), (r, r, r))
        self.rigid(tag, f, lo, hi, ink, b.RH, b.hc, s, res or min(self.res, .009), face)


# ---------------------------------------------------------------- the parts everybody has
def boots(k, ink, tall=.42, sole=None, cuff=None, heel=0.):
    b, z = k.b, k.b.w['boot']
    for i, (h, kn, f, R, sd) in enumerate(b.legs()):
        def toe(q):
            d = ell(q, (0, -.088, -.030), (.062, .122, .058))
            d = smin(d, ell(q, (0, .012, -.01), (.060, .070, .082)), .03)
            return np.maximum(d, -(q[..., 2] + .072))
        k.rigid('boot', lambda q: toe(q) if not heel else np.maximum(toe(q), -box(q, (0, -.005, -.09), (.1, .035, .04))),
                (-.09, -.24, -.10), (.09, .11, .10), ink, R, f + V(0, 0, .008 * z), z)
        k.rigid('sole', lambda q: np.maximum(toe(q) - .012, np.maximum(q[..., 2] + .056, -(q[..., 2] + .086))),
                (-.10, -.26, -.10), (.10, .12, -.04), sole or 'ink', R, f + V(0, 0, .008 * z), z)
        r = .066 * z
        top = f + (kn - f) * tall
        k.add(lambda P: cone(P, f, top, r * .92, r * 1.10), [f, top], .1 * z, ink)
        if cuff:
            u = unit(kn - f)
            k.add(lambda P: tor(P, top, u, r * 1.05, .020 * z, 1.4), [top], .13 * z, cuff)


def hands(k, ink, cuff=None, flare=1.15, long=.22, point=False):
    b, z = k.b, k.b.w['hand']
    for sh, el, w, R, sd in b.arms():
        flat = point and sd < 0

        def fist(q):
            d = ell(q, (0, 0, .040), (.040, .050, .050))
            for i in range(4):
                y = -.036 + .024 * i
                if flat and i == 1:
                    d = smin(d, cone(q, (0, y, .06), (.0, y - .005, .165), .016, .013), .008)
                else:
                    d = smin(d, cone(q, (-sd * .010, y, .074), (-sd * .040, y, .052), .0155, .0145), .005)
            return smin(d, cone(q, (sd * .0, -.044, .020), (-sd * .040, -.056, .062), .017, .014), .008)
        k.rigid(f'fist{sd}{flat}', fist, (-.09, -.10, -.03), (.09, .09, .19), ink, R, w, z, min(k.res, .009))
        if cuff:
            u = unit(w - el)
            r = .050 * z ** .5
            a, c = w - u * long * .9, w + u * .012
            k.add(lambda P: np.minimum(cone(P, a, c, r * flare, r * .92), tor(P, a, u, r * flare * .98, .014, 1.2)), [a, c], .12, cuff)


def limbs(k, ink, hem=.06, below=9.):
    b = k.b
    r0, r1, r2 = b.w['thigh']
    hw = b.w['hipw']

    def f(P):
        d = cone(P, b.hipL, b.hipR, hw * .55 + .055, hw * .55 + .055, (1, .95, 1))
        for h, kn, ft, _, _ in b.legs():
            d = smin(d, smin(cone(P, h, kn, r0, r1), cone(P, kn, ft + (kn - ft) * hem, r1, r2), .03), .04)
        return np.maximum(d, P[..., 2] - below)
    k.add(f, [b.hipL, b.hipR, b.knL, b.knR, b.fL, b.fR], .16, ink)
    return f


def sleeves(k, P, a=0., to=1., k_=.03):
    """Both arms, from `a` to `to` of the way down."""
    r0, r1, r2 = k.b.w['limb']
    d = None
    for sh, el, w, _, _ in k.b.arms():
        up = cone(P, sh + (el - sh) * a, el, r0, r1)
        e = smin(up, cone(P, el, w + (el - w) * (1 - to), r1, r2), k_) if to > 0 else cone(P, sh, sh + (el - sh) * (1 + to), r0, r0)
        d = e if d is None else np.minimum(d, e)
    return d


def trunk(k, chest, belly, hip, sh=.075):
    """The body, from three ellipsoids and the line of the shoulders. In world space."""
    b = k.b
    mid = b.pel + (b.chest - b.pel) * .38

    def f(P):
        q = (P - b.chest) @ b.Rt
        d = ell(q, (0, chest[3] if len(chest) > 3 else 0, 0), chest[:3])
        d = smin(d, ell((P - mid) @ b.Rt, (0, belly[3] if len(belly) > 3 else 0, 0), belly[:3]), .07)
        d = smin(d, ell((P - b.pel) @ b.Rh, (0, 0, .01), hip[:3]), .05)
        d = smin(d, cone(P, b.shL, b.shR, sh, sh), .06)
        return smin(d, cone(P, b.chest, b.neck, .10, b.w['nk'] * 1.2), .05)
    return f


def skirt(k, z0, hem, r0, r1, gap, folds, sway, amp=.02, deep=.86, lift=None):
    """Anything that hangs: `gap` is how far it is open down the front, in radians at the hem."""
    b = k.b
    top = b.pel + b.up * z0

    def f(P):
        zt = top[2]
        t = np.clip((zt - P[..., 2]) / (zt - hem), 0, 1)
        tt = t ** 1.3
        x = P[..., 0] - top[0] - sway[0] * tt
        y = (P[..., 1] - top[1] - sway[1] * tt) / deep
        th, rr = np.arctan2(x, -y), np.hypot(x, y)
        r = r0 + (r1 - r0) * t ** .85 + amp * t * np.sin(th * folds + 1.3)
        zh = hem + (0 if lift is None else lift(th))
        d = np.maximum(np.abs(rr - r) - .011, np.maximum(P[..., 2] - zt, zh - P[..., 2]))
        if gap:
            d = np.maximum(d, (gap * t ** .6 + .03 - np.abs(th)) * rr)
        return d * .8
    return f, top


def skull(q, jaw=(.092, .090, .095), chin=(.034, .030, .026), nose=(.016, .022, .024), wide=1., ears=.016, drop=0.):
    """A head. The face is painted on, but the nose is there: it is most of who somebody is from the side."""
    d = ell(q, (0, .012, .03), (.132 * wide, .150, .142))
    d = smin(d, ell(q, (0, -.040, -.075 - drop * .5), jaw), .05)
    d = smin(d, ell(q, (0, -.090, -.138 - drop), chin), .045)
    if ears:
        for sx in (1, -1):
            e = smax(ell(q, (sx * .138 * wide, .020, -.012), (ears, .032, .042)), -ell(q, (sx * .150 * wide, .008, -.010), (ears * .7, .018, .024)), .008)
            d = smin(d, e, .01)
    d = smin(d, ell(q, (0, -.158, -.040), nose), .02)
    return smin(d, cone(q, (0, -.135, .012), (0, -.155, -.034), .010, .014), .02)


def head(k, neck=True, **kw):
    b, s = k.b, k.b.w['hs']
    k.head('skull', lambda q: skull(q, **kw), ((-.2, -.24, -.24), (.2, .2, .2)), b.w['skin'], min(k.res, .007), True)
    if neck:
        n = b.w['nk']
        k.add(lambda P: cone(P, b.neck - b.up * .05, b.hc + b.RH @ V(0, .03, -.09) * s, n * 1.05, n), [b.neck, b.hc], .14, b.w['skin'])


def tufts(L, base=None, k=.018):
    """Hair as fat locks: each a run of points with a thickness."""
    def f(q):
        d = base(q) if base else None
        for pts in L:
            for (a, ra), (c, rc) in zip(pts, pts[1:]):
                e = cone(q, a, c, ra, rc)
                d = e if d is None else smin(d, e, k)
        return d
    return f


def cap(q, r=.012, cut=(0, -.185, -.075), cr=(.128, .135, .150)):
    return smax(ell(q, (0, .014, .036), (.132 + r, .150 + r, .144 + r)), -ell(q, cut, cr), .02)


# ---------------------------------------------------------------- the wedge
def breaker(k, clip):
    b, r = k.b, k.res
    limbs(k, 'navy')
    boots(k, 'ink', .50, 'red', 'char')
    hands(k, 'banana', 'banana', 1.35, .26, clip == 'point')
    body = trunk(k, (.205, .140, .165), (.140, .115, .14), (.135, .115, .10), .098)
    k.add(lambda P: smin(sleeves(k, P, 0, .9), cone(P, b.shL, b.shR, .092, .092), .05), [b.shL, b.shR, b.elL, b.elR, b.hL, b.hR], .13, 'deep')
    for sh, el, w, _, sd in b.arms():   # a band of ink round the big arm
        c = sh + (el - sh) * .62
        k.add(lambda P: np.maximum(cone(P, sh, el, .1015, .0875), np.abs((P - c) @ unit(el - sh)) - .013), [c], .12, 'ice')

    def vest(P):
        d = body(P) - .012
        q = (P - b.chest) @ b.Rt
        for c in (b.shL, b.shR):
            d = smax(d, -(np.sqrt(((P - c - b.up * .01) ** 2).sum(-1)) - .118), .01)
        return np.maximum(d, np.maximum(q[..., 2] - .045, -.185 - q[..., 2]))
    k.add(body, [b.pel, b.chest, b.neck], .30, 'char')
    k.add(vest, [b.chest, b.pel + b.up * .15], .30, 'orange')
    at = lambda *q: b.chest + b.Rt @ V(*q)
    # What is left of a diving suit: the brass collar, and its bolts.
    def flat(P):
        q = (P - b.chest) @ b.Rt
        return np.stack([q[..., 0], q[..., 1] / .86, q[..., 2]], -1)

    def yoke(P):
        q = flat(P)
        t = np.clip((q[..., 2] - .035) / .115, 0, 1)
        R = .262 - .135 * t ** .75
        return np.maximum(np.hypot(q[..., 0], q[..., 1]) - R, np.maximum(.030 - q[..., 2], q[..., 2] - .150)) * .8
    k.add(yoke, [b.chest], .29, 'wood')
    k.add(lambda P: tor(flat(P), (0, 0, .038), (0, 0, 1), .256, .020), [b.chest], .30, 'wood')
    k.add(lambda P: tor(flat(P), (0, 0, .150), (0, 0, 1), .118, .026), [b.chest], .22, 'wood')
    for i in range(10):
        a = i * math.pi / 5 + .31
        c = at(math.sin(a) * .200, -math.cos(a) * .172, .098)
        k.add(lambda P: ell(P, c, (.019,) * 3), [c], .03, 'banana', min(r, .008))
    belt = b.pel + b.up * .075
    k.add(lambda P: tor(P, belt, b.up, .132, .022, 1.5), [belt], .19, 'ink')
    k.add(lambda P: box(P, belt + b.Rh @ V(0, -.140, 0), V(.040, .016, .032), b.Rt, .008), [belt], .22, 'banana')
    head(k, jaw=(.108, .092, .098), chin=(.058, .036, .034), nose=(.021, .024, .022), wide=1.02)
    L = []   # a wave, about to break
    for x in (-.030, 0, .030):
        for i in range(7):
            t = i / 6
            y, g = -.105 + .285 * t, 1 - abs(x) * 4
            z = .150 - .15 * t * t
            L.append([((x, y, z), .040), ((x * .9, y - .012, z + .095 * g), .036), ((x * .6, y - .065, z + .165 * g), .026), ((x * .3, y - .125, z + .160 * g), .004)])
    k.head('crest', tufts(L, None, .012), ((-.10, -.30, -.12), (.10, .30, .40)), 'ice')
    k.head('ring', lambda q: tor(q, (.150, .012, -.062), (1, 0, 0), .020, .006), ((.11, -.03, -.11), (.18, .05, -.02)), 'banana', min(r, .006))
    c = b.hR + b.RR @ V(0, 0, .040) * b.w['hand']
    if clip in ('grab', 'stagger'):   # out of the way of whoever she has hold of
        c = b.hL + b.RL @ V(0, 0, .040) * b.w['hand']
        d = unit(V(.35, .75, -.55)) if clip == 'grab' else unit(V(.5, .3, .8))
        a, e = c - d * .40, c + d * .55
        s = V(0, 0, -1) if clip == 'grab' else V(0, 1, 0)
    elif clip == 'shoot':
        d = unit(b.hL - b.hR)
        u = b.up - (b.up @ d) * d
        u = unit(u)
        c = b.hR + u * .05
        e = c + d * .66
        k.add(lambda P: np.minimum(cyl(P, c - d * .06, e, .032), smin(cone(P, c - d * .04, c - d * .30 - u * .06, .034, .058), cone(P, c, b.hR - u * .02, .030, .026), .02)), [c, e, c - d * .34], .11, 'char')
        k.add(lambda P: np.minimum(cyl(P, c + d * .04 - u * .07, c + d * .32 - u * .07, .040), cyl(P, e - d * .05, e, .046)), [c, e], .13, 'wood')
        k.add(lambda P: np.minimum(cone(P, e, e + d * .20, .012, .012), cone(P, e + d * .12, e + d * .28, .052, .003)), [e, e + d * .3], .08, 'steel')
        return
    if clip in ('grab', 'stagger'):
        pass
    elif clip in ('swing', 'brace'):
        d = unit(b.hL - b.hR)
        a, e = b.hR - d * .30, b.hL + d * .55
        s = V(0, -1, 0)
    elif clip in ('idle', 'walk', 'use', 'crouch', 'cheer', 'point'):   # over her shoulder
        o = b.shR + b.up * .105 + b.Rs @ V(-.02, .02, 0)
        d = unit(o - c) if clip in ('idle', 'walk') else unit(V(-.22, .10, 1))
        a, e = c - d * .26, c + d * .86
        s = V(0, 1, 0) if clip in ('idle', 'walk') else V(0, -1, 0)
    elif clip == 'down':
        d = unit(V(-.9, -.5, .04))
        a, e = V(-.02, -.30, .03), V(-.02, -.30, .03) + d * .95
        s = V(0, 0, 1)
    else:
        d = unit(V(-.12, -1, .42))
        a, e = c - d * .52, c + d * .60
        s = V(0, 0, 1)
    s = unit(s - (s @ d) * d)
    n = np.cross(d, s)
    # A fire axe, more or less: she took it off the wall.
    k.add(lambda P: cyl(P, a, e, .021), [a, e], .05, 'wood')
    m = e - d * .085

    def blade(P):
        q = np.stack([(P - m) @ s, (P - m) @ d, (P - m) @ n], -1)
        w = .042 + .30 * np.clip(q[..., 0], 0, .3)
        x = np.maximum(np.abs(q[..., 1] + .25 * q[..., 0] ** 2) - w, np.maximum(q[..., 0] - .185 + 2.2 * q[..., 1] ** 2, -q[..., 0] - .055))
        p = np.maximum(np.abs(q[..., 1]) - (.040 - .26 * np.clip(-q[..., 0] - .03, 0, .15)), np.maximum(q[..., 0], -q[..., 0] - .18))
        return np.maximum(np.minimum(x, p), np.abs(q[..., 2]) - np.maximum(.028 - .10 * np.abs(q[..., 0]), .008)) * .9
    k.add(blade, [m], .23, 'red', min(r, .010))


# ---------------------------------------------------------------- the bell
def splicer(k, clip):
    b, r = k.b, k.res
    limbs(k, 'slate', below=.27 if clip in ('idle', 'walk', 'use', 'point', 'grab') else 9.)
    boots(k, 'mag', .62, 'ink', 'pink')
    hands(k, 'char', None, point=clip == 'point')
    body = trunk(k, (.125, .100, .13), (.12, .10, .12), (.11, .10, .09), .06)
    low = clip in ('kneel', 'crouch', 'down')
    sway = b.p.get('sway', (0, .03))
    if clip == 'down':
        k.add(lambda P: smin(body(P) - .035, sleeves(k, P, 0, .8) - .022, .05), [b.pel, b.chest, b.shL, b.shR, b.elL, b.elR, b.hL, b.hR], .18, 'banana')
        k.add(lambda P: np.maximum(np.minimum(cone(P, b.hipL, b.knL, .15, .13), cone(P, b.hipR, b.knR, .15, .13)), -(P[..., 2] - .02)), [b.hipL, b.hipR, b.knL, b.knR], .17, 'banana')
    else:
        hem = max(b.pel[2] - .24, .13) if low else .235
        top = b.neck[2] + .01

        def coat(P):
            t = np.clip((top - P[..., 2]) / (top - hem), 0, 1)
            cx = b.neck[0] * (1 - t) + (b.pel[0] + sway[0]) * t
            cy = b.neck[1] * (1 - t) + (b.pel[1] + sway[1]) * t
            x, y = P[..., 0] - cx, (P[..., 1] - cy) / .88
            th, rr = np.arctan2(x, -y), np.hypot(x, y)
            R = .075 + .270 * t ** .62 + .030 * t * t + .016 * t * np.sin(th * 5 + .6)
            d = np.maximum(np.abs(rr - R) - .013, np.maximum(P[..., 2] - top, hem + .018 * np.cos(th * 3) - P[..., 2])) * .75
            s = sleeves(k, P, .1, .74) - .020
            return smin(d, s, .05)
        k.add(coat, [b.neck, V(.36, .34, hem), V(-.36, -.34, hem), b.elL, b.elR, b.hL, b.hR], .10, 'banana')
        # The stripe that was somebody's idea of safe.
        z1 = hem + .085

        def stripe(P):
            return np.maximum(coat(P) - .004, np.abs(P[..., 2] - z1) - .021)
        k.add(stripe, [V(.36, .36, z1), V(-.36, -.36, z1)], .06, 'ice')
        for i in range(3):   # toggles
            z = top - .15 - .115 * i
            t = (top - z) / (top - hem)
            y = (b.neck[1] * (1 - t) + (b.pel[1] + sway[1]) * t) - .88 * (.075 + .270 * t ** .62 + .030 * t * t) - .008
            x = b.neck[0] * (1 - t) + b.pel[0] * t
            if z > hem + .13:
                k.add(lambda P: cone(P, (x - .035, y, z), (x + .035, y, z), .013, .013), [V(x, y, z)], .06, 'violet', min(r, .008))
    for sh, el, w, _, sd in b.arms():
        u = unit(w - el)
        c = el + (w - el) * .74
        k.add(lambda P: tor(P, c, u, .072, .016, 1.5), [c], .11, 'ice')
    n = b.neck + b.up * .005
    k.add(lambda P: tor(P, n, b.up + b.Rs @ V(0, -.3, 0), .092, .042), [n], .17, 'banana')
    head(k, jaw=(.092, .085, .078), chin=(.026, .024, .020), nose=(.016, .020, .017), wide=1.04)
    L = []
    for i, x in enumerate(np.linspace(-.12, .12, 6)):
        L.append([((x * .8, -.09, .13), .040), ((x, -.160, .080), .032), ((x * 1.12 + .010, -.172, .022 + .016 * (i % 2)), .005)])
    for th in np.linspace(65, 295, 10):
        a = math.radians(th)
        s, c = math.sin(a), math.cos(a)
        L.append([((.12 * s, -.125 * c + .01, .05), .048), ((.170 * s, -.175 * c + .01, -.04), .044), ((.205 * s, -.215 * c + .01, -.135), .006)])
    k.head('mop', tufts(L, lambda q: cap(q, .012)), ((-.26, -.24, -.20), (.26, .28, .26)), 'violet')
    # The sou'wester. It was made for somebody else.
    tilt = rot(0, -9, 0)

    def hat(q):
        q = (q - V(0, .015, .098)) @ tilt
        x, y, z = q[..., 0], q[..., 1], q[..., 2]
        rr = np.hypot(x, y)
        th = np.arctan2(x, -y)
        back = .5 - .5 * np.cos(th)
        rim = .205 + .085 * back
        zr = -.006 - .30 * np.maximum(rr - .15, 0) * (.55 + back) + .010 * np.sin(th * 4)
        d = np.maximum(np.abs(z - zr) - .012, rr - rim)
        dome = np.maximum(ell(q, (0, 0, .0), (.168, .178, .150)), -z - .01)
        return smin(d, dome, .03) * .85
    k.head('hat', hat, ((-.33, -.30, -.10), (.33, .36, .29)), 'banana')
    for a in (-1, 0, 1):
        k.head(f'seam{a}', lambda q: np.maximum(hat(q) - .006, np.maximum(np.abs(q[..., 0] - a * (.085 + .1 * (q[..., 2] - .1))) - .006, .115 - q[..., 2])), ((-.33, -.30, .08), (.33, .36, .30)), 'orange', min(r, .007))
    for sx in (1, -1):
        c, n_ = (sx * .068, -.172, .142), (sx * .22, -1, .35)
        k.head(f'goggle{sx}', lambda q: tor(q, c, n_, .050, .015), ((-.2, -.26, .04), (.2, -.08, .25)), 'char', min(r, .008))
        k.head(f'lens{sx}', lambda q: ell(q, (sx * .068, -.170, .142), (.048, .022, .048)), ((-.2, -.26, .04), (.2, -.08, .25)), 'cyan', min(r, .008))
    # A drum of cable on their back, and the end of it in their hands.
    at = lambda *q: b.chest + b.Rt @ V(*q)
    bk, bn = at(0, .255, -.09), b.Rt[:, 0]
    k.add(lambda P: np.minimum(cyl(P, bk - bn * .125, bk - bn * .098, .175), cyl(P, bk + bn * .098, bk + bn * .125, .175)), [bk], .24, 'char')
    k.add(lambda P: cyl(P, bk - bn * .10, bk + bn * .10, .140) + .007 * np.abs(np.sin(((P - bk) @ bn) * 150)), [bk], .20, 'mag')
    k.add(lambda P: cyl(P, bk - bn * .145, bk + bn * .145, .032), [bk], .17, 'steel')
    if clip in ('idle', 'walk', 'kneel', 'crouch'):
        a, e = b.hL + b.RL @ V(0, 0, .05), b.hR + b.RR @ V(0, 0, .05)
        m = (a + e) / 2 - V(0, .03, .13)
        g = [a, a * .4 + m * .6, e * .4 + m * .6, e]
        g = [g[0], (g[0] + g[1]) / 2 - V(0, 0, .03), (g[1] + g[2]) / 2 - V(0, 0, .02), (g[2] + g[3]) / 2 - V(0, 0, .03), g[3]]
        k.add(lambda P: np.minimum.reduce([cone(P, p, q, .013, .013) for p, q in zip(g, g[1:])]), g, .04, 'mag', min(r, .008))
        for p, q in ((a, V(.02, -.05, .06)), (e, V(-.02, -.05, .06))):
            k.add(lambda P: cone(P, p, p + q, .016, .010), [p], .09, 'steel', min(r, .008))


# ---------------------------------------------------------------- the stick
def medic(k, clip):
    b, r = k.b, k.res
    limbs(k, 'char')
    boots(k, 'mag', .30, 'ink', None, 1.)
    hands(k, 'cyan', 'cyan', 1.05, .24, clip == 'point')
    body = trunk(k, (.130, .092, .135), (.085, .076, .12), (.108, .088, .09), .052)
    k.add(body, [b.pel, b.chest, b.neck], .19, 'mag')
    q3 = lambda P: (P - b.chest) @ b.Rt
    low = clip in ('kneel', 'crouch')
    if clip != 'down':
        hem = max(b.pel[2] - .42, .05) if low else .44 if clip == 'run' else .30
        sway = (0, .30) if clip == 'run' else b.p.get('sway', (0, .05))
        sk, top = skirt(k, .10, hem, .100, .235, 1.0, 5, sway, .022)
        k.add(sk, [top, V(.34, .62, hem), V(-.34, -.34, hem)], .03, 'white')
    else:
        k.add(lambda P: np.maximum(np.minimum(cone(P, b.hipL, b.knL, .10, .085), cone(P, b.hipR, b.knR, .10, .085)), -P[..., 2] + .01), [b.hipL, b.hipR, b.knL, b.knR], .13, 'white')

    def coat(P):
        d = smin(body(P) - .016, sleeves(k, P, 0, .86) - .008, .04)
        q = q3(P)
        ux = np.abs(q[..., 0])
        d = np.maximum(d, -np.maximum(ux - (.012 + .30 * np.clip(q[..., 2] + .13, 0, 1)), q[..., 1] + .02))
        return np.maximum(d, -((P - b.pel) @ b.up) + .0)
    k.add(coat, [b.pel, b.chest, b.neck, b.shL, b.shR, b.elL, b.elR, b.hL, b.hR], .12, 'white')
    # The collar: it goes up, and nobody has ever told her it does not have to.
    c0 = b.neck + b.up * -.02

    def collar(P):
        q = (P - c0) @ b.Rt
        t = np.clip(q[..., 2] / .21, 0, 1)
        x, y = q[..., 0], (q[..., 1] - .055 * t) / .92
        th, rr = np.arctan2(x, -y), np.hypot(x, y)
        R = .078 + .105 * t ** 1.2
        hi = .03 + .20 * np.clip((np.abs(th) - .55) / 1.1, 0, 1) ** .8 - .035 * np.clip((np.abs(th) - 2.2) / .94, 0, 1)
        d = np.maximum(np.abs(rr - R) - .009, np.maximum(q[..., 2] - hi, -q[..., 2]))
        return np.maximum(d, (.55 - np.abs(th)) * rr) * .75
    k.add(collar, [c0, c0 + b.up * .22], .22, 'white', min(r, .010))
    belt = b.pel + b.up * .10
    k.add(lambda P: tor(P, belt, b.up, .092, .018, 1.7), [belt], .14, 'cyan')
    head(k, jaw=(.078, .080, .092), chin=(.024, .024, .030), nose=(.013, .028, .016), wide=.93, drop=.018)
    # The hair: straight up, and struck by lightning once.
    def hive(q):
        z = q[..., 2]
        lean = V(0, .10, 0)
        d = cap(q, .016, (0, -.180, -.085), (.118, .125, .155))
        for i in range(5):
            t = i / 4
            c = (0, .030 + .062 * t, .120 + .245 * t)
            d = smin(d, ell(q, c, (.158 - .058 * t * t, .150 - .050 * t * t, .078 - .008 * t)), .012)
        return d
    k.head('hive', hive, ((-.21, -.21, -.18), (.21, .28, .50)), 'mag')
    k.head('streak', lambda q: np.maximum(hive(q) - .005, np.maximum(np.abs(q[..., 0] - .055 - .055 * np.sin(q[..., 2] * 14 + .3)) - .026, np.maximum(q[..., 1] - .05, .06 - q[..., 2]))), ((-.21, -.21, -.05), (.21, .28, .50)), 'ice', min(r, .007))
    for sx in (1, -1):   # the arms of her glasses; `sheets.py` paints the rest
        k.head(f'arm{sx}', lambda q: cone(q, (sx * .098, -.132, .018), (sx * .136, .0, .008), .005, .005), ((-.2, -.24, -.10), (.2, .04, .10)), 'ink', min(r, .006))
    k.head('drops', lambda q: np.minimum(ell(q, (.137, -.005, -.082), (.014, .014, .024)), ell(q, (-.137, -.005, -.082), (.014, .014, .024))), ((-.18, -.05, -.13), (.18, .04, -.04)), 'cyan', min(r, .007))
    # The bag, and the thing out of the bag.
    c = b.pel + b.Rh @ V(-.185, .03, -.07)
    if clip == 'down':
        c = V(-.42, .12, .09)
    R = b.Rh @ rot(90)
    k.add(lambda P: box(P, c, V(.115, .050, .085), R, .024), [c], .16, 'orange')
    k.add(lambda P: np.minimum(box(P, c, V(.018, .056, .052), R, .004), box(P, c, V(.052, .056, .018), R, .004)), [c], .12, 'white', min(r, .008))
    if clip != 'down':
        k.add(lambda P: np.minimum(cone(P, c + V(0, 0, .07), b.chest + b.Rt @ V(.02, -.112, -.02), .012, .012), cone(P, b.chest + b.Rt @ V(.02, -.112, -.02), b.shL + b.up * .058, .012, .012)), [c, b.shL, b.chest], .15, 'orange')
    if clip in ('idle', 'walk', 'stagger', 'point', 'cheer', 'run', 'crouch'):   # a needle, held like a cigarette
        h = b.hL + b.RL @ V(-.02, -.03, .05)
        d = unit(V(.25, -.25, 1)) if clip != 'run' else unit(b.RL[:, 2] + V(0, 0, .6))
        k.add(lambda P: np.minimum(cyl(P, h, h + d * .115, .021), np.minimum(cyl(P, h - d * .06, h, .008), cyl(P, h - d * .066, h - d * .055, .022))), [h, h + d * .1], .08, 'ice', min(r, .007))
        k.add(lambda P: cyl(P, h + d * .015, h + d * .075, .0235), [h, h + d * .1], .05, 'red', min(r, .007))
        k.add(lambda P: cone(P, h + d * .11, h + d * .205, .007, .002), [h + d * .11, h + d * .2], .03, 'steel', min(r, .006))


# ---------------------------------------------------------------- the barrel
def captain(k, clip):
    b, r = k.b, k.res
    limbs(k, 'white')
    boots(k, 'ink', .44, None, 'char')
    hands(k, 'white', None, point=clip == 'point')
    body = trunk(k, (.215, .165, .175), (.235, .215, .205, -.035), (.185, .165, .12), .098)

    def coat(P):
        d = smin(body(P), sleeves(k, P, 0, .90), .045)
        return np.maximum(d, -((P - b.pel) @ b.up) - .085)
    if clip != 'down':
        sk, top = skirt(k, -.02, b.pel[2] - (.16 if clip in ('kneel', 'crouch') else .20), .200, .245, .10, 6, b.p.get('sway', (0, .02)), .010, .92)
        k.add(sk, [top, V(b.pel[0] + .30, b.pel[1] + .30, b.pel[2] - .2), V(b.pel[0] - .3, b.pel[1] - .3, b.pel[2] - .2)], .03, 'navy')
    k.add(coat, [b.pel, b.chest, b.neck, b.shL, b.shR, b.elL, b.elR, b.hL, b.hR], .27, 'navy')
    at = lambda *q: b.chest + b.Rt @ V(*q)

    def on(x, z):
        """The front of him, at a height."""
        o, d = at(x, -.45, z), b.Rt @ V(0, 1, 0)
        t = np.linspace(0, .5, 200, dtype=np.float32)
        s = coat(o + t[:, None] * d)
        return o + d * t[np.argmax(s < 0)]
    for sx in (1, -1):   # two rows, on a slant
        for i in range(4):
            c = on(sx * (.105 - .014 * i), .03 - .088 * i)
            k.add(lambda P: ell(P, c, (.022, .016, .022)), [c], .04, 'banana', min(r, .008))
    for sh, el, w, _, sd in b.arms():
        c = sh + b.up * .088
        k.add(lambda P: ell((P - c) @ b.Rt, (sd * .02, 0, 0), (.088, .088, .024)), [c], .13, 'banana')
        for i in range(7):   # a fringe
            a = math.radians(-75 + 25 * i)
            p = c + b.Rt @ V(sd * (.02 + .078 * math.cos(a)), .078 * math.sin(a), -.004)
            k.add(lambda P: cone(P, p, p + b.Rt @ V(sd * .012, 0, -.050), .015, .012), [p], .08, 'banana', min(r, .009))
        u = unit(w - el)
        for t in (.60, .73):   # rings on his cuffs
            p = el + (w - el) * t
            q0, q1 = b.w['limb'][1], b.w['limb'][2]
            k.add(lambda P: np.maximum(cone(P, el, w, q0 + .006, q1 + .007), np.abs((P - p) @ u) - .011), [p], .10, 'banana', min(r, .009))
    head(k, jaw=(.110, .098, .090), chin=(.040, .034, .026), nose=(.036, .040, .034), wide=1.10, ears=.018)
    # A beard you could lose a boat in.
    L = []
    for i, x in enumerate((-.145, -.098, -.050, 0, .050, .098, .145)):
        g = 1 - (x / .19) ** 2
        L.append([((x * .92, -.075 - .040 * g, -.075), .042), ((x * 1.10, -.120 - .055 * g, -.165 - .02 * g), .046), ((x * .95, -.135 - .045 * g, -.225 - .06 * g), .034), ((x * .80 + .018 * (-1) ** i, -.165 - .05 * g, -.262 - .075 * g), .004)])
    for sx in (1, -1):
        L.append([((sx * .148, .005, .02), .026), ((sx * .150, -.030, -.06), .040), ((sx * .135, -.075, -.12), .042)])
        L.append([((sx * .13, .06, .05), .045), ((sx * .125, .12, -.04), .045), ((sx * .06, .14, -.07), .045)])
        L.append([((sx * .07, .13, .07), .05), ((sx * .06, .15, .0), .05), ((sx * .03, .165, -.10), .02)])
    k.head('beard', tufts(L, None, .010), ((-.24, -.30, -.38), (.24, .24, .12)), 'grey')
    L = [[((sx * .008, -.188, -.074), .022), ((sx * .062, -.192, -.092), .027), ((sx * .125, -.170, -.080), .018), ((sx * .165, -.150, -.045), .003)] for sx in (1, -1)]
    k.head('tache', tufts(L), ((-.21, -.25, -.16), (.21, -.10, .0)), 'white')

    def crown(q):
        z = q[..., 2]
        d = smax(ell(q, (0, .000, .190), (.255, .245, .075)), -(z - .125), .02)
        return smin(d, cyl(q, (0, .008, .08), (0, .008, .16), .168), .03)
    k.head('cap', crown, ((-.29, -.29, .06), (.29, .29, .30)), 'white')
    k.head('band', lambda q: cyl(q, (0, .008, .074), (0, .008, .128), .176, .008), ((-.21, -.21, .04), (.21, .22, .15)), 'ink')
    k.head('peak', lambda q: np.maximum(np.maximum(ell(q, (0, -.115, .088), (.155, .150, .050)), -ell(q, (0, -.10, .062), (.150, .150, .050))), q[..., 1] + .10), ((-.20, -.30, .0), (.20, -.06, .16)), 'ink', min(r, .008))
    k.head('badge', lambda q: np.minimum(ell(q, (0, -.205, .158), (.036, .020, .036)), np.minimum(ell(q, (.045, -.200, .150), (.024, .014, .014)), ell(q, (-.045, -.200, .150), (.024, .014, .014)))), ((-.10, -.25, .10), (.10, -.15, .21)), 'banana', min(r, .008))
    # He is not allowed to light it down here.
    k.head('pipe', lambda q: np.minimum(cone(q, (-.045, -.185, -.108), (-.105, -.275, -.128), .010, .012), smax(cone(q, (-.112, -.285, -.140), (-.118, -.292, -.082), .028, .034), -cone(q, (-.114, -.288, -.10), (-.118, -.292, -.05), .018, .024), .004)), ((-.19, -.36, -.19), (.0, -.15, -.02)), 'brown', min(r, .007))


# ---------------------------------------------------------------- the lollipop
def signals(k, clip):
    b, r = k.b, k.res
    limbs(k, 'violet', .20)
    boots(k, 'white', .3, 'ink')
    for h, kn, f, R, sd in b.legs():   # flares
        u = unit(f - kn)
        a, e = kn + (f - kn) * .10, f + u * .035
        if e[2] < .045:
            e = f + u * max((f[2] - .045) / max(-u[2], .2), 0)
        k.add(lambda P: np.maximum(cone(P, a, e, .064, .152 if clip != 'down' else .12), np.maximum((P - e) @ u, -((P - a) @ u))), [a, e], .17, 'violet')
        k.add(lambda P: np.maximum(cone(P, a, e, .069, .157 if clip != 'down' else .125), np.maximum((P - e) @ u + .012, -((P - e) @ u) - .040)), [e], .20, 'mag')
    hands(k, 'brown', point=clip == 'point')
    body = trunk(k, (.130, .098, .130), (.098, .086, .12), (.128, .108, .09), .056)

    def top(P):
        d = smin(body(P), sleeves(k, P, 0, .92), .035)
        return np.maximum(d, -((P - b.pel) @ b.up) + .015)
    box_ = [b.pel, b.chest, b.neck, b.shL, b.shR, b.elL, b.elR, b.hL, b.hR]
    k.add(top, box_, .13, 'lav')
    for i, (z, ink) in enumerate(((-.005, 'orange'), (-.050, 'banana'), (-.095, 'mag'))):   # it was that decade
        k.add(lambda P: np.maximum(body(P) - .006, np.abs((P - b.chest) @ b.up - z) - .0225), [b.chest + b.up * z], .17, ink, min(r, .010))
    n = b.neck + b.up * .035
    k.add(lambda P: smin(tor(P, n, b.up, .054, .026, 1.3), tor(P, n - b.up * .03, b.up, .062, .026), .02), [n], .11, 'lav')
    belt = b.pel + b.up * .035
    k.add(lambda P: tor(P, belt + b.Rh @ V(.0, 0, 0), b.up + b.Rh @ V(.16, 0, 0), .122, .020, 1.6), [belt], .19, 'ink')
    k.add(lambda P: tor(P, belt + b.Rh @ V(0, -.125, 0), b.Rh @ V(0, 1, .1), .030, .010), [belt], .19, 'banana', min(r, .008))
    head(k, jaw=(.086, .084, .084), chin=(.030, .026, .024), nose=(.018, .020, .017), wide=.98)

    def afro(q):
        n_ = .010 * (np.sin(q[..., 0] * 47) * np.sin(q[..., 1] * 43 + 1) * np.sin(q[..., 2] * 45 + 2))
        d = ell(q, (0, .055, .095), (.262, .235, .232)) + n_
        return smax(d, -ell(q, (0, -.225, -.045), (.150, .185, .165)), .02)
    k.head('afro', afro, ((-.30, -.22, -.18), (.30, .32, .36)), 'ink')
    # The band goes over all of it, and it has left a dent.
    k.head('band', lambda q: np.maximum(np.minimum(tor(q, (0, .010, .075), (0, 1, 0), .268, .015), tor(q, (0, .010, .075), (0, 1, 0), .262, .020)), -(q[..., 2] - .0)), ((-.32, -.06, -.02), (.32, .08, .38)), 'steel')
    for sx in (1, -1):
        k.head(f'can{sx}', lambda q: cyl(q, (sx * .165, -.005, .0), (sx * .262, -.005, .0), .082, .018), ((-.30, -.12, -.12), (.30, .12, .12)), 'orange')
        k.head(f'pad{sx}', lambda q: cyl(q, (sx * .255, -.005, .0), (sx * .280, -.005, .0), .050, .010), ((-.31, -.09, -.09), (.31, .09, .09)), 'banana')
    k.head('mic', lambda q: np.minimum(np.minimum(cone(q, (.215, -.06, -.05), (.155, -.185, -.112), .009, .008), cone(q, (.155, -.185, -.112), (.060, -.212, -.116), .008, .008)), ell(q, (.048, -.212, -.116), (.026, .018, .018))), ((-.02, -.27, -.17), (.27, .0, .0)), 'char', min(r, .008))
    k.head('aerial', lambda q: cone(q, (-.262, .0, .06), (-.330, .04, .44), .010, .006), ((-.38, -.04, .03), (-.22, .09, .48)), 'steel', min(r, .009))
    k.head('bobble', lambda q: ell(q, (-.333, .042, .455), (.030,) * 3), ((-.39, -.02, .40), (-.28, .10, .51)), 'red', min(r, .009))
    for sx in (1, -1):
        k.head(f'hoop{sx}', lambda q: tor(q, (sx * .135, -.03, -.125), (1, .3 * sx, 0), .038, .007), ((-.20, -.10, -.19), (.20, .04, -.06)), 'banana', min(r, .007))


# ---------------------------------------------------------------- the brick
def engineer(k, clip):
    b, r = k.b, k.res
    legs = limbs(k, 'blue', .10)
    boots(k, 'brown', .30, 'ink')
    hands(k, 'orange', 'orange', 1.30, .22, clip == 'point')
    body = trunk(k, (.215, .160, .170), (.215, .190, .185, -.02), (.190, .160, .12), .100)
    pts = [b.pel, b.chest, b.neck, b.shL, b.shR, b.elL, b.elR, b.hL, b.hR]
    k.add(lambda P: smin(body(P) - .002, sleeves(k, P, 0, -.05) + .002, .04), pts, .25, 'white')
    k.add(lambda P: sleeves(k, P, 0, .95) + .012, [b.shL, b.shR, b.elL, b.elR, b.hL, b.hR], .12, 'tan')
    q3 = lambda P: (P - b.chest) @ b.Rt

    def dungarees(P):
        d = body(P) - .012
        q = q3(P)
        x, z = np.abs(q[..., 0]), q[..., 2]
        front = np.maximum(z + .01, x - .135)
        strap = np.maximum(np.abs(x - .115) - .027, z - .3)
        bib = np.where(q[..., 1] < 0, np.minimum(np.maximum(front, z + .01), strap), np.minimum(z + .10, strap))
        return np.maximum(d, np.minimum(bib, z + .17))
    k.add(dungarees, [b.pel, b.chest, b.neck], .27, 'blue')

    def on(x, z, out=0.):
        o, d = b.chest + b.Rt @ V(x, -.45, z), b.Rt @ V(0, 1, 0)
        t = np.linspace(0, .5, 200, dtype=np.float32)
        return o + d * (t[np.argmax(dungarees(o + t[:, None] * d) < 0)] - out)
    for sx in (1, -1):
        c = on(sx * .112, -.030)
        k.add(lambda P: ell(P, c, (.023, .014, .023)), [c], .04, 'banana', min(r, .008))
    c = on(0, -.115)
    k.add(lambda P: np.maximum(dungarees(P) - .012, box(P, c, V(.075, .10, .050), b.Rt, .012)), [c], .13, 'navy', min(r, .010))
    k.add(lambda P: np.minimum(cone(P, c + b.Rt @ V(-.03, -.012, .02), c + b.Rt @ V(-.035, -.016, .105), .010, .010), cone(P, c + b.Rt @ V(.02, -.012, .02), c + b.Rt @ V(.024, -.016, .085), .013, .013)), [c], .13, 'red', min(r, .008))
    belt = b.pel + b.up * .055
    head(k, jaw=(.120, .095, .092), chin=(.062, .036, .028), nose=(.044, .046, .038), wide=1.12, ears=.022)
    L = [[((sx * .010, -.180, -.075), .028), ((sx * .070, -.188, -.098), .040), ((sx * .135, -.165, -.110), .034), ((sx * .185, -.140, -.070), .020), ((sx * .190, -.135, -.030), .003)] for sx in (1, -1)]
    k.head('tache', tufts(L), ((-.24, -.26, -.17), (.24, -.08, .02)), 'brown')
    L = [[((sx * .148, .0, .05), .026), ((sx * .152, -.02, -.03), .030), ((sx * .142, -.045, -.085), .010)] for sx in (1, -1)]
    L += [[((sx * .10, .12, .03), .05), ((sx * .06, .14, -.04), .05)] for sx in (1, -1)]
    k.head('sides', tufts(L), .23, 'brown')
    # His mask, up, so that he can be cross at you.
    M = rot(0, -40)

    def mask(q, g=0.):
        p = (q - V(0, -.085, .225)) @ M
        return smax(ell(p, (0, 0, 0), (.172 + g, .120 + g, .165 + g)), p[..., 1] - .012, .01)
    k.head('mask', lambda q: np.maximum(mask(q), -ell((q - V(0, -.085, .225)) @ M, (0, .03, 0), (.156, .120, .148))) * .85, ((-.24, -.36, .02), (.24, .20, .46)), 'slate')
    k.head('window', lambda q: np.maximum(mask(q, .010), box((q - V(0, -.085, .225)) @ M, (0, -.12, .035), (.100, .08, .040), None, .010)), ((-.24, -.36, .02), (.24, .20, .46)), 'orange', min(r, .008))
    k.head('glass', lambda q: np.maximum(mask(q, .016), box((q - V(0, -.085, .225)) @ M, (0, -.12, .035), (.080, .08, .024), None, .006)), ((-.24, -.36, .02), (.24, .20, .46)), 'ink', min(r, .008))
    k.head('strap', lambda q: np.minimum(tor(q, (0, .012, .085), (0, .25, 1), .150, .016, 1.6), np.minimum(cyl(q, (.140, -.01, .090), (.178, -.01, .090), .034), cyl(q, (-.178, -.01, .090), (-.140, -.01, .090), .034))), .22, 'char')
    # The spanner is for the big nut. There is one nut that big.
    c = b.hR + b.RR @ V(0, 0, .040) * b.w['hand']
    if clip in ('idle', 'walk'):
        o = b.shR + b.up * .105 + b.Rs @ V(-.02, .03, 0)
        d = unit(o - c)
    elif clip == 'down':
        c, d = V(-.40, -.20, .04), unit(V(-.4, -1, 0))
    elif clip in ('grab', 'stagger'):
        c = b.hL + b.RL @ V(0, 0, .040) * b.w['hand']
        d = unit(V(.35, .7, .6))
    elif clip in ('point', 'run', 'swing'):
        d = unit(V(-.1, -.5, 1))
    elif clip == 'use':
        d, c = unit(V(-.15, .1, 1)), b.pel + b.Rh @ V(-.27, .10, -.12)
    else:
        d = unit(V(-.35, -.30, .9))
    a, e = c - d * .20, c + d * .62
    s = V(1, 0, 0) - d[0] * d
    s = unit(s)
    if clip in ('idle', 'walk'):
        s = unit(np.cross(d, V(1, 0, 0)))
    n = np.cross(d, s)

    def spanner(P):
        q = np.stack([(P - e) @ s, (P - e) @ d, (P - e) @ n], -1)
        h = np.maximum(np.hypot(q[..., 0], q[..., 1]) - .125, np.abs(q[..., 2]) - .026)
        jaw = np.maximum(np.abs(q[..., 0] - .25 * q[..., 1]) - .052, -q[..., 1] - .012)
        d_ = smax(h, -jaw, .008)
        d_ = smin(d_, np.maximum(cone(P, a, e - d * .06, .030, .036), np.abs(q[..., 2]) - .022), .02)
        t = P - a
        ring = np.maximum(np.abs(np.hypot(t @ s, t @ d) - .052) - .026, np.abs(t @ n) - .022)
        return np.minimum(d_, ring)
    k.add(spanner, [a, e], .16, 'steel', min(r, .010))


BUILD = dict(breaker=breaker, splicer=splicer, medic=medic, captain=captain, signals=signals, engineer=engineer)


def person(name, p, clip, expr, res=.012):
    """Everything somebody is made of: (vertices, normals, triangles, ink, is it a face, own space)."""
    k = Kit(name, Bones(name, p), res, expr)
    BUILD[name](k, clip)
    return k

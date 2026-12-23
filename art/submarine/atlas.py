"""Draws the crew. `python3 atlas.py [who ...]` writes `assets/submarine/cast/*`; `--cover` only the cover, `--look` a proof.

    pip install numpy scipy scikit-image opencv-python-headless moderngl pyoxipng
    xvfb-run -a python3 atlas.py        # any OpenGL 3.3 will do, a software one included

A pixel is not a colour. It is what the printer needs to draw a line at any size:

    R  which costume ink, from 1; 0 is nobody
    G  how lit it is
    B  distance to the edge of the nearest drawn line, .5 at the edge, more inside it
    A  distance to the edge of the outline, .5 at the edge, more inside it

B and A are read between pixels and cut at a half, so a face that fills the screen still has clean
lines. R is only ever read at the middle of a pixel.
"""
import json, math, os, sys, time
from multiprocessing import Pool
import cv2
import numpy as np
import oxipng
import crew
from crew import IDLE, mix, pose

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'assets', 'submarine')
INKS = json.load(open(f'{ROOT}/palettes.json'))['costume']
NO = {k: i + 1 for i, k in enumerate(INKS)}
YAWS = [0, 45, 90, 135, 180]      # the other three are mirrors
TILT, BUST_TILT = 18, 5
UNIT, FINE = .0075, .0024         # metres a pixel, for all of them and for their faces
RIM, OUT, LINE = .022, .0125, .0040     # the light edge, the outline, half an inner line
SPAN = 6                          # pixels of distance either side that B and A can say
SS = 3

# ---------------------------------------------------------------- faces, painted flat
N = 1536
KX, KZ = .40, .40                 # how much of the front of a head the paint covers
LOOKS = {
    'breaker': dict(x=.058, z=.004, w=.034, h=.019, brow='ice', bt=.013, slant=.35, lash=.0085, lips=None, iris='ink'),
    'splicer': dict(x=.060, z=-.006, w=.034, h=.034, brow='violet', bt=.007, slant=0, lash=.0075, lips=None, iris='ink'),
    'medic': dict(x=.054, z=-.002, w=.030, h=.022, brow='mag', bt=.0065, slant=.15, lash=.009, lips='red', iris='ink', lid='violet', brow_up=.020),
    'captain': dict(x=.056, z=.002, w=.024, h=.018, brow='white', bt=.018, slant=.05, lash=.006, lips=None, iris='ink'),
    'signals': dict(x=.060, z=-.002, w=.036, h=.029, brow='ink', bt=.0075, slant=.05, lash=.0095, lips='red', iris='ink', lid='mag'),
    'engineer': dict(x=.060, z=.000, w=.025, h=.018, brow='brown', bt=.017, slant=.25, lash=.006, lips=None, iris='ink'),
}
FACES = ['calm', 'talk', 'grit', 'shout', 'wide', 'glad', 'hurt', 'look', 'shut']


def paint(who, face):
    """Costume inks on the front of a head; 0 where the skin shows."""
    L = LOOKS[who]
    I = np.zeros((N, N), np.uint8)
    px = lambda p: np.stack([(np.asarray(p)[..., 0] / KX + .5) * N, (.5 - (np.asarray(p)[..., 1] + .02) / KZ) * N], -1)
    fill = lambda p, ink: cv2.fillPoly(I, [np.round(px(p) * 16).astype(np.int32)], NO[ink], cv2.LINE_8, 4)

    def disc(x, z, rx, rz, ink, a=0.):
        t = np.linspace(0, 2 * math.pi, 60)
        u, v = rx * np.cos(t), rz * np.sin(t)
        fill(np.stack([x + u * math.cos(a) - v * math.sin(a), z + u * math.sin(a) + v * math.cos(a)], -1), ink)

    def curve(p, n=40):
        """Through every point."""
        from scipy.interpolate import CubicSpline
        p = np.asarray(p, float)
        s = np.r_[0, np.cumsum(np.hypot(*np.diff(p, axis=0).T))]
        return CubicSpline(s, p)(np.linspace(0, s[-1], n))

    def stroke(p, w, ink='ink', taper=(1., 1.)):
        c = curve(p)
        d = np.gradient(c, axis=0)
        n = np.stack([-d[:, 1], d[:, 0]], -1) / (np.hypot(*d.T)[:, None] + 1e-9)
        t = np.linspace(0, 1, len(c))
        h = w / 2 * np.interp(t, [0, .5, 1], [taper[0], 1, taper[1]])[:, None]
        fill(np.concatenate([c + n * h, (c - n * h)[::-1]]), ink)
        for i in (0, -1):
            disc(*c[i], float(h[i, 0]), float(h[i, 0]), ink)

    wide = dict(wide=1.32, shout=1.12, hurt=.5, grit=.72, glad=.80, look=.95).get(face, 1.)
    dx = {'look': -.30}.get(face, 0)
    for s in (1, -1):
        x, z, w, h = L['x'], L['z'], L['w'], L['h'] * wide
        P = lambda p: np.asarray(p, float) * (s, 1) + (s * x, z)
        shut = face in ('hurt', 'shut') or (face == 'glad' and who in ('captain', 'engineer', 'splicer'))
        sl = L['slant'] * (1.5 if face in ('grit', 'shout') else .3 if face in ('wide', 'hurt') else 1)
        t = np.linspace(0, 2 * math.pi, 80)
        c, v = np.cos(t), np.sin(t)
        # Flatter underneath, and cut across the top by however cross they are.
        e = np.stack([w * c, h * np.where(v > 0, v, .78 * v)], -1)
        cut = h * (1.02 - .75 * sl) + sl * .55 * e[:, 0]
        if L.get('lid') and not shut and face != 'wide':
            cut = np.minimum(cut, h * .42)
        full = e.copy()
        e[:, 1] = np.minimum(e[:, 1], cut)
        if shut:
            if face == 'hurt':
                stroke(P([(w, .017), (-w * .5, 0)]), .010, taper=(.6, 1))
                stroke(P([(-w * .5, 0), (w, -.015)]), .010, taper=(1, .6))
            elif face == 'glad':
                stroke(P([(-w, -.004), (0, .014), (w, -.004)]), .010, taper=(.5, .5))
            else:
                if L.get('lid'):
                    fill(P(full), L['lid'])
                stroke(P([(-w, 0), (0, -.010), (w * 1.1, .002)]), .009, taper=(.6, .6))
        else:
            if L.get('lid'):
                fill(P(full * (1.02, 1.10)), L['lid'])
            g = .0032   # a line all the way round, so the white is held in
            fill(P(e * (1 + g / w, 1 + g / h)), 'ink')
            fill(P(e), 'white')
            m = np.zeros_like(I)
            cv2.fillPoly(m, [np.round(px(P(e)) * 16).astype(np.int32)], 1, cv2.LINE_8, 4)
            keep = I.copy()
            r = min(h * (.62 if face != 'wide' else .36), w * .55)
            look = -.12 * s + dx
            disc(s * x + look * w, z - h * .02 + min(0, (cut.min() + cut.max()) / 2 - h * .95) * .35, r, r * 1.12, L['iris'])
            disc(s * x + look * w + r * .34, z + r * .22 + min(0, (cut.min() + cut.max()) / 2 - h * .95) * .35, r * .30, r * .30, 'white')
            I[m == 0] = keep[m == 0]
            top = [(a, min(h * math.sqrt(max(1 - (a / w) ** 2, 0)), h * (1.02 - .75 * sl) + sl * .55 * a, h * .42 if L.get('lid') and face != 'wide' else 9)) for a in np.linspace(-w * .98, w * .98, 12)]
            if L.get('lid'):
                top.append((w * 1.32, top[-1][1] + h * .50))
            stroke(P(top), L['lash'], taper=(.5, .9))
        # Brows do most of the acting.
        up = {'wide': .024, 'glad': .014, 'grit': -.012, 'shout': -.004, 'hurt': .002, 'look': .004, 'talk': .008}.get(face, 0) + L.get('brow_up', 0)
        tip = {'grit': -.020, 'shout': -.022, 'wide': .012, 'hurt': .016, 'glad': .004}.get(face, 0) - .030 * L['slant']
        if face == 'look' and s > 0:
            up += .012
        y = L['h'] * .95 + .015 + up
        b = [(-w * 1.05, y + tip), (0, y + .009 + tip * .3), (w * 1.25, y - .002 - tip * .4)]
        if who in ('captain', 'engineer'):
            stroke(P(b), L['bt'] + .007, 'ink', (.9, .6))
        stroke(P(b), L['bt'], L['brow'], (1.05, .45))
        if L['brow'] != 'ink' and who not in ('captain', 'engineer'):
            pass
    beard = who == 'captain'
    y = {'breaker': -.098, 'splicer': -.088, 'medic': -.108, 'captain': -.120, 'signals': -.092, 'engineer': -.126}[who]
    lip = L['lips']

    def open_(w, h, teeth=True, tongue=True, skew=0.):
        o = curve([(-w, y + .010), (-w * .5, y + .015), (w * .5, y + .015 + skew), (w, y + .010 + skew), (w * .82, y - h * .6), (0, y - h), (-w * .82, y - h * .6), (-w, y + .010)], 90)
        if lip:
            fill((o - (0, y)) * (1.22, 1.20) + (0, y), 'ink')
            fill((o - (0, y)) * (1.16, 1.14) + (0, y), lip)
        fill(o, 'ink')
        m = np.zeros_like(I)
        cv2.fillPoly(m, [np.round(px((o - (0, y)) * .88 + (0, y)) * 16).astype(np.int32)], 1, cv2.LINE_8, 4)
        keep = I.copy()
        if tongue:
            disc(0, y - h * 1.02, w * .62, h * .50, 'red')
        if teeth:
            fill([(-w, y + .02), (w, y + .02), (w, y + .002), (-w, y + .002)], 'white')
        I[m == 0] = keep[m == 0]
    if face in ('calm', 'look', 'shut'):
        k = {'breaker': (.006, -.004), 'splicer': (-.002, -.002), 'medic': (.010, .0), 'signals': (.008, .006), 'engineer': (-.006, -.006)}.get(who, (0, 0))
        w = {'breaker': .040, 'medic': .026, 'signals': .030, 'splicer': .020, 'engineer': .03}.get(who, .03)
        if lip:
            fill(curve([(-w, y + k[1] * .5), (-w * .4, y + .012), (0, y + .008), (w * .4, y + .012), (w, y + k[0]), (w * .4, y - .012), (-w * .4, y - .013), (-w, y + k[1] * .5)], 80), 'ink')
            fill(curve([(-w * .84, y + k[1] * .5), (-w * .38, y + .0085), (0, y + .005), (w * .38, y + .0085), (w * .84, y + k[0] * .9), (w * .38, y - .0085), (-w * .38, y - .0095), (-w * .84, y + k[1] * .5)], 80), lip)
            stroke([(-w, y + k[1] * .5), (0, y - .001), (w, y + k[0])], .0040)
        elif not beard:
            stroke([(-w, y + k[1]), (-w * .3, y - .003), (w * .4, y - .001), (w, y + k[0])], .0075, taper=(.6, .8))
            stroke([(-w * .3, y - .020), (w * .3, y - .020)], .005, taper=(.3, .3))
    elif face == 'talk':
        open_(.026 if not beard else .030, .024)
    elif face == 'shout':
        open_(.044, .050)
    elif face == 'wide':
        open_(.020, .034, False, False)
    elif face == 'glad':
        open_(.044, .032)
    elif face in ('grit', 'hurt'):
        w, h = .042, .015
        fill(curve([(-w, y), (-w * .7, y + h), (w * .7, y + h), (w, y), (w * .8, y - h), (-w * .8, y - h), (-w, y)], 80), 'ink')
        fill(curve([(-w * .86, y), (-w * .64, y + h * .66), (w * .64, y + h * .66), (w * .86, y), (w * .7, y - h * .66), (-w * .7, y - h * .66), (-w * .86, y)], 80), 'white')
        stroke([(-w * .9, y), (0, y - .001), (w * .9, y)], .0035)
        for a in (-.55, -.18, .18, .55):
            stroke([(a * w, y - h * .8), (a * w, y + h * .8)], .0035)
    if who == 'breaker':
        stroke([(.034, .066), (.056, .030), (.072, -.050)], .0085, 'tan', (.5, .3))
        for i in range(3):
            stroke([(.030 + .012 * i, .046 - .034 * i), (.056 + .012 * i, .054 - .034 * i)], .0055, 'tan', (.5, .5))
    if who == 'splicer':
        for a, b in ((.052, -.052), (.070, -.046), (.086, -.056), (.066, -.064)):
            for s in (1, -1):
                disc(s * a, b, .0045, .0045, 'orange')
    if who == 'medic':
        disc(-.040, -.082, .0052, .0052, 'ink')
    if who == 'medic':   # frames with wings
        for s in (1, -1):
            f = curve([(.012, .002), (.026, .026), (.062, .027), (.108, .046), (.098, .008), (.080, -.022), (.048, -.030), (.020, -.020), (.012, .002)], 90) * (s, 1)
            n = np.gradient(f, axis=0)
            n = np.stack([-n[:, 1], n[:, 0]], -1) / np.hypot(*n.T)[:, None]
            fill(np.concatenate([f + n * .0042, (f - n * .0042)[::-1]]), 'ink')
            disc(s * .092, .032, .0045, .0045, 'white')
        stroke([(-.013, .004), (0, .009), (.013, .004)], .008)
    return I


# ---------------------------------------------------------------- the rasteriser
VERT = """#version 330
in vec3 p; in vec3 n; in vec3 own; in float ink; in float part; in float face;
uniform mat3 Y; uniform mat3 W; uniform vec3 O; uniform vec3 S; uniform mat3 SW; uniform vec3 SO; uniform vec3 SS;
uniform int pass_;
out vec3 vn; out vec3 vo; out vec3 sp; flat out float vi; flat out float vp; flat out float vf; out float d;
void main() {
    vec3 w = Y * p;
    vec3 q = (W * w - O) * S;
    vec3 s = (SW * w - SO) * SS;
    vn = W * (Y * n); vo = own; vi = ink; vp = part; vf = face; sp = s * .5 + .5; d = (W * w).z;
    gl_Position = vec4(pass_ == 0 ? s : q, 1.);
}"""
FRAG = """#version 330
in vec3 vn; in vec3 vo; in vec3 sp; flat in float vi; flat in float vp; flat in float vf; in float d;
uniform int pass_; uniform sampler2D shadow; uniform usampler2D paint; uniform vec3 L; uniform vec2 K;
layout(location=0) out vec4 a; layout(location=1) out vec4 b;
void main() {
    if (pass_ == 0) { a = vec4(1.); b = vec4(1.); return; }
    float ink = vi, drawn = 0.;
    if (vf > .5 && vo.y < -.02) {
        vec2 u = vec2(vo.x / K.x + .5, .5 - (vo.z + .02) / K.y);
        uint t = texelFetch(paint, ivec2(clamp(u, 0., .9999) * vec2(textureSize(paint, 0))), 0).r;
        if (t > 0u) { ink = float(t); drawn = 1.; }
    }
    vec3 n = normalize(vn);
    float s = 0.;
    for (int i = -2; i <= 2; i++) for (int j = -2; j <= 2; j++)
        s += texture(shadow, sp.xy + vec2(i, j) * .0035).r < sp.z - .012 ? 0. : 1.;
    s /= 25.;
    float l = dot(n, L);
    a = vec4(ink / 255., vp / 255., drawn, 1.);
    b = vec4(n.xy, d, min(l, mix(-.25, 1., s)));
}"""


class Easel:
    def __init__(self, w, h):
        import moderngl
        self.gl = moderngl
        self.c = c = moderngl.create_standalone_context()
        c.enable(moderngl.DEPTH_TEST)
        self.prog = c.program(vertex_shader=VERT, fragment_shader=FRAG)
        self.w, self.h = w, h
        self.t0, self.t1 = c.texture((w, h), 4), c.texture((w, h), 4, dtype='f4')
        self.fbo = c.framebuffer([self.t0, self.t1], c.depth_renderbuffer((w, h)))
        self.sd = c.depth_texture((1536, 1536))
        self.sd.compare_func = ''
        self.sfbo = c.framebuffer([], self.sd)
        self.paints = {}

    def load(self, kit):
        A = []
        for i, (v, n, t, ink, face, own) in enumerate(kit.parts):
            m = np.concatenate([v, n, own, np.full((len(v), 1), NO[ink], 'f4'), np.full((len(v), 1), i + 1, 'f4'), np.full((len(v), 1), float(face), 'f4')], 1)
            A.append(m[t.ravel()])
        A = np.concatenate(A).astype('f4')
        self.vbo = self.c.buffer(A.tobytes())
        self.vao = self.c.vertex_array(self.prog, [(self.vbo, '3f 3f 3f 1f 1f 1f', 'p', 'n', 'own', 'ink', 'part', 'face')])
        self.inks = [NO[p[3]] for p in kit.parts]

    def free(self):
        self.vao.release()
        self.vbo.release()

    def face(self, who, face):
        if (who, face) not in self.paints:
            I = paint(who, face)
            t = self.c.texture((N, N), 1, I.tobytes(), dtype='u1')
            t.filter = (self.gl.NEAREST, self.gl.NEAREST)
            self.paints[who, face] = t
        return self.paints[who, face]

    def look(self, yaw, tilt, middle, tall, wide, paint_):
        """Buffers of what is loaded, seen from in front, `middle` metres up the middle of the picture."""
        p, e = self.prog, math.radians(tilt)
        ce, se = math.cos(e), math.sin(e)
        W = np.array([[1, 0, 0], [0, se, ce], [0, ce, -se]])        # right, up, away
        L = np.array([-.52, .62, -.60])
        L /= np.linalg.norm(L)
        away = -(L @ W)                                             # the light's way, in the world
        r = np.cross(away, [0, 0, 1])
        r /= np.linalg.norm(r)
        SW = np.stack([r, np.cross(r, away), away])
        mid = np.array([0, 0, .95])
        put = lambda k, m: p[k].write(np.asarray(m, 'f4').tobytes())
        put('Y', crew.rot(yaw).T)
        put('W', W.T)
        put('O', [0, middle, 0])
        put('S', [2 / wide, 2 / tall, 1 / 4])
        put('SW', SW.T)
        put('SO', SW @ mid)
        put('SS', [1 / 1.5, 1 / 1.5, 1 / 3])
        put('L', L * (1, 1, 1))
        put('K', [KX, KZ])
        p['shadow'].value, p['paint'].value = 0, 1
        p['pass_'].value = 0
        self.sfbo.use()
        self.sfbo.clear(depth=1.)
        self.vao.render()
        self.fbo.use()
        self.fbo.clear()
        p['pass_'].value = 1
        self.sd.use(0)
        paint_.use(1)
        self.vao.render()
        a = np.frombuffer(self.t0.read(), 'u1').reshape(self.h, self.w, 4)[::-1]
        b = np.frombuffer(self.t1.read(), 'f4').reshape(self.h, self.w, 4)[::-1]
        return a, b


def edt(m):
    """How far each true pixel is from a false one."""
    return cv2.distanceTransform(m.astype('u1'), cv2.DIST_L2, cv2.DIST_MASK_PRECISE)


def nearest(have, values):
    """`values` where there are any, and the nearest one where there are not."""
    _, lab = cv2.distanceTransformWithLabels((~have).astype('u1'), cv2.DIST_L2, 5, labelType=cv2.DIST_LABEL_PIXEL)
    table = np.zeros(lab.max() + 1, values.dtype)
    table[lab[have]] = values[have]
    return table[lab]


def steps(v, lo, hi, n):
    """Only as many levels as anybody will see, so that it packs small."""
    return lo + np.round((np.clip(v, lo, hi) - lo) / (hi - lo) * n) * (hi - lo) / n


def draw(a, b, inks, u):
    """From buffers `SS` times too big to the four channels. `u` is metres a pixel, big."""
    ink, part, drawn, on = a[..., 0].astype(int), a[..., 1].astype(int), a[..., 2] > 127, a[..., 3] > 127
    nz = np.sqrt(np.clip(1 - (b[..., :2] ** 2).sum(-1), 0, 1))
    n = np.dstack([b[..., :2], nz])
    z = b[..., 2]
    kind = np.array([0] + inks)[part]
    edge = np.zeros(on.shape, bool)
    for ax in (0, 1):
        s0 = [slice(None)] * 2
        s1 = [slice(None)] * 2
        s0[ax], s1[ax] = slice(None, -1), slice(1, None)
        s0, s1 = tuple(s0), tuple(s1)
        dz = np.abs(z[s0] - z[s1])
        steep = 1 / np.maximum(np.minimum(nz[s0], nz[s1]), .15)
        other = part[s0] != part[s1]
        e = other & ((kind[s0] != kind[s1]) | (dz > .012 + 2 * u * steep))
        e |= dz > .020 + 3 * u * steep
        e |= ~other & ((n[s0] * n[s1]).sum(-1) < .55) & (dz < .01)
        e &= on[s0] | on[s1]
        e |= on[s0] != on[s1]
        edge[s0] |= e
    # Specks are not lines.
    k, lab, st, _ = cv2.connectedComponentsWithStats(edge.astype('u1'), connectivity=8)
    small = st[:, cv2.CC_STAT_AREA] < .035 / u
    edge &= ~small[lab]
    line = LINE / u - edt(~edge) if edge.any() else np.full(on.shape, -99.)
    dr = drawn & (ink == NO['ink'])
    if dr.any():
        line = np.maximum(line, np.where(dr, edt(dr), -edt(~dr)))
    far = edt(~on)
    line = np.maximum(line, np.where(on, -99, far))
    out = OUT / u - np.where(on, -edt(on), far)
    g = np.where(drawn & (ink != NO['ink']), .8, b[..., 3])
    # Light, spread out under the outline so that nothing dark bleeds in from outside.
    w = on.astype('f4')
    r = SS * 1.0
    g = cv2.GaussianBlur(g * w, (0, 0), r) / np.maximum(cv2.GaussianBlur(w, (0, 0), r), 1e-3)
    h, w_ = on.shape[0] // SS, on.shape[1] // SS
    small = lambda m: cv2.resize(m.astype('f4'), (w_, h), interpolation=cv2.INTER_AREA)
    i = np.where(on, ink, 0)
    # The commonest ink in each pixel that is not a drawn line.
    B = i[:h * SS, :w_ * SS].reshape(h, SS, w_, SS).transpose(0, 2, 1, 3).reshape(h, w_, -1)
    B = np.sort(np.where(dr[:h * SS, :w_ * SS].reshape(h, SS, w_, SS).transpose(0, 2, 1, 3).reshape(h, w_, -1), 0, B), -1)
    best, run = B[..., -1].copy(), np.zeros((h, w_), int)
    for j in range(B.shape[-1]):
        c = (B == B[..., j:j + 1]).sum(-1) * (B[..., j] > 0)
        best = np.where(c > run, B[..., j], best)
        run = np.maximum(run, c)
    # Under a line or the outline, whatever is beside it.
    none = best == 0
    if none.any() and not none.all():
        best = np.where(small(out) > -SS, nearest(~none, best), 0)
    q = lambda m, s: 127.5 + small(m) / SS / s * 127.5
    light = .42 + .50 * small(g)
    light = np.where(light < .33, np.clip(light, .14, .26), np.clip(light, .40, .60))
    light = steps(light, 0, 1, 33) * 255 * (best > 0)
    ln, sil = steps(q(line, 3), 64, 192, 16), steps(q(out, SPAN), 64, 192, 16)
    ln = np.where(sil <= 64, 0, np.where(sil < 100, 192, ln))
    return np.dstack([best, light, ln, np.where(sil <= 64, 0, sil)]).clip(0, 255).astype('u1')


# ---------------------------------------------------------------- what they get up to
def walk(name, p):
    a = 2 * math.pi * p
    y, z = lambda q: -.26 * math.cos(q), lambda q: .07 + .11 * max(0, math.sin(q))
    b = IDLE[name]
    sw = dict(pel=(0, 0, .85 + .018 * abs(math.sin(a))), fL=(.10, y(a + math.pi), z(a + math.pi)), fR=(-.10, y(a), z(a)), sy=-9 * math.cos(a), chest=(0, -.03, 1.19 + .018 * abs(math.sin(a))), head=(0, -4, 0), ty=(10, -10))
    # The arm with something in it stays where it was.
    if name in ('breaker', 'engineer'):
        return pose('stand', **sw, hL=(.30, -.22 * math.cos(a) - .04, .84), hR=b['hR'], eR=b['eR'])
    if name == 'splicer':
        return pose('stand', **sw, hL=b['hL'], hR=b['hR'], eL=b['eL'], eR=b['eR'])
    if name == 'medic':
        return pose('stand', **sw, hL=b['hL'], hR=(-.28, .22 * math.cos(a) - .04, .84), eL=b['eL'])
    return pose('stand', **sw, hL=(.29, -.22 * math.cos(a) - .04, .84), hR=(-.29, .22 * math.cos(a) - .04, .84))


def run(p):
    a = 2 * math.pi * p
    c, s = math.cos(a), math.sin(a)
    leg = lambda q: (-.46 * math.cos(q), .09 + .34 * max(0, math.sin(q)) ** 1.2)
    (yl, zl), (yr, zr) = leg(a + math.pi), leg(a)
    return pose('run', pel=(0, .02, .80 + .035 * abs(s)), chest=(0, -.18, 1.10 + .035 * abs(s)), sy=-26 * c, fL=(.07, yl, zl), fR=(-.07, yr, zr),
                tp=(-20 * math.cos(a + math.pi) + 50 * max(0, math.sin(a + math.pi)), -20 * c + 50 * max(0, s)),
                hL=(.26, -.44 * c - .06, .98 + .10 * c), hR=(-.26, .44 * c - .06, .98 - .10 * c), eL=(.7, .8, -.5), eR=(-.7, .8, -.5), sway=(0, .20))


def clips(name):
    I = IDLE[name]
    lerps = lambda a, b, n: [mix(a, b, i / (n - 1)) for i in range(n)]
    breathe = {**I, 'chest': (I['chest'][0], I['chest'][1], I['chest'][2] - .014), 'hL': (*I['hL'][:2], I['hL'][2] - .012), 'hR': (*I['hR'][:2], I['hR'][2] - .010)}
    U = pose('stand', hL=(.36, -.14, 1.60), hR=(-.36, -.14, 1.60), head=(6, 4, 4), chest=(0, .04, 1.2), eL=(1, .3, -.2), eR=(-1, .3, -.2))
    K = pose('stand')
    A = pose('swing', hL=(.16, -.16, 1.66), hR=(-.02, .20, 1.46), chest=(.0, .04, 1.15), sy=6, head=(-10, 2, -4))
    B = pose('swing', hL=(.30, -.62, 1.10), hR=(-.04, -.36, 1.26), chest=(.04, -.26, 1.05), sy=52, head=(-24, -10, -8))
    out = [
        ('idle', 'calm', [I, breathe]),
        ('walk', 'calm', [walk(name, i / 6) for i in range(6)]),
        ('run', 'grit', [run(i / 6) for i in range(6)]),
        ('use', 'look', [pose('type', hL=(.16, -.42, 1.08), hR=(-.16, -.42, .98)), pose('type', hL=(.16, -.42, .98), hR=(-.16, -.42, 1.08))]),
        ('grab', 'shout', lerps(pose('run', hR=(-.16, -.40, 1.12)), pose('reach'), 3)),
        ('stagger', 'wide', lerps(K, pose('stagger'), 3)),
        ('brace', 'grit', [pose('brace')]),
        ('crouch', 'look', [pose('crouch')]),
        ('kneel', 'look', [pose('kneel')]),
        ('point', 'shout', [pose('point')]),
        ('hands_up', 'wide', [mix(K, U, .55), U]),
        ('down', 'hurt', [pose('down')]),
        ('cheer', 'glad', [pose('cheer'), pose('cheer', pel=(.03, 0, .90), chest=(0, .03, 1.24), hR=(-.30, -.10, 1.80), fL=(.20, -.02, .13), fR=(-.17, .05, .11), tp=(20, 20))]),
    ]
    if name == 'breaker':
        out += [('swing', 'shout', [A, mix(A, B, .6), B, mix(B, A, .2)]),
                ('shoot', 'grit', [pose('shoot'), pose('shoot', chest=(0, .05, 1.17), hL=(.07, -.42, 1.30), hR=(-.04, -.20, 1.28))])]
    return out


# Sitting for a portrait: turned a little, looking past us, and nothing cut off by an arm.
SIT = {
    'breaker': dict(head=(0, 0, 2)),
    'splicer': dict(head=(2, -4, 7), sy=-4),
    'medic': dict(head=(0, 4, -5), sy=4),
    'captain': dict(head=(2, 2, 0)),
    'signals': dict(head=(4, 0, 7), sy=4),
    'engineer': dict(head=(2, 2, -3), sy=0),
}
BUSTS = ['calm', 'talk', 'look', 'grit', 'shout', 'wide', 'glad', 'hurt', 'shut']


def trim(c):
    y, x = np.nonzero(c[..., 3])
    if not len(y):
        return c[:1, :1], 0, 0
    return c[y.min():y.max() + 1, x.min():x.max() + 1], int(x.min()), int(y.min())


def pack(cells, widest=3000):
    """Shelves, tallest first. The same drawing twice is stored once."""
    seen, where, x, y, shelf = {}, [None] * len(cells), 0, 0, 0
    for i in sorted(range(len(cells)), key=lambda i: -cells[i][0].shape[0]):
        c, ox, oy = cells[i]
        key = c.tobytes()
        if key not in seen:
            h, w = c.shape[:2]
            if x + w + 1 > widest:
                x, y, shelf = 0, y + shelf + 1, 0
            seen[key] = (x, y)
            x, shelf = x + w + 1, max(shelf, h)
        where[i] = [*seen[key], c.shape[1], c.shape[0], ox, oy]
    S = np.zeros((y + shelf, widest, 4), 'u1')
    for (c, _, _), (x, y, w, h, _, _) in zip(cells, where):
        S[y:y + h, x:x + w] = c
    return S[:, :max(w[0] + w[2] for w in where)], where


def save(path, S, meta):
    png = cv2.imencode('.png', S[..., [2, 1, 0, 3]])[1].tobytes()
    open(path + '.png', 'wb').write(oxipng.optimize_from_memory(png, level=3))
    json.dump(meta, open(path + '.json', 'w'), separators=(',', ':'))
    print(os.path.basename(path), S.shape[:2], os.path.getsize(path + '.png') // 1024, 'KB', flush=True)


# How big the picture is, in pixels, and how high its middle and its floor are.
BODY = dict(wide=400, tall=360, middle=.92)
HEAD = dict(wide=510, tall=624)


def body(name, only=None, out=None):
    t0 = time.time()
    W, H, mid = BODY['wide'], BODY['tall'], BODY['middle']
    ez = Easel(W * SS, H * SS)
    cells, C = [], {}
    for clip, face, frames in clips(name):
        if only and clip not in only:
            continue
        C[clip] = dict(first=len(cells), frames=len(frames))
        for p in frames:
            k = crew.person(name, p, clip, face, .012)
            ez.load(k)
            for y in YAWS:
                a, b = ez.look(y, TILT, mid * math.cos(math.radians(TILT)), H * UNIT, W * UNIT, ez.face(name, face))
                cells.append(trim(draw(a, b, ez.inks, UNIT / SS)))
            ez.free()
    c, x, y = cells[0]
    foot = H / 2 + mid * math.cos(math.radians(TILT)) / UNIT
    S, where = pack(cells)
    meta = dict(size=[W, H], units_per_px=UNIT, foot=[W // 2, round(foot, 2)], head=HEADS[name], yaws=YAWS, clips=C, cells=where)
    save(f'{out or ROOT + "/cast"}/{name}', S, meta)
    print(name, 'body', len(cells), round(time.time() - t0), 's', flush=True)


HEADS = {}


def bust_middle(name):
    """Room over their head for whatever they keep up there."""
    return HEADS[name] * math.cos(math.radians(BUST_TILT)) + .52 - HEAD['tall'] * FINE / 2


def bust(name, only=None, out=None):
    """Head and shoulders, a quarter turned, once for every face they can pull."""
    t0 = time.time()
    W, H = HEAD['wide'], HEAD['tall']
    ez = Easel(W * SS, H * SS)
    k = crew.person(name, {**IDLE[name], **SIT[name]}, 'idle', 'calm', .005)
    mid = bust_middle(name)
    ez.load(k)
    cells = []
    for face in only or BUSTS:
        a, b = ez.look(-24, BUST_TILT, mid, H * FINE, W * FINE, ez.face(name, face))
        cells.append(trim(draw(a, b, ez.inks, FINE / SS)))
    ez.free()
    S, where = pack(cells)
    meta = dict(size=[W, H], units_per_px=FINE, foot=[W // 2, round(H / 2 + mid / FINE, 2)], head=HEADS[name], yaws=[0], clips={f: dict(first=i, frames=1) for i, f in enumerate(only or BUSTS)}, cells=where)
    save(f'{out or ROOT + "/cast"}/{name}-face', S, meta)
    print(name, 'bust', round(time.time() - t0), 's', flush=True)


# The cover: one drawing each, from a little below, at the size a cover wants them.
COVER_UNIT, COVER_TILT = .0032, -7
COVER = dict(wide=620, tall=800, middle=1.12)
POSTER = {
    'breaker': (-16, 'idle', 'grit', dict(pel=(.05, .02, .84), chest=(-.03, -.05, 1.2), sy=-20, head=(16, 6, 4), hL=(.27, .02, .93), hR=(-.27, -.13, 1.18), fL=(.32, -.10, .07), fR=(-.24, .14, .07), eL=(1, .4, .0))),
    'splicer': (-34, 'idle', 'glad', dict(pel=(-.03, .05, .82), chest=(.03, -.15, 1.13), sy=16, head=(-4, 8, 14), hL=(.17, -.40, 1.10), hR=(-.15, -.36, 1.02), fL=(.18, -.06, .07), fR=(-.14, .06, .07))),
    'medic': (22, 'idle', 'glad', dict(pel=(-.06, 0, .86), chest=(.04, .04, 1.2), sy=18, head=(-14, 4, -8), hL=(.31, -.24, 1.22), hR=(-.22, .0, .92), fL=(.10, -.12, .07), fR=(-.12, .06, .07), eR=(-1, .5, 0))),
}


def poster(name):
    """The whole of `name`, as `POSTER` has them: the cell, and how far up its middle is."""
    yaw, clip, face, p = POSTER[name]
    W, H, u = COVER['wide'], COVER['tall'], COVER_UNIT
    ez = Easel(W * SS, H * SS)
    ez.load(crew.person(name, {**IDLE[name], **p}, clip, face, .005))
    mid = COVER['middle'] * math.cos(math.radians(COVER_TILT))
    a, b = ez.look(yaw, COVER_TILT, mid, H * u, W * u, ez.face(name, face))
    c = draw(a, b, ez.inks, u / SS)
    ez.free()
    return c, H / 2 + mid / u


def cover(name, out=None):
    c, foot = poster(name)
    S, where = pack([trim(c)])
    meta = dict(size=[COVER['wide'], COVER['tall']], units_per_px=COVER_UNIT, foot=[COVER['wide'] // 2, round(foot, 2)], head=HEADS[name], yaws=[0], clips=dict(cover=dict(first=0, frames=1)), cells=where)
    save(f'{out or ROOT + "/cast"}/{name}-cover', S, meta)


# Where the top of the face is, standing still: what a portrait is hung from. Hats go over it.
for n_ in crew.WHO:
    b_ = crew.Bones(n_, IDLE[n_])
    HEADS[n_] = round(float(b_.hc[2] + .20 * b_.w['hs']), 3)


# ---------------------------------------------------------------- proofs
def proof(c, which=0, k=1., bg=None):
    """What the printer would make of a cell, near enough, `k` times the size."""
    P = json.load(open(f'{ROOT}/palettes.json'))['palettes'][which]
    hx = lambda s: [int(s[i:i + 2], 16) for i in (1, 3, 5)]
    T = np.array([[0, 0, 0]] + [hx(P['cast'].get(i, P['cast']['ink'])[2]) for i in INKS], 'f4')
    D = np.array([[0, 0, 0]] + [hx(P['cast'].get(i, P['cast']['ink'])[1]) for i in INKS], 'f4')
    E = np.array([[0, 0, 0]] + [hx(P['cast'].get(i, P['cast']['ink'])[0]) for i in INKS], 'f4')
    h, w = int(c.shape[0] * k), int(c.shape[1] * k)
    i = cv2.resize(c[..., 0], (w, h), interpolation=cv2.INTER_NEAREST)
    g, l, a = (cv2.resize(c[..., j].astype('f4') / 255, (w, h), interpolation=cv2.INTER_LINEAR) for j in (1, 2, 3))
    q = np.where((g > .46)[..., None], T[i], np.where((g > .20)[..., None], D[i], E[i]))
    ink = np.array(hx(P['ink']), 'f4')
    cut = lambda m, s: np.clip(.5 + (m - .5) * 2 * s * k, 0, 1)[..., None]
    q = q + (ink - q) * cut(l, 3)
    q = np.where((i == 0)[..., None], ink, q)
    B = np.zeros((h, w, 3), 'f4') + (hx(bg) if bg else hx(P['sea'][1]))
    rim = cut(a + .5 * RIM / UNIT / SPAN * (UNIT / UNIT), SPAN)
    B = B + (np.array(hx(P['rim']), 'f4') - B) * rim
    return B + (q - B) * cut(a, SPAN)


def look(args):
    """`name:clip,clip` for a turnaround; `name!face,face` for busts; `name*` for the cover."""
    spec, path = args
    if spec.endswith('*'):
        cv2.imwrite(path, proof(poster(spec[:-1])[0])[..., ::-1].astype('u1'))
        return
    if '!' in spec:
        name, faces = spec.split('!')
        W, H = HEAD['wide'], HEAD['tall']
        ez = Easel(W * SS, H * SS)
        k = crew.person(name, {**IDLE[name], **SIT[name]}, 'idle', 'calm', .005)
        ez.load(k)
        row = []
        for f in faces.split(','):
            a, b = ez.look(-24, BUST_TILT, bust_middle(name), H * FINE, W * FINE, ez.face(name, f))
            row.append(proof(draw(a, b, ez.inks, FINE / SS)))
        cv2.imwrite(path, np.hstack(row)[..., ::-1].astype('u1'))
        return
    name, want = spec.split(':')
    W, H, mid = BODY['wide'], BODY['tall'], BODY['middle']
    ez = Easel(W * SS, H * SS)
    rows = []
    for clip, face, frames in clips(name):
        if clip in want.split(','):
            for p in frames[-1:] if clip not in ('walk', 'run') else frames[:3]:
                ez.load(crew.person(name, p, clip, face, .012))
                row = []
                for y in YAWS:
                    a, b = ez.look(y, TILT, mid * math.cos(math.radians(TILT)), H * UNIT, W * UNIT, ez.face(name, face))
                    row.append(proof(draw(a, b, ez.inks, UNIT / SS))[:, 70:-70])
                ez.free()
                rows.append(np.hstack(row))
    cv2.imwrite(path, np.vstack(rows)[..., ::-1].astype('u1'))


def job(a):
    dict(body=body, bust=bust, cover=cover)[a[1]](a[0])


if __name__ == '__main__':
    argv = sys.argv[1:]
    if argv and argv[0] == '--look':
        specs, out = argv[2:], argv[1]
        with Pool(min(4, len(specs)), maxtasksperchild=1) as p:
            p.map(look, [(s, f'{out}/{i}.png') for i, s in enumerate(specs)], 1)
    else:
        kinds = ['cover'] if argv == ['--cover'] else ['body', 'bust', 'cover']
        who = [a for a in argv if a != '--cover'] or list(crew.WHO)
        with Pool(4, maxtasksperchild=1) as p:
            p.map(job, [(w, k) for k in kinds for w in who if k != 'cover' or w in POSTER], 1)

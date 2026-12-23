//! The printer's plates: GLSL ES 1.00, so that they run in `WebGL` 1.
//!
//! Ported from `docs/submarine/reference/live.html`, which explains itself in
//! `docs/submarine/LOOK.md`. What is different here: normals arrive unsigned,
//! because miniquad has no signed bytes; a lamp that is out looks it; screens
//! can be dead; water moves; and there is a pass for marks on the floor.

/// The ship, for both of the first two passes.
pub const SHIP_VERTEX: &str = r"#version 100
attribute vec3 a;
attribute vec4 n;
attribute vec4 k;
uniform mat4 M;
uniform mat4 W;
uniform vec3 O;
varying vec3 w;
varying vec3 nn;
varying vec3 vn;
varying vec3 kk;
varying vec4 cp;
void main() {
    w = a + O;
    // Signed bytes that were read as unsigned ones.
    nn = (mod(n.xyz + 128., 256.) - 128.) / 127.;
    vn = (W * vec4(nn, 0.)).xyz;
    kk = vec3(n.w, k.x, k.y);
    cp = M * vec4(w, 1.);
    gl_Position = cp;
}";

/// Anything between the camera and whoever it is with dissolves, in an
/// ellipse round them with a dotted edge. `mode` 0 is the follow camera's
/// peel; 1 is a shot inside a room, where only what is in the way goes.
const PEEL: &str = r"#version 100
precision highp float;
varying vec3 w;
varying vec3 nn;
varying vec3 vn;
varying vec3 kk;
varying vec4 cp;
uniform vec3 E;
uniform vec3 Z;
uniform vec4 L;
uniform float fd;
uniform float deck;
uniform float mode;
float bayer(vec2 p) {
    p = mod(floor(p), 8.);
    float v = 0., s = 32.;
    for (int i = 0; i < 3; i++) {
        vec2 q = mod(p, 2.);
        v += s * (q.x + q.y * 2. - 4. * q.x * q.y + (q.x * q.y) * 2.);
        s /= 4.;
        p = floor(p / 2.);
    }
    return (v + .5) / 85.;
}
void peel() {
    float part = kk.z, d = dot(E - w, Z);
    vec2 q = (cp.xy / cp.w - L.xy) / L.zw;
    float m = clamp((1.12 - length(q)) / .28, 0., 1.);
    m = m * m * (3. - 2. * m);
    bool near = d < fd - .25, up = w.z > deck + 2.28, back = dot(nn, E - w) < 0., open = up;
    if (mode > .5) {
        // From in the room. Walls the camera is behind, and the hull in
        // front of it, are gone; what is in the way dissolves.
        bool close = d < fd - .9;
        if (part > 2.5 && part < 3.5 && d < fd) discard;
        if (part > .5 && part < 1.5 && back) discard;
        if (part > .5 && (part < 1.5 || part > 3.5) && close && m > bayer(gl_FragCoord.xy / 2.)) discard;
        return;
    }
    if (mode < -.5 && part > 2.5 && part < 3.5) {
        // Pulled all the way back it is a cutaway: the near half is gone, and
        // the far half and whatever stands along its back make the outline.
        float side = E.y < 4.5 ? w.y : 9. - w.y;
        bool rooms = w.x > -.4 && w.x < 21.4;
        bool ridge = w.z > 7.1 && abs(w.y - 4.5) < 1.3;
        if (rooms ? !ridge && (up || d < fd + 3.) : side < 4.35) discard;
        return;
    }
    if (part > .5 && part < 1.5) open = up || back || near;
    // Ceilings go, but the lamps hanging from them stay.
    if (part > 1.5 && part < 2.5) open = w.z > deck + 2.2 || w.z < deck;
    if (part > 2.5 && part < 3.5) open = up || d < fd + 3.;
    if (part > 3.5) open = up || (near && d < fd - 2.6);
    if (open && m > bayer(gl_FragCoord.xy / 2.)) discard;
}
float paintkey() {
    // The line between wall and wainscot is ruled here, by height.
    float k = kk.x;
    if (kk.z > .5 && kk.z < 2.5 && k > 1.5 && k < 3.5) {
        float z = w.z > 2.95 ? w.z - 3.1 : w.z;
        k = z < .82 ? 3. : 2.;
    }
    // So is the edge of its belly, which swoops up to the jaw.
    if (kk.z > 2.5 && kk.z < 3.5 && k < 1.5) k = w.z < .55 + max(w.x - 15., 0.) * .075 + max(1. - w.x, 0.) * .5 ? 1. : 0.;
    return k;
}
";

/// What is there: view normal, paint and which way it faces, room.
const WHAT: &str = r"
void main() {
    peel();
    vec3 a = abs(nn);
    float ax = a.x > a.y && a.x > a.z ? 0. : a.y > a.z ? 1. : 2.;
    vec3 v = normalize(vn);
    gl_FragColor = vec4(v.xy * .5 + .5, (paintkey() + 64. * ax) / 255., kk.y / 255.);
}";

/// How far, how lit, and how much of the light is cool.
const LIT: &str = r"
const vec3 LURE = vec3(26.5, 4.5, 6.75);
uniform vec4 lamp[13];
uniform float glow[13];
uniform vec4 spot[4];
uniform float far;
void main() {
    peel();
    float l = 0., cool = 0., on = 0., live = 0.;
    vec3 n = normalize(nn);
    for (int i = 1; i < 13; i++) {
        if (abs(float(i) - kk.y) < .5) {
            on = lamp[i].w;
            live = glow[i];
            if (lamp[i].w > 0.) {
                vec3 d = lamp[i].xyz - w;
                float r = dot(d, d);
                l += lamp[i].w * (max(dot(n, d) / sqrt(r), 0.) * .82 + .18) * 3.2 / (r + .9);
            }
        }
    }
    bool out_ = kk.z > 2.5 && kk.z < 3.5;
    for (int i = 0; i < 4; i++) {
        if (spot[i].w > 0. && !out_) {
            vec3 d = spot[i].xyz - w;
            float r = dot(d, d);
            float k = spot[i].w * max(dot(n, d) / sqrt(r), 0.) * 1.1 / (r + .35);
            l += k;
            cool += k;
        }
    }
    float amb = .075 + .035 * n.z;
    if (out_) {
        if (kk.y < .5) on = lamp[0].w;
        // Out here there is what comes down from above, and its own lantern.
        float day = .5 + .5 * dot(n, vec3(.36, 0., .933));
        vec3 d = LURE - w;
        float r = dot(d, d);
        amb = .05 + 1.05 * day * day;
        l = 9. * lamp[0].w * max(dot(n, d) / sqrt(r), 0.) / (r + 5.);
    }
    float t = l + amb;
    float b = clamp(log2(t / .03) / 7., 0., 1.);
    // Things that shine: a lamp or a screen says here whether it is.
    float k = kk.x;
    if (k > 16.5 && k < 17.5) b = on > .05 ? 1. : min(b, .5);
    if (k > 15.5 && k < 16.5) b = live > .5 ? 1. : 0.;
    float z = clamp(cp.w / far, 0., .99);
    gl_FragColor = vec4(floor(z * 255.) / 255., fract(z * 255.), b, clamp(cool / max(t, .01), 0., 1.));
}";

pub fn what() -> String {
    format!("{PEEL}{WHAT}")
}

pub fn lit() -> String {
    format!("{PEEL}{LIT}")
}

pub const FLAT_VERTEX: &str = r"#version 100
attribute vec2 a;
varying vec2 u;
void main() {
    u = a * .5 + .5;
    gl_Position = vec4(a, 0., 1.);
}";

/// The print: tones of each paint, cross-hatched between, then lines.
pub const PRINT: &str = r"#version 100
precision highp float;
varying vec2 u;
uniform sampler2D A;
uniform sampler2D B;
uniform sampler2D T;
uniform vec2 R;
uniform float far;
uniform float px;
uniform float paint;
uniform float now;
uniform float two;
uniform vec3 ink;
uniform vec3 soft;
uniform vec3 s0;
uniform vec3 s1;
uniform vec3 s2;
uniform vec3 scr;
uniform vec3 lit;
uniform vec4 halo;
float dep(vec4 b) { return (b.r + b.g / 255.) * far; }
float ht(vec2 p, float a, float f) {
    a = radians(a);
    return .5 + .5 * cos(6.2832 * (-p.x * sin(a) + p.y * cos(a)) / f);
}
float cov(float d, float ax, vec2 p, float f) {
    float a = ax < .5 ? 62. : ax < 1.5 ? -74. : -28., b = ax < .5 ? -12. : ax < 1.5 ? 18. : 40.;
    float i = clamp((ht(p, a, f) - (1. - clamp(d * 1.15, 0., 1.) * .92)) * f * .6 + .5, 0., 1.);
    float j = clamp((ht(p, b, f) - (1. - clamp(d * 2. - .95, 0., 1.) * .8)) * f * .6 + .5, 0., 1.);
    return max(i, j);
}
vec3 tone(float k, float i) { return texture2D(T, vec2((k + .5) / 64., (i + .5) / 4.)).rgb; }
void main() {
    vec2 g = gl_FragCoord.xy;
    vec4 a = texture2D(A, u), b = texture2D(B, u);
    float z = dep(b);
    vec3 c;
    float ka = floor(a.b * 255. + .5), ax = floor(ka / 64.), k = ka - 64. * ax;
    float f = 6.4 * px;
    if (two > .5) {
        // Only there to stand somebody in front of.
        gl_FragColor = vec4(b.r < .998 && b.b > .42 ? s2 : s1, 1.);
        return;
    }
    if (b.r > .998) {
        // Nothing there: the sea, and what the lantern does to it.
        float v = (1. - u.y) * 2.;
        vec2 q = (u - halo.xy) * R / max(R.y, 1.);
        v = max(v - halo.w * 2.6 * exp(-dot(q, q) / (halo.z * halo.z)), -.999);
        float i = floor(v);
        float m = cov(fract(v), 2., g, f);
        c = i < -.5 ? mix(mix(s2, lit, .5), s2, m) : i < .5 ? mix(s2, s1, m) : mix(s1, s0, m);
        gl_FragColor = vec4(c, 1.);
        return;
    }
    float v = b.b * 3.;
    if (k > 25.5 && k < 26.5) {
        // Water: two slow swells across each other, wherever it is.
        vec2 p = g / px;
        v = min(v + .35, 2.2) + .34 * sin(p.x * .035 + p.y * .11 + now * 1.3)
            + .26 * sin(p.x * -.021 + p.y * .17 - now * .9);
        v = clamp(v, .1, 2.95);
    }
    float i = min(floor(v), 2.);
    float r = v - i;
    float m = cov(1. - clamp((r - .1) / .8, 0., 1.), ax, g, f);
    vec3 lo = tone(k, i), hi = tone(k, i + 1.);
    c = mix(hi, lo, m);
    vec3 pt = mix(lo, hi, smoothstep(0., 1., r));
    pt = mix(pt, pt * mix(vec3(1.06, 1., .86), vec3(.86, 1.02, 1.04), b.a), .6);
    c = mix(c, pt, paint);
    if (b.b > .99 && k > 15.5 && k < 16.5) c = scr;
    if (b.b > .99 && k > 16.5 && k < 17.5) c = lit;
    float e = 0.;
    vec2 q = px / R;
    for (int j = 0; j < 4; j++) {
        vec2 o = (j == 0 ? vec2(1., 0.) : j == 1 ? vec2(0., 1.) : j == 2 ? vec2(-1., 0.) : vec2(0., -1.)) * q * 1.15;
        vec4 a2 = texture2D(A, u + o), b2 = texture2D(B, u + o);
        float z2 = dep(b2);
        if (b2.r > .998) {
            e = 1.;
            continue;
        }
        float k2 = floor(a2.b * 255. + .5);
        e = max(e, step(.06 * min(z, z2) + .02, abs(z - z2) * .8));
        e = max(e, step(.42, distance(a.rg, a2.rg)));
        e = max(e, step(.5, abs(mod(k2, 64.) - k)) * .75);
    }
    c = mix(c, mix(soft, ink, .15), e * .92);
    gl_FragColor = vec4(c, 1.);
}";

/// Marks on the floor and lines through the air, in world space.
pub const MARK_VERTEX: &str = r"#version 100
attribute vec3 a;
attribute vec4 c;
uniform mat4 M;
varying vec4 cp;
varying vec4 col;
void main() {
    cp = M * vec4(a, 1.);
    col = c / 255.;
    gl_Position = cp;
}";

/// Hidden behind something, a mark is a dotted one.
pub const MARK: &str = r"#version 100
precision highp float;
varying vec4 cp;
varying vec4 col;
uniform sampler2D B;
uniform vec2 R;
uniform float far;
uniform float px;
float dep(vec4 b) { return (b.r + b.g / 255.) * far; }
void main() {
    float z = dep(texture2D(B, gl_FragCoord.xy / R));
    // Open sea has no far side.
    if (z > far * .998) z = 1e4;
    float a = col.a;
    if (z < cp.w - .3) {
        // All but solid: out of sight is out of sight.
        if (a > .993 && a < .999) discard;
        vec2 p = mod(floor(gl_FragCoord.xy / (2. * px)), 2.);
        if (p.x + p.y > .5) discard;
        a *= .5;
    }
    gl_FragColor = vec4(col.rgb, a);
}";

pub const PERSON_VERTEX: &str = r"#version 100
attribute vec2 a;
uniform mat4 M;
uniform vec3 C;
uniform vec3 X;
uniform vec3 Y;
uniform vec2 SZ;
uniform vec4 cell;
uniform float fl;
varying vec2 u;
varying vec4 cp;
void main() {
    vec3 w = C + X * (a.x * SZ.x) + Y * (a.y * SZ.y);
    cp = M * vec4(w, 1.);
    u = vec2(fl > 0. ? .5 - a.x : a.x + .5, 1. - a.y);
    u = cell.xy + u * cell.zw;
    gl_Position = cp;
}";

/// Somebody: full colour, a heavy line, a light rim. Behind something, a
/// hatched shape in their side's colour. `ghost` is the same shape on
/// purpose, for where somebody means to be.
///
/// A sheet says how far each of its pixels is from the outline and from the
/// nearest line, so both are cut out here, at whatever size this is.
pub const PERSON: &str = r"#version 100
precision highp float;
varying vec2 u;
varying vec4 cp;
uniform sampler2D S;
uniform sampler2D B;
uniform sampler2D K;
uniform sampler2D A;
uniform vec2 R;
uniform vec2 N;
uniform vec4 cell;
uniform float far;
uniform float px;
uniform float fine;
uniform float ghost;
uniform float shade;
uniform vec3 ink;
uniform vec3 rim;
uniform vec3 side;
uniform vec3 water;
const float RIM = 2.7;
float dep(vec4 b) { return (b.r + b.g / 255.) * far; }
vec4 s(vec2 p) {
    vec2 h = .5 / N;
    return texture2D(S, clamp(p, cell.xy + h, cell.xy + cell.zw - h));
}
float ht(vec2 p, float a, float f) {
    a = radians(a);
    return .5 + .5 * cos(6.2832 * (-p.x * sin(a) + p.y * cos(a)) / f);
}
// Which ink: whichever has most of the four pixels round here.
float which() {
    vec2 q = u * N - .5, b = floor(q), f = q - b;
    vec4 w = vec4((1. - f.x) * (1. - f.y), f.x * (1. - f.y), (1. - f.x) * f.y, f.x * f.y);
    vec4 i = vec4(s((b + vec2(.5, .5)) / N).r, s((b + vec2(1.5, .5)) / N).r,
        s((b + vec2(.5, 1.5)) / N).r, s((b + vec2(1.5, 1.5)) / N).r);
    i = floor(i * 255. + .5);
    vec4 t = vec4(dot(w, step(abs(i - i.x), vec4(.5))), dot(w, step(abs(i - i.y), vec4(.5))),
        dot(w, step(abs(i - i.z), vec4(.5))), dot(w, step(abs(i - i.w), vec4(.5))));
    t *= step(vec4(.5), i);
    float m = max(max(t.x, t.y), max(t.z, t.w));
    return m < .001 ? 0. : t.x >= m ? i.x : t.y >= m ? i.y : t.z >= m ? i.z : i.w;
}
void main() {
    vec4 c = s(u);
    float a = (c.a * 255. - 127.5) / 127.5 * 6.;
    float seen = clamp(.5 + (a + RIM) / fine, 0., 1.);
    if (seen < .02) discard;
    vec2 at = gl_FragCoord.xy / R;
    bool hid = dep(texture2D(B, at)) < cp.w - .45;
    float k = mod(floor(texture2D(A, at).b * 255. + .5), 64.);
    bool wet = k > 25.5 && k < 26.5 && dep(texture2D(B, at)) < cp.w - .02;
    // In a panel, what is hidden is hidden.
    if (ghost < -.5 && hid && !wet) discard;
    if (ghost > .5 || (hid && !wet)) {
        float h = step(.62, ht(gl_FragCoord.xy, 45., 6. * px));
        gl_FragColor = vec4(side, (a < 0. ? 1. : .30 + .5 * h) * seen);
        return;
    }
    float body = clamp(.5 + a / fine, 0., 1.);
    if (wet && body < .5) discard;
    vec3 q = ink;
    float i = which();
    if (i > .5) {
        float l = c.g - shade;
        vec3 b = texture2D(K, vec2((i - .5) / 64., .834)).rgb;
        vec3 sh = texture2D(K, vec2((i - .5) / 64., .5)).rgb;
        vec3 dk = texture2D(K, vec2((i - .5) / 64., .167)).rgb;
        // The edge of a shadow is hatched, where there is room.
        float tn = clamp((.56 - l) / .10, 0., 1.) * step(.46, l);
        float h = step(1. - tn * .6, ht(gl_FragCoord.xy, 38., 5.6 * px));
        q = l > .46 ? mix(b, sh, h) : l > .17 ? sh : dk;
        float n = (c.b * 255. - 127.5) / 127.5 * 3.;
        q = mix(q, ink, clamp(.5 + (n + clamp(fine * .35 - .35, 0., .8)) / fine, 0., 1.));
    }
    if (wet) q = mix(q, water, .62);
    gl_FragColor = vec4(mix(rim, q, body), seen);
}";

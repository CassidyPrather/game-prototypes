//! The printer: the ship and the people in it, as ink on paper.
//!
//! Four passes into a texture. What is there, how far and how lit, the print
//! made from those, and then people over the top. The ship is sitting in
//! buffers on the graphics card; a [`View`] is one picture of it, and keeps
//! the first two passes, so that a picture whose camera is still costs one
//! cheap pass to animate.

use gl_bridge::miniquad::{
    Bindings, BlendFactor, BlendState, BlendValue, BufferId, BufferLayout, BufferSource,
    BufferType, BufferUsage, Comparison, Equation, FilterMode, PassAction, Pipeline,
    PipelineParams, RenderPass, RenderingBackend, ShaderMeta, ShaderSource, TextureFormat,
    TextureId, TextureParams, TextureWrap, UniformBlockLayout, UniformDesc, UniformType,
    VertexAttribute, VertexFormat,
};
use json_lite::Json;
use macroquad::color::Color;
use macroquad::math::{Mat4, Vec2, Vec3, vec3, vec4};
use macroquad::texture::Texture2D;

use super::camera::Camera;
use super::palette::{COLUMNS, Palette};
use super::shaders;

/// How far the sixteen bits of depth reach, in metres.
const FAR: f32 = 60.0;
/// Rooms in the mesh: the rules' twelve, after one for everywhere else.
pub const PLACES: usize = 13;
/// Marks on the floor are streamed; this many corners of them at most.
pub const MARKS: usize = 12_000;

/// A hatch in one of its states, as the mesh names them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leaf {
    Open,
    Locked,
    Sealed,
}

/// Part of the ship, in one draw.
struct Piece {
    bindings: Bindings,
    count: i32,
    low: Vec3,
    high: Vec3,
    /// Which hatch, and what state of it, if it is one.
    leaf: Option<(usize, Leaf)>,
    /// Only there to be seen from out in the water.
    outer: bool,
    /// The end of the lure.
    lantern: bool,
}

/// Everything about the ship that changes what it looks like.
#[derive(Clone, Debug, PartialEq)]
pub struct Scene {
    pub hatches: [Leaf; 14],
    /// How bright each room's lamp is, by the mesh's numbering.
    /// How bright each room's lamp is, and before them the lure.
    pub lamps: [f32; PLACES],
    /// The lure still has something on the end of it.
    pub lantern: bool,
    /// Whether each room's screens are alive.
    pub glow: [bool; PLACES],
    /// How deep the water is in each room, in metres.
    pub water: [f32; PLACES],
    /// Cool lights: where, and how bright.
    pub spots: [(Vec3, f32); 4],
    /// In two tones, for standing somebody in front of.
    pub flat: bool,
}

/// What becomes of somebody when there is something in front of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sight {
    /// They show through it, hatched.
    Through,
    /// They are hidden.
    Solid,
    /// Nothing is ever in front of them.
    Clear,
    /// They are only a hatched shape anyway: where somebody means to be.
    Ghost,
}

/// Somebody to draw.
#[derive(Clone, Debug)]
pub struct Figure {
    /// Which sheet.
    pub sheet: usize,
    /// Where their feet are.
    pub at: Vec3,
    pub cell: usize,
    pub mirrored: bool,
    pub side: Color,
    pub sight: Sight,
    /// How much darker than their sheet, for a dark room.
    pub shade: f32,
    /// How many times life size.
    pub grow: f32,
}

/// A sheet of drawings of somebody.
pub struct Sheet {
    pub texture: Texture2D,
    /// Where each drawing is on it: left, top, width, height, and then how far
    /// its left and top are from whoever's feet, all in pixels.
    pub cells: Vec<[f32; 6]>,
    /// Metres to a pixel of the sheet.
    pub unit: f32,
    /// How high the top of the head is, standing still.
    pub head: f32,
}

/// A coloured triangle's corner, in the ship.
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Corner {
    pub at: [f32; 3],
    pub colour: [u8; 4],
}

/// One picture of the ship.
pub struct View {
    pub size: (u32, u32),
    what: (RenderPass, TextureId),
    lit: (RenderPass, TextureId),
    page: (RenderPass, TextureId),
    depths: [TextureId; 3],
    /// What it can be drawn with.
    pub picture: Texture2D,
    /// What the first two passes were drawn from, so as not to do it twice.
    drawn: Option<(Camera, Scene)>,
}

pub struct Printer {
    what: Pipeline,
    lit: Pipeline,
    print: Pipeline,
    mark: Pipeline,
    person: Pipeline,
    pieces: Vec<Piece>,
    water: Vec<Option<Piece>>,
    flat: Bindings,
    stand: Bindings,
    marks: (BufferId, BufferId),
    tones: Option<(TextureId, TextureId)>,
    /// Where each room's lamp hangs.
    pub lamps: [Vec3; PLACES],
}

/// Uniforms, packed in the order their pipeline declares them.
#[derive(Default)]
struct Block(Vec<f32>);

impl Block {
    fn f(mut self, v: f32) -> Self {
        self.0.push(v);
        self
    }
    fn v2(mut self, x: f32, y: f32) -> Self {
        self.0.extend([x, y]);
        self
    }
    fn v3(mut self, v: Vec3) -> Self {
        self.0.extend(v.to_array());
        self
    }
    fn v4(mut self, v: [f32; 4]) -> Self {
        self.0.extend(v);
        self
    }
    fn rgb(mut self, c: Color) -> Self {
        self.0.extend([c.r, c.g, c.b]);
        self
    }
    fn m(mut self, m: &Mat4) -> Self {
        self.0.extend(m.to_cols_array());
        self
    }
    fn apply(&self, gl: &mut dyn RenderingBackend) {
        gl.apply_uniforms_from_bytes(self.0.as_ptr().cast(), self.0.len() * 4);
    }
}

type Uniforms = &'static [(&'static str, UniformType, usize)];

const SHIP: &[(&str, UniformType, usize)] = &[
    ("M", UniformType::Mat4, 1),
    ("W", UniformType::Mat4, 1),
    ("O", UniformType::Float3, 1),
    ("E", UniformType::Float3, 1),
    ("Z", UniformType::Float3, 1),
    ("L", UniformType::Float4, 1),
    ("fd", UniformType::Float1, 1),
    ("deck", UniformType::Float1, 1),
    ("mode", UniformType::Float1, 1),
];
const SHIP_LIT: &[(&str, UniformType, usize)] = &[
    ("M", UniformType::Mat4, 1),
    ("W", UniformType::Mat4, 1),
    ("O", UniformType::Float3, 1),
    ("E", UniformType::Float3, 1),
    ("Z", UniformType::Float3, 1),
    ("L", UniformType::Float4, 1),
    ("fd", UniformType::Float1, 1),
    ("deck", UniformType::Float1, 1),
    ("mode", UniformType::Float1, 1),
    ("lamp", UniformType::Float4, PLACES),
    ("glow", UniformType::Float1, PLACES),
    ("spot", UniformType::Float4, 4),
    ("far", UniformType::Float1, 1),
];
const PRINT: &[(&str, UniformType, usize)] = &[
    ("R", UniformType::Float2, 1),
    ("far", UniformType::Float1, 1),
    ("px", UniformType::Float1, 1),
    ("paint", UniformType::Float1, 1),
    ("now", UniformType::Float1, 1),
    ("two", UniformType::Float1, 1),
    ("ink", UniformType::Float3, 1),
    ("soft", UniformType::Float3, 1),
    ("s0", UniformType::Float3, 1),
    ("s1", UniformType::Float3, 1),
    ("s2", UniformType::Float3, 1),
    ("scr", UniformType::Float3, 1),
    ("lit", UniformType::Float3, 1),
    ("halo", UniformType::Float4, 1),
];
const MARK: &[(&str, UniformType, usize)] = &[
    ("M", UniformType::Mat4, 1),
    ("R", UniformType::Float2, 1),
    ("far", UniformType::Float1, 1),
    ("px", UniformType::Float1, 1),
];
const PERSON: &[(&str, UniformType, usize)] = &[
    ("M", UniformType::Mat4, 1),
    ("C", UniformType::Float3, 1),
    ("X", UniformType::Float3, 1),
    ("Y", UniformType::Float3, 1),
    ("SZ", UniformType::Float2, 1),
    ("cell", UniformType::Float4, 1),
    ("fl", UniformType::Float1, 1),
    ("R", UniformType::Float2, 1),
    ("N", UniformType::Float2, 1),
    ("far", UniformType::Float1, 1),
    ("px", UniformType::Float1, 1),
    ("fine", UniformType::Float1, 1),
    ("ghost", UniformType::Float1, 1),
    ("shade", UniformType::Float1, 1),
    ("ink", UniformType::Float3, 1),
    ("rim", UniformType::Float3, 1),
    ("side", UniformType::Float3, 1),
    ("water", UniformType::Float3, 1),
];

fn pipeline(
    gl: &mut dyn RenderingBackend,
    source: (&str, &str),
    images: &[&str],
    uniforms: Uniforms,
    attributes: &[VertexAttribute],
    params: PipelineParams,
) -> Result<Pipeline, String> {
    let shader = gl
        .new_shader(
            ShaderSource::Glsl {
                vertex: source.0,
                fragment: source.1,
            },
            ShaderMeta {
                images: images.iter().map(|&i| i.to_owned()).collect(),
                uniforms: UniformBlockLayout {
                    uniforms: uniforms
                        .iter()
                        .map(|&(n, t, count)| UniformDesc::new(n, t).array(count))
                        .collect(),
                },
            },
        )
        .map_err(|e| e.to_string())?;
    Ok(gl.new_pipeline(&[BufferLayout::default()], attributes, shader, params))
}

fn mesh(gl: &mut dyn RenderingBackend, vertices: &[u8], indices: &[u16]) -> Bindings {
    Bindings {
        vertex_buffers: vec![gl.new_buffer(
            BufferType::VertexBuffer,
            BufferUsage::Immutable,
            BufferSource::slice(vertices),
        )],
        index_buffer: gl.new_buffer(
            BufferType::IndexBuffer,
            BufferUsage::Immutable,
            BufferSource::slice(indices),
        ),
        images: Vec::new(),
    }
}

/// Bytes to a vertex of the ship.
const STRIDE: usize = 20;

fn position(v: &[u8]) -> Vec3 {
    let f = |i: usize| f32::from_le_bytes([v[i], v[i + 1], v[i + 2], v[i + 3]]);
    vec3(f(0), f(4), f(8))
}

/// Which hatch of the rules a name in the mesh is, and in what state.
fn leaf(name: &str) -> Option<(usize, Leaf)> {
    let mut words = name.split(' ');
    if words.next() != Some("door") {
        return None;
    }
    let deck = u8::from(words.next()? == "B");
    let (x, y): (i8, i8) = (words.next()?.parse().ok()?, words.next()?.parse().ok()?);
    let state = match words.next()? {
        "open" => Leaf::Open,
        "locked" => Leaf::Locked,
        _ => Leaf::Sealed,
    };
    let door = wnrpg_heist::deck::DOORS
        .iter()
        .position(|d| (d.at.deck, d.at.x, d.at.y) == (deck, x, y))?;
    Some((door, state))
}

/// What the mesh calls the fins, teeth and tail. They are left out of
/// pictures from inside, where they would show through a wall that is not
/// drawn.
const OUTER: &str = "vessel";
/// And the lantern on the end of the lure, which can be taken.
const LANTERN: &str = "lantern";

/// Put the ship on the graphics card, a room at a time, so that rooms out of
/// sight are not drawn.
fn pieces(gl: &mut dyn RenderingBackend, doc: &Json, bin: &[u8]) -> Option<Vec<Piece>> {
    // Chunks of one room and one state go in together while they fit.
    type Batch = (String, Vec<u8>, Vec<u16>);
    let mut batches: Vec<Batch> = Vec::new();
    for c in doc.get("chunks").list() {
        let name = c.get("name").text();
        let key = if name.starts_with("door") || name == OUTER || name == LANTERN {
            name.to_owned()
        } else {
            c.get("room").text().to_owned()
        };
        let (from, n) = (c.get("vertex_offset").size(), c.get("vertices").size());
        let vertices = bin.get(from..from + n * STRIDE)?;
        let (from, count) = (c.get("index_offset").size(), c.get("indices").size());
        let indices = bin.get(from..from + count * 2)?;
        let fits = |b: &Batch| b.0 == key && b.1.len() / STRIDE + n < usize::from(u16::MAX);
        let at = batches.iter().position(fits).unwrap_or_else(|| {
            batches.push((key, Vec::new(), Vec::new()));
            batches.len() - 1
        });
        let batch = &mut batches[at];
        let base = (batch.1.len() / STRIDE) as u16;
        batch.1.extend_from_slice(vertices);
        let pairs = indices
            .chunks_exact(2)
            .map(|p| u16::from_le_bytes([p[0], p[1]]));
        batch.2.extend(pairs.map(|i| i + base));
    }
    let made = batches.iter().map(|(name, vertices, indices)| {
        let corners = vertices.chunks_exact(STRIDE).map(position);
        let (low, high) = corners.fold(
            (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)),
            |(a, b), p| (a.min(p), b.max(p)),
        );
        Piece {
            bindings: mesh(gl, vertices, indices),
            count: i32::try_from(indices.len()).unwrap_or(0),
            low,
            high,
            leaf: leaf(name),
            outer: name == OUTER || name == LANTERN,
            lantern: name == LANTERN,
        }
    });
    Some(made.collect())
}

/// The top of the water in each room, drawn at whatever height it has got to.
fn surfaces(gl: &mut dyn RenderingBackend, key: u8) -> Vec<Option<Piece>> {
    let mut out = vec![None];
    for (r, room) in wnrpg_heist::deck::ROOMS.iter().enumerate() {
        let (x0, x1) = (f32::from(room.x), f32::from(room.x + room.w));
        let (y0, y1) = (9.0 - f32::from(room.y + room.h), 9.0 - f32::from(room.y));
        let z = super::camera::floor(room.deck);
        let mut bytes = Vec::with_capacity(4 * STRIDE);
        for (x, y) in [(x0, y0), (x1, y0), (x1, y1), (x0, y1)] {
            for f in [x, y, z] {
                bytes.extend_from_slice(&f.to_le_bytes());
            }
            // Up, water, this room, part of the floor.
            bytes.extend_from_slice(&[0, 0, 127, key, r as u8 + 1, 0, 0, 0]);
        }
        out.push(Some(Piece {
            bindings: mesh(gl, &bytes, &[0, 1, 2, 0, 2, 3]),
            count: 6,
            low: vec3(x0, y0, z),
            high: vec3(x1, y1, z + 2.3),
            leaf: None,
            outer: false,
            lantern: false,
        }));
    }
    out
}

impl Printer {
    /// Set up, from `ship.json` and `ship.bin`.
    pub fn new(doc: &Json, bin: &[u8]) -> Result<Self, String> {
        gl_bridge::with(|gl| Self::build(gl, doc, bin))
    }

    #[allow(clippy::too_many_lines)] // Each pass set up in turn, once.
    fn build(gl: &mut dyn RenderingBackend, doc: &Json, bin: &[u8]) -> Result<Self, String> {
        let ship = [
            VertexAttribute::new("a", VertexFormat::Float3),
            VertexAttribute::new("n", VertexFormat::Byte4),
            VertexAttribute::new("k", VertexFormat::Byte4),
        ];
        let flat = [VertexAttribute::new("a", VertexFormat::Float2)];
        let marks = [
            VertexAttribute::new("a", VertexFormat::Float3),
            VertexAttribute::new("c", VertexFormat::Byte4),
        ];
        let solid = || PipelineParams {
            depth_test: Comparison::LessOrEqual,
            depth_write: true,
            ..PipelineParams::default()
        };
        let over = || PipelineParams {
            color_blend: Some(BlendState::new(
                Equation::Add,
                BlendFactor::Value(BlendValue::SourceAlpha),
                BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
            )),
            alpha_blend: Some(BlendState::new(
                Equation::Add,
                BlendFactor::Zero,
                BlendFactor::One,
            )),
            ..PipelineParams::default()
        };
        let what = pipeline(
            gl,
            (shaders::SHIP_VERTEX, &shaders::what()),
            &[],
            SHIP,
            &ship,
            solid(),
        )?;
        let lit = pipeline(
            gl,
            (shaders::SHIP_VERTEX, &shaders::lit()),
            &[],
            SHIP_LIT,
            &ship,
            solid(),
        )?;
        let print = pipeline(
            gl,
            (shaders::FLAT_VERTEX, shaders::PRINT),
            &["A", "B", "T"],
            PRINT,
            &flat,
            PipelineParams::default(),
        )?;
        let mark = pipeline(
            gl,
            (shaders::MARK_VERTEX, shaders::MARK),
            &["B"],
            MARK,
            &marks,
            over(),
        )?;
        let person = pipeline(
            gl,
            (shaders::PERSON_VERTEX, shaders::PERSON),
            &["S", "B", "K", "A"],
            PERSON,
            &flat,
            over(),
        )?;
        let keys = doc.get("keys").list();
        let water = keys.iter().position(|k| k.text() == "water").unwrap_or(0) as u8;
        let quad = |gl: &mut dyn RenderingBackend, corners: [f32; 8]| Bindings {
            vertex_buffers: vec![gl.new_buffer(
                BufferType::VertexBuffer,
                BufferUsage::Immutable,
                BufferSource::slice(&corners),
            )],
            index_buffer: gl.new_buffer(
                BufferType::IndexBuffer,
                BufferUsage::Immutable,
                BufferSource::slice(&[0u16, 1, 2, 0, 2, 3]),
            ),
            images: Vec::new(),
        };
        let every: Vec<u16> = (0..MARKS as u16).collect();
        let stream = (
            gl.new_buffer(
                BufferType::VertexBuffer,
                BufferUsage::Stream,
                BufferSource::empty::<Corner>(MARKS),
            ),
            gl.new_buffer(
                BufferType::IndexBuffer,
                BufferUsage::Immutable,
                BufferSource::slice(&every),
            ),
        );
        let mut lamps = [Vec3::ZERO; PLACES];
        for (i, name) in doc.get("rooms").list().iter().enumerate().take(PLACES) {
            let l = doc.get("lamps").get(name.text());
            lamps[i] = vec3(l.at(0).f32(), l.at(1).f32(), l.at(2).f32());
        }
        // The engine is two rooms high, and has one lamp for both.
        lamps[7] = lamps[1].truncate().extend(1.6);
        Ok(Self {
            what,
            lit,
            print,
            mark,
            person,
            pieces: pieces(gl, doc, bin).ok_or("ship.bin is not what ship.json says")?,
            water: surfaces(gl, water),
            flat: quad(gl, [-1.0, -1.0, 1.0, -1.0, 1.0, 1.0, -1.0, 1.0]),
            stand: quad(gl, [-0.5, 0.0, 0.5, 0.0, 0.5, 1.0, -0.5, 1.0]),
            marks: stream,
            tones: None,
            lamps,
        })
    }

    /// Change inks. Everything printed from now on is in these.
    pub fn ink(&mut self, p: &Palette) {
        let params = |rows: u32| TextureParams {
            format: TextureFormat::RGBA8,
            wrap: TextureWrap::Clamp,
            min_filter: FilterMode::Nearest,
            mag_filter: FilterMode::Nearest,
            width: COLUMNS as u32,
            height: rows,
            ..TextureParams::default()
        };
        let old = self.tones.take();
        self.tones = Some(gl_bridge::with(|gl| {
            if let Some((a, b)) = old {
                forget(gl);
                gl.delete_texture(a);
                gl.delete_texture(b);
            }
            (
                gl.new_texture_from_data_and_format(&p.ship, params(4)),
                gl.new_texture_from_data_and_format(&p.cast, params(3)),
            )
        }));
    }

    /// Print a picture. The ship is only drawn again if the camera or
    /// something about the ship has changed; `force` for new inks is not
    /// needed, since the print is made fresh every time.
    #[allow(clippy::too_many_arguments)]
    pub fn print(
        &self,
        view: &mut View,
        camera: &Camera,
        scene: &Scene,
        figures: &[Figure],
        sheets: &[Option<Sheet>],
        marks: &[Corner],
        palette: &Palette,
        now: f32,
        px: f32,
    ) {
        let Some((tones, costumes)) = self.tones else {
            return;
        };
        let (w, h) = (view.size.0 as f32, view.size.1 as f32);
        let lens = camera.lens(w / h);
        let textures: Vec<Option<TextureId>> = sheets
            .iter()
            .map(|s| s.as_ref().map(|s| s.texture.raw_miniquad_id()))
            .collect();
        let same = view
            .drawn
            .as_ref()
            .is_some_and(|d| d.0 == *camera && d.1 == *scene);
        gl_bridge::with(|gl| {
            if !same {
                self.ship(gl, view, camera, scene, &lens);
            }
            gl.begin_pass(Some(view.page.0), PassAction::Nothing);
            gl.apply_pipeline(&self.print);
            let mut b = self.flat.clone();
            b.images = vec![view.what.1, view.lit.1, tones];
            gl.apply_bindings(&b);
            Block::default()
                .v2(w, h)
                .f(if scene.flat { FAR * 1e4 } else { FAR })
                .f(px)
                .f(palette.paint)
                .f(now)
                .f(if scene.flat { 1.0 } else { 0.0 })
                .rgb(palette.ink)
                .rgb(palette.ship_line)
                .rgb(palette.sea[0])
                .rgb(palette.sea[1])
                .rgb(palette.sea[2])
                .rgb(palette.screen)
                .rgb(palette.light)
                .v4(halo(camera, &lens, scene))
                .apply(gl);
            gl.draw(0, 6, 1);
            let marks = &marks[..marks.len().min(MARKS)];
            if !marks.is_empty() {
                gl.buffer_update(self.marks.0, BufferSource::slice(marks));
                gl.apply_pipeline(&self.mark);
                gl.apply_bindings(&Bindings {
                    vertex_buffers: vec![self.marks.0],
                    index_buffer: self.marks.1,
                    images: vec![view.lit.1],
                });
                Block::default()
                    .m(&lens.all)
                    .v2(w, h)
                    .f(FAR)
                    .f(px)
                    .apply(gl);
                gl.draw(0, i32::try_from(marks.len()).unwrap_or(0), 1);
            }
            let mut order: Vec<&Figure> = figures.iter().collect();
            let far = |f: &Figure| (lens.eye - f.at).dot(lens.back);
            order.sort_by(|a, b| far(b).total_cmp(&far(a)));
            for f in order {
                let (Some(Some(sheet)), Some(Some(texture))) =
                    (sheets.get(f.sheet), textures.get(f.sheet))
                else {
                    continue;
                };
                self.figure(gl, view, f, sheet, *texture, costumes, palette, &lens, px);
            }
            gl.end_render_pass();
        });
        if !same {
            view.drawn = Some((camera.clone(), scene.clone()));
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn figure(
        &self,
        gl: &mut dyn RenderingBackend,
        view: &View,
        f: &Figure,
        sheet: &Sheet,
        texture: TextureId,
        costumes: TextureId,
        palette: &Palette,
        lens: &Lens,
        px: f32,
    ) {
        let (w, h) = (view.size.0 as f32, view.size.1 as f32);
        let all = vec4(sheet.texture.width(), sheet.texture.height(), 0.0, 0.0);
        let Some(&[x, y, wide, tall, left, top]) = sheet.cells.get(f.cell) else {
            return;
        };
        // Up is mostly the ship's up and partly the picture's, so that
        // nobody is squashed when seen from above.
        let up = (lens.up * 0.35 + vec3(0.0, 0.0, 0.65)).normalize();
        let unit = sheet.unit * f.grow;
        let middle = wide.mul_add(0.5, left) * unit;
        let middle = if f.mirrored { -middle } else { middle };
        // How many of its pixels there are to one on the screen.
        let metre = lens
            .project(f.at + up)
            .zip(lens.project(f.at + up + lens.up * 0.1))
            .map_or(1.0, |(a, b)| (a.y - b.y).abs() * h * 10.0);
        let fine = 1.0 / (metre * unit).max(0.05);
        gl.apply_pipeline(&self.person);
        let mut b = self.stand.clone();
        b.images = vec![texture, view.lit.1, costumes, view.what.1];
        gl.apply_bindings(&b);
        Block::default()
            .m(&lens.all)
            .v3(f.at + lens.right * middle - up * ((top + tall) * unit))
            .v3(lens.right)
            .v3(up)
            .v2(wide * unit, tall * unit)
            .v4([x / all.x, y / all.y, wide / all.x, tall / all.y])
            .f(f32::from(u8::from(f.mirrored)))
            .v2(w, h)
            .v2(all.x, all.y)
            .f(if f.sight == Sight::Clear {
                FAR * 1e4
            } else {
                FAR
            })
            .f(px)
            .f(fine.max(0.25))
            .f(match f.sight {
                Sight::Ghost => 1.0,
                Sight::Solid => -1.0,
                Sight::Through | Sight::Clear => 0.0,
            })
            .f(f.shade)
            .rgb(palette.ink)
            .rgb(palette.rim)
            .rgb(f.side)
            .rgb(palette.water[1])
            .apply(gl);
        gl.draw(0, 6, 1);
    }

    /// The first two passes.
    fn ship(
        &self,
        gl: &mut dyn RenderingBackend,
        view: &View,
        camera: &Camera,
        scene: &Scene,
        lens: &Lens,
    ) {
        let seen: Vec<&Piece> = self
            .pieces
            .iter()
            .filter(|p| p.leaf.is_none_or(|(d, s)| scene.hatches[d] == s))
            .filter(|p| !(p.outer && camera.inside))
            .filter(|p| !p.lantern || scene.lantern)
            .filter(|p| lens.sees(p.low, p.high))
            .collect();
        for (pass, pipe, lit) in [
            (view.what.0, &self.what, false),
            (view.lit.0, &self.lit, true),
        ] {
            let clear = if lit {
                (1.0, 1.0, 0.0, 0.0)
            } else {
                (0.0, 0.0, 0.0, 0.0)
            };
            gl.begin_pass(
                Some(pass),
                PassAction::clear_color(clear.0, clear.1, clear.2, clear.3),
            );
            gl.apply_pipeline(pipe);
            let block = |lift: f32| {
                let mut b = Block::default()
                    .m(&lens.all)
                    .m(&lens.view)
                    .v3(vec3(0.0, 0.0, lift))
                    .v3(lens.eye)
                    .v3(lens.back)
                    .v4(camera.hole(view.size.0 as f32 / view.size.1 as f32))
                    .f(camera.reach())
                    .f(camera.deck())
                    .f(match (camera.inside, camera.pulled > 0.5) {
                        (true, _) => 1.0,
                        (false, true) => -1.0,
                        (false, false) => 0.0,
                    });
                if lit {
                    for (at, on) in self.lamps.iter().zip(scene.lamps) {
                        b = b.v4([at.x, at.y, at.z, on]);
                    }
                    for on in scene.glow {
                        b = b.f(f32::from(u8::from(on)));
                    }
                    for (at, on) in scene.spots {
                        b = b.v4([at.x, at.y, at.z, on]);
                    }
                    b = b.f(FAR);
                }
                b
            };
            let dry = block(0.0);
            for p in &seen {
                gl.apply_bindings(&p.bindings);
                dry.apply(gl);
                gl.draw(0, p.count, 1);
            }
            for (p, depth) in self.water.iter().zip(scene.water) {
                let Some(p) = p.as_ref().filter(|_| depth > 0.01) else {
                    continue;
                };
                if lens.sees(p.low, p.high) {
                    gl.apply_bindings(&p.bindings);
                    block(depth).apply(gl);
                    gl.draw(0, p.count, 1);
                }
            }
            gl.end_render_pass();
        }
    }
}

/// The lantern it dangles in front of itself, as the shader has it.
pub const LURE: Vec3 = vec3(26.5, 4.5, 6.75);

/// Where the lantern is in the picture, counting up from the bottom, how far
/// its light carries through the water, and how bright it is.
fn halo(camera: &Camera, lens: &Lens, scene: &Scene) -> [f32; 4] {
    // From inside, whatever sea there is to see is not that bit of it.
    let at = lens.project(LURE).filter(|_| !camera.inside);
    at.map_or([0.0, 0.0, 1.0, 0.0], |p| {
        let near = lens.eye.distance(LURE) * (camera.fov * 0.5).to_radians().tan();
        [p.x, 1.0 - p.y, 5.5 / near.max(1.0), scene.lamps[0]]
    })
}

/// A camera worked out for one shape of picture.
pub struct Lens {
    pub all: Mat4,
    pub view: Mat4,
    pub eye: Vec3,
    /// From what it looks at towards the camera.
    pub back: Vec3,
    pub right: Vec3,
    pub up: Vec3,
}

impl Lens {
    /// Whether any of a box might be in the picture.
    fn sees(&self, low: Vec3, high: Vec3) -> bool {
        let corners = (0..8).map(|i| {
            let pick = |bit: i32, a: f32, b: f32| if i & bit == 0 { a } else { b };
            let p = vec3(
                pick(1, low.x, high.x),
                pick(2, low.y, high.y),
                pick(4, low.z, high.z),
            );
            self.all * p.extend(1.0)
        });
        let corners: Vec<_> = corners.collect();
        // Off the same side of the picture, every one of them.
        !(corners.iter().all(|c| c.x < -c.w)
            || corners.iter().all(|c| c.x > c.w)
            || corners.iter().all(|c| c.y < -c.w)
            || corners.iter().all(|c| c.y > c.w)
            || corners.iter().all(|c| c.w < 0.0))
    }

    /// Where something in the ship is in the picture, 0 to 1 from the top
    /// left, if it is in front of the camera.
    #[must_use]
    pub fn project(&self, at: Vec3) -> Option<Vec2> {
        let c = self.all * at.extend(1.0);
        (c.w > 0.05).then(|| {
            Vec2::new(
                (c.x / c.w).mul_add(0.5, 0.5),
                (c.y / c.w).mul_add(-0.5, 0.5),
            )
        })
    }

    /// The ray through a point of the picture.
    #[must_use]
    pub fn ray(&self, at: Vec2) -> Vec3 {
        let far =
            self.all.inverse() * vec4(at.x.mul_add(2.0, -1.0), at.y.mul_add(-2.0, 1.0), 1.0, 1.0);
        (far.truncate() / far.w - self.eye).normalize()
    }
}

impl View {
    /// A blank picture of this size, in pixels.
    #[must_use]
    pub fn new(width: u32, height: u32) -> Self {
        let size = (width.clamp(8, 4096), height.clamp(8, 4096));
        let params = |format, filter| TextureParams {
            format,
            wrap: TextureWrap::Clamp,
            min_filter: filter,
            mag_filter: filter,
            width: size.0,
            height: size.1,
            ..TextureParams::default()
        };
        let (what, lit, page, depths) = gl_bridge::with(|gl| {
            let mut depths = Vec::new();
            let mut target = |filter, deep: bool| {
                let colour = gl.new_render_texture(params(TextureFormat::RGBA8, filter));
                let depth = deep.then(|| {
                    gl.new_render_texture(params(TextureFormat::Depth, FilterMode::Nearest))
                });
                depths.extend(depth);
                (gl.new_render_pass(colour, depth), colour)
            };
            let what = target(FilterMode::Nearest, true);
            let lit = target(FilterMode::Nearest, true);
            let page = target(FilterMode::Linear, false);
            (what, lit, page, [depths[0], depths[1], page.1])
        });
        Self {
            size,
            what,
            lit,
            page,
            depths,
            picture: Texture2D::from_miniquad_texture(page.1),
            drawn: None,
        }
    }

    /// Whether it is this size already.
    #[must_use]
    pub const fn fits(&self, width: u32, height: u32) -> bool {
        self.size.0 == width && self.size.1 == height
    }
}

/// Let go of every texture that is bound. miniquad remembers what it bound
/// last, and would bind a deleted one again, or think that a new one with the
/// same name already was.
fn forget(gl: &mut dyn RenderingBackend) {
    // For WebGL, this is all that ending a frame does.
    gl.commit_frame();
}

impl Drop for View {
    fn drop(&mut self) {
        gl_bridge::with(|gl| {
            forget(gl);
            for (pass, colour) in [self.what, self.lit, self.page] {
                gl.delete_render_pass(pass);
                gl.delete_texture(colour);
            }
            for depth in &self.depths[..2] {
                gl.delete_texture(*depth);
            }
        });
    }
}

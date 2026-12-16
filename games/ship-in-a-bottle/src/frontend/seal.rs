//! Making the window solid.
//!
//! In a browser the canvas has an alpha channel, and drawing something
//! half-transparent leaves the canvas itself half-transparent there. What is
//! behind it then shows around the edges of every letter. Nothing else in
//! this collection draws words over pale paper at this size, where it can be
//! seen. So the last thing to be drawn is alpha, and nothing but alpha.

use macroquad::miniquad::PipelineParams;
use macroquad::prelude::{
    Material, MaterialParams, ShaderSource, WHITE, draw_rectangle, gl_use_default_material,
    gl_use_material, load_material, screen_height, screen_width,
};

const VERTEX: &str = "#version 100
attribute vec3 position;
uniform mat4 Model;
uniform mat4 Projection;
void main() { gl_Position = Projection * Model * vec4(position, 1.0); }";

const FRAGMENT: &str = "#version 100
precision lowp float;
void main() { gl_FragColor = vec4(1.0); }";

#[derive(Debug)]
pub struct Seal(Material);

impl Seal {
    pub fn new() -> Result<Self, String> {
        let source = ShaderSource::Glsl {
            vertex: VERTEX,
            fragment: FRAGMENT,
        };
        let params = MaterialParams {
            pipeline_params: PipelineParams {
                color_write: (false, false, false, true),
                ..PipelineParams::default()
            },
            ..MaterialParams::default()
        };
        load_material(source, params)
            .map(Self)
            .map_err(|e| e.to_string())
    }

    pub fn draw(&self) {
        gl_use_material(&self.0);
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), WHITE);
        gl_use_default_material();
    }
}

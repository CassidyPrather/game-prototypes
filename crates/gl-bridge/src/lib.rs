//! The one door from macroquad to the graphics context under it.
//!
//! macroquad uploads every triangle it draws on every frame. That is right
//! for sprites and wrong for a ship of two hundred thousand, which has to sit
//! in a buffer on the graphics card and stay there. miniquad, which macroquad
//! is built on, does exactly that, but macroquad only hands it over through
//! an `unsafe` function. The rest of the workspace forbids unsafe code, so
//! that call lives here, alone, and everybody else goes through [`with`].

pub use macroquad::miniquad;

use miniquad::RenderingBackend;

/// Use the graphics context directly, after macroquad has finished what it
/// had batched up.
///
/// macroquad sets its own state again before it next draws, so whatever
/// pipeline or pass is left bound here does not matter. Do not draw with
/// macroquad inside `f`: use what it is given.
pub fn with<R>(f: impl FnOnce(&mut dyn RenderingBackend) -> R) -> R {
    // SAFETY: macroquad's context is a global that lives as long as the
    // program, and it checks that it is being used from the thread that made
    // it. What makes the function unsafe is that it hands out a second
    // mutable reference to it. Ours does not outlive this call, and nothing
    // in macroquad runs during it, short of `f` breaking the rule above.
    #[allow(unsafe_code)]
    let mut gl = unsafe { macroquad::window::get_internal_gl() };
    gl.flush();
    f(gl.quad_context)
}

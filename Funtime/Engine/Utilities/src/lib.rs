pub mod bloom;
pub mod font;
pub mod framebuffer;
pub mod rng;

pub use bloom::{apply_emissive_bloom, BloomBuffer};
pub use font::{glyph, text_width};
pub use framebuffer::{lerp_rgb, lerp_u8, unpack, FrameBuffer, SpritePixels};
pub use rng::{hash2, FastRng, Mulberry32};

pub const VIEW_W: usize = 480;
pub const VIEW_H: usize = 270;
pub const VIEW_W_F: f32 = 480.0;
pub const VIEW_H_F: f32 = 270.0;

use std::fmt::Write;

use pixel_raid_core::{VIEW_H, VIEW_W};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Layout {
    pub ox: u16,
    pub oy: u16,
    pub draw_w: u16,
    pub char_h: u16,
}

impl Layout {
    pub fn as_tuple(self) -> (u16, u16, u16, u16) {
        (self.ox, self.oy, self.draw_w, self.char_h)
    }
}

pub fn compute_layout(term_w: u16, term_h: u16) -> Layout {
    let tw = term_w.max(20) as usize;
    let th = term_h.saturating_sub(1).max(8) as usize;
    // Each character cell displays 1x2 virtual pixels (roughly square half-blocks).
    let max_px_w = tw;
    let max_px_h = th * 2;
    let (draw_w, draw_px_h) = if max_px_w * VIEW_H > max_px_h * VIEW_W {
        let dh = max_px_h;
        let dw = (dh * VIEW_W / VIEW_H).max(16);
        (dw, dh)
    } else {
        let dw = max_px_w;
        let dh = (dw * VIEW_H / VIEW_W).max(8);
        (dw, dh)
    };
    let char_h = (draw_px_h / 2).max(4);
    let ox = ((tw.saturating_sub(draw_w)) / 2) as u16;
    let oy = ((th.saturating_sub(char_h)) / 2) as u16;
    Layout {
        ox,
        oy,
        draw_w: draw_w as u16,
        char_h: char_h as u16,
    }
}

#[inline]
fn pack_rgb(r: u8, g: u8, b: u8) -> u32 {
    ((r as u32) << 16) | ((g as u32) << 8) | (b as u32)
}

/// Half-block ANSI renderer with per-cell diffing and stateful SGR caching.
/// Only emits ANSI escape codes for cells whose top/bottom RGB values changed since the previous frame.
pub struct HalfBlockRenderer {
    prev_cells: Vec<(u32, u32)>,
    prev_layout: Option<Layout>,
    prev_term: (u16, u16),
    prev_auto_fire: Option<bool>,
    pub out_buf: String,
}

impl HalfBlockRenderer {
    pub fn new() -> Self {
        Self {
            prev_cells: Vec::new(),
            prev_layout: None,
            prev_term: (0, 0),
            prev_auto_fire: None,
            out_buf: String::with_capacity(64 * 1024),
        }
    }

    pub fn invalidate(&mut self) {
        self.prev_layout = None;
        self.prev_auto_fire = None;
    }

    pub fn render_diff(
        &mut self,
        frame: &[u8],
        layout: Layout,
        term_w: u16,
        term_h: u16,
        auto_fire: bool,
    ) -> &str {
        self.out_buf.clear();
        let dw = layout.draw_w as usize;
        let ch = layout.char_h as usize;
        let dh_px = ch * 2;
        let total_cells = dw * ch;

        let full_redraw = self.prev_layout != Some(layout) || self.prev_term != (term_w, term_h);
        if full_redraw {
            self.prev_layout = Some(layout);
            self.prev_term = (term_w, term_h);
            self.prev_cells.resize(total_cells, (u32::MAX, u32::MAX));
            self.prev_cells.fill((u32::MAX, u32::MAX));
            self.prev_auto_fire = None;
        }

        let mut last_fg = u32::MAX;
        let mut last_bg = u32::MAX;

        for row in 0..ch {
            let y_top = ((row * 2) * VIEW_H / dh_px).min(VIEW_H - 1);
            let y_bot = ((row * 2 + 1) * VIEW_H / dh_px).min(VIEW_H - 1);
            let top_row_off = y_top * VIEW_W;
            let bot_row_off = y_bot * VIEW_W;
            let cell_row_off = row * dw;
            let mut cursor_synced = false;

            for col in 0..dw {
                let sx = (col * VIEW_W / dw).min(VIEW_W - 1);
                let ti = (top_row_off + sx) * 4;
                let bi = (bot_row_off + sx) * 4;
                let fg = pack_rgb(frame[ti], frame[ti + 1], frame[ti + 2]);
                let bg = pack_rgb(frame[bi], frame[bi + 1], frame[bi + 2]);

                let cell_idx = cell_row_off + col;
                if self.prev_cells[cell_idx] == (fg, bg) {
                    cursor_synced = false;
                    continue;
                }
                self.prev_cells[cell_idx] = (fg, bg);

                if !cursor_synced {
                    let _ = write!(self.out_buf, "\x1b[{};{}H", layout.oy as usize + row + 1, layout.ox as usize + col + 1);
                    cursor_synced = true;
                }
                if fg != last_fg {
                    let _ = write!(self.out_buf, "\x1b[38;2;{};{};{}m", (fg >> 16) & 0xFF, (fg >> 8) & 0xFF, fg & 0xFF);
                    last_fg = fg;
                }
                if bg != last_bg {
                    let _ = write!(self.out_buf, "\x1b[48;2;{};{};{}m", (bg >> 16) & 0xFF, (bg >> 8) & 0xFF, bg & 0xFF);
                    last_bg = bg;
                }
                self.out_buf.push('▀');
            }
        }

        if self.prev_auto_fire != Some(auto_fire) || full_redraw {
            self.prev_auto_fire = Some(auto_fire);
            let status_row = term_h.max(1);
            let auto_tag = if auto_fire { "ON " } else { "OFF" };
            let bar = format!(
                " Funtime v{} | [A/D/W/S] AIM/MOVE  [SPACE] JUMP  [J/Z] FIRE  [C] AUTO:{}  [TAB] CD  [Q] QUIT",
                env!("CARGO_PKG_VERSION"),
                auto_tag
            );
            let trimmed: String = bar.chars().take(term_w as usize).collect();
            let _ = write!(
                self.out_buf,
                "\x1b[{};1H\x1b[0m\x1b[48;2;14;11;28m\x1b[38;2;165;243;252m{:<width$}\x1b[0m",
                status_row,
                trimmed,
                width = term_w as usize
            );
        }

        &self.out_buf
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_halfblock_cell_diff_skips_unchanged_frames() {
        let mut r = HalfBlockRenderer::new();
        let mut frame = vec![0u8; VIEW_W * VIEW_H * 4];
        let layout = compute_layout(80, 24);

        let first = r.render_diff(&frame, layout, 80, 24, false);
        assert!(!first.is_empty());

        // Identical frame should produce zero bytes of ANSI output
        let second = r.render_diff(&frame, layout, 80, 24, false);
        assert!(second.is_empty(), "Expected 0 ANSI bytes on unchanged frame, got {}", second.len());

        // Mutating one pixel should emit a tiny localized diff rather than redrawing everything
        frame[0] = 255;
        frame[1] = 128;
        frame[2] = 64;
        let partial = r.render_diff(&frame, layout, 80, 24, false);
        assert!(!partial.is_empty());
        assert!(partial.len() < 128);
    }
}

use funtime_common::{HitButton, UiAction, VIEW_H, VIEW_W};
use funtime_utilities::FrameBuffer;

const RAW_CHANGELOG: &str = include_str!("../../../../../CHANGELOG.md");

pub struct ChangelogEntry {
    pub version: String,
    pub date: String,
    pub lines: Vec<(String, u32)>,
}

pub struct ChangelogMenu {
    pub entries: Vec<ChangelogEntry>,
    pub entry_idx: usize,
    pub scroll: usize,
}

impl ChangelogMenu {
    pub fn new() -> Self {
        Self {
            entries: parse_changelog(RAW_CHANGELOG),
            entry_idx: 0,
            scroll: 0,
        }
    }

    pub fn prev_version(&mut self) {
        if !self.entries.is_empty() && self.entry_idx > 0 {
            self.entry_idx -= 1;
            self.scroll = 0;
        }
    }

    pub fn next_version(&mut self) {
        if self.entry_idx + 1 < self.entries.len() {
            self.entry_idx += 1;
            self.scroll = 0;
        }
    }

    pub fn scroll_up(&mut self) {
        self.scroll = self.scroll.saturating_sub(2);
    }

    pub fn scroll_down(&mut self) {
        let max_lines = self.entries.get(self.entry_idx).map_or(0, |e| e.lines.len());
        let visible = 14usize;
        if max_lines > visible {
            self.scroll = (self.scroll + 2).min(max_lines - visible);
        }
    }

    pub fn render(&self, fb: &mut FrameBuffer, buttons: &mut Vec<HitButton>) {
        fb.fill_rect_alpha(0, 0, VIEW_W as i32, VIEW_H as i32, 0xFF06040E, 0.90);
        let mx = 26;
        let my = 14;
        let mw = VIEW_W as i32 - 52;
        let mh = VIEW_H as i32 - 28;
        fb.fill_rect(mx, my, mw, mh, 0xFF0E0B1C);
        fb.draw_rect_border(mx, my, mw, mh, 0xFF4DE2FF);

        fb.draw_text(
            &format!("FUNTIME CHANGELOG  ·  v{}", crate::APP_VERSION),
            mx + 12,
            my + 10,
            1,
            0xFFFEF08A,
        );
        draw_btn(fb, buttons, mx + mw - 56, my + 6, 48, 14, "DONE", 0xFF1E3A5F, 0xFFE0F2FE, UiAction::CloseChangelog);

        let gy = my + 26;
        draw_btn(fb, buttons, mx + 12, gy, 24, 15, "◄", 0xFF232946, 0xFFE2E8F0, UiAction::ChangelogPrev);
        if let Some(entry) = self.entries.get(self.entry_idx) {
            fb.fill_rect(mx + 40, gy, mw - 108, 15, 0xFF161C34);
            fb.draw_rect_border(mx + 40, gy, mw - 108, 15, 0xFF4DE2FF);
            let hdr = if entry.date.is_empty() {
                format!("VERSION v{}", entry.version)
            } else {
                format!("VERSION v{}  ({})", entry.version, entry.date)
            };
            fb.draw_text_centered(&hdr, mx + mw / 2 - 10, gy + 4, 1, 0xFF67E8F9);
        }
        draw_btn(fb, buttons, mx + mw - 64, gy, 24, 15, "►", 0xFF232946, 0xFFE2E8F0, UiAction::ChangelogNext);

        let bx = mx + 12;
        let by = gy + 22;
        let bw = mw - 24;
        let bh = mh - 68;
        fb.fill_rect(bx, by, bw, bh, 0xFF090D19);
        fb.draw_rect_border(bx, by, bw, bh, 0xFF2D3558);

        if let Some(entry) = self.entries.get(self.entry_idx) {
            let visible = 14usize;
            for (row_i, (line, col)) in entry.lines.iter().skip(self.scroll).take(visible).enumerate() {
                fb.draw_text(line, bx + 8, by + 7 + row_i as i32 * 11, 1, *col);
            }
            if entry.lines.len() > visible {
                let pct = self.scroll as f32 / (entry.lines.len() - visible) as f32;
                let bar_h = (bh - 12).max(16);
                let thumb_h = ((visible as f32 / entry.lines.len() as f32) * bar_h as f32).round().max(10.0) as i32;
                let thumb_y = by + 6 + ((bar_h - thumb_h) as f32 * pct).round() as i32;
                fb.fill_rect(bx + bw - 6, by + 6, 3, bar_h, 0xFF1A223C);
                fb.fill_rect(bx + bw - 6, thumb_y, 3, thumb_h, 0xFF4DE2FF);
            }
        }

        fb.draw_text_centered(
            "←/→: VERSION  ·  ↑/↓: SCROLL  ·  ESC/ENTER: CLOSE",
            VIEW_W as i32 / 2,
            my + mh - 14,
            1,
            0xFF64748B,
        );
    }
}

fn draw_btn(
    fb: &mut FrameBuffer,
    buttons: &mut Vec<HitButton>,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    label: &str,
    fill: u32,
    fg: u32,
    action: UiAction,
) {
    fb.fill_rect(x, y, w, h, fill);
    fb.draw_rect_border(x, y, w, h, 0xFF06040E);
    fb.draw_text_centered(label, x + w / 2, y + (h - 7) / 2, 1, fg);
    buttons.push(HitButton { x, y, w, h, action });
}

fn strip_md(s: &str) -> String {
    s.replace("**", "").replace('`', "").replace("&amp;", "&")
}

fn wrap_into(out: &mut Vec<(String, u32)>, text: &str, max_chars: usize, color: u32, indent: &str) {
    let mut line = String::new();
    let mut first = true;
    for word in text.split_whitespace() {
        let prefix = if first { "" } else { indent };
        if !line.is_empty() && line.len() + 1 + word.len() > max_chars {
            out.push((line.clone(), color));
            line.clear();
            line.push_str(indent);
            first = false;
        }
        if line.is_empty() && !first {
            line.push_str(prefix);
        }
        if !line.is_empty() && line != indent {
            line.push(' ');
        }
        line.push_str(word);
    }
    if !line.is_empty() {
        out.push((line, color));
    }
}

fn parse_changelog(raw: &str) -> Vec<ChangelogEntry> {
    let mut entries: Vec<ChangelogEntry> = Vec::new();
    let mut current: Option<ChangelogEntry> = None;

    for raw_line in raw.lines() {
        let trimmed = raw_line.trim();
        if let Some(rest) = trimmed.strip_prefix("## ") {
            if let Some(prev) = current.take() {
                entries.push(prev);
            }
            let clean = rest.trim().trim_start_matches('[');
            let (ver, date) = if let Some((v, d)) = clean.split_once(']') {
                (v.trim_start_matches(['v', 'V']).to_string(), d.trim().trim_start_matches('-').trim().to_string())
            } else {
                (clean.to_string(), String::new())
            };
            current = Some(ChangelogEntry {
                version: ver,
                date,
                lines: Vec::new(),
            });
            continue;
        }
        let Some(ref mut entry) = current else {
            continue;
        };
        if trimmed.is_empty() {
            continue;
        }
        if let Some(sec) = trimmed.strip_prefix("### ") {
            if !entry.lines.is_empty() {
                entry.lines.push((String::new(), 0xFF94A3B8));
            }
            entry.lines.push((sec.to_uppercase(), 0xFFFEF08A));
        } else if let Some(bullet) = trimmed.strip_prefix("- ") {
            let clean = strip_md(bullet);
            wrap_into(&mut entry.lines, &format!("* {}", clean), 62, 0xFFE2E8F0, "  ");
        } else {
            let clean = strip_md(trimmed);
            wrap_into(&mut entry.lines, &clean, 62, 0xFFCBD5E1, "  ");
        }
    }
    if let Some(last) = current {
        entries.push(last);
    }
    entries
}

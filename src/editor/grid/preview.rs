//! Interactive preview of a clipped cell. Only the displayed value, never
//! the abbreviated grid label or a pending formula, can reach the clipboard.
use super::*;
use std::sync::Arc;

#[derive(Default)]
pub(super) struct Preview {
    sheet: usize,
    pub(super) at: Coord,
    since: Option<f64>,
    panel: Option<Rect>,
    wheel: Delta,
    enabled: bool,
    copied: bool,
    block: Option<(String, f32, Arc<ParagraphLayout>)>,
}
impl Preview {
    pub(super) fn begin(&mut self, ui: &Pane, sheet: usize, idle: bool) -> bool {
        let pointer = ui.input(|i| i.pointer);
        let enabled = idle
            && ui.is_enabled()
            && !Popup::is_any_open(ui.ctx())
            && !ui.input(|i| i.key_pressed(Key::Escape));
        if !enabled || self.sheet != sheet {
            *self = Self::default();
        }
        self.sheet = sheet;
        let inside = self
            .panel
            .is_some_and(|r| pointer.interact_pos().is_some_and(|p| r.contains(p)));
        self.enabled = enabled && (inside || !pointer.primary_down());
        // The sheet scroller runs first. Reserve wheel input over the panel,
        // including at its scroll boundaries, so it cannot move the source row.
        self.wheel = if inside {
            ui.input_mut(|i| std::mem::take(&mut i.scroll))
        } else {
            Delta::ZERO
        };
        inside
    }

    pub(super) fn show(&mut self, ui: &Pane, cell: Option<(Coord, Rect, String)>, inside: bool) {
        let Some((at, anchor, value)) = cell.filter(|_| self.enabled) else {
            *self = Self::default();
            return;
        };
        let now = ui.input(|i| i.time).unwrap_or_default();
        if self.at != at {
            self.at = at;
            self.since = None;
            self.panel = None;
            self.block = None;
            self.copied = false;
        }
        let remaining = 0.5 - (now - *self.since.get_or_insert(now));
        if self.panel.is_none() && remaining > 0. {
            ui.ctx()
                .request_repaint_after(Duration::from_secs_f64(remaining.min(0.5)));
            return;
        }
        let screen = ui.ctx().content_rect().shrink(6.);
        let width = screen.width().min(520.);
        let above = anchor.top() - screen.top();
        let below = screen.bottom() - anchor.bottom();
        let room = above.max(below).min(320.);
        if width < 180. || room < 72. {
            return;
        }
        if !self
            .block
            .as_ref()
            .is_some_and(|(old, w, _)| *old == value && *w == width)
        {
            let normalized = value.replace("\r\n", "\n").replace('\r', "\n");
            let block = ui
                .painter()
                .layout(normalized, font(13.), TEXT, width - 36.);
            self.block = Some((value, width, block));
            self.copied = false;
        }
        let (original, _, block) = self.block.as_ref().unwrap();
        let height = (block.size().y + 54.).min(room);
        let y = if below >= height {
            anchor.bottom()
        } else {
            anchor.top() - height
        };
        let x = anchor
            .left()
            .clamp(screen.left(), (screen.right() - width).max(screen.left()));
        let rect = Rect::from_min_size(pos2(x, y), vec2(width, height));
        self.panel = Some(rect);
        let id = ui.id().with(("cell-preview", self.sheet, at));
        let panel = Pane::layer(ui.ctx(), id, rect, Order::Foreground);
        panel.interact(rect, id.with("background"), Interaction::click());
        let p = panel.painter().with_clip_rect(rect);
        frame(&p, rect, 7, WHITE, LINE);
        label(
            &p,
            rect.min + vec2(12., 17.),
            Align2::LEFT_CENTER,
            format!("{}  ·  内容预览", address(at)),
            heavy(13.),
            INK,
        );
        let button = Rect::from_min_size(rect.right_top() + vec2(-86., 4.), vec2(80., 26.));
        let hit = panel
            .interact(button, id.with("copy"), Interaction::click())
            .on_hover_cursor(Cursor::PointingHand);
        if hit.clicked() {
            ui.ctx().copy_text(original.clone());
            self.copied = true;
        }
        p.rect_filled(button, 5, if hit.hovered() { HOVER } else { PALE });
        label(
            &p,
            button.center(),
            Align2::CENTER_CENTER,
            if self.copied {
                "已复制"
            } else {
                "复制全文"
            },
            heavy(12.),
            GREEN,
        );
        line(
            &p,
            rect.min + vec2(1., 34.),
            rect.right_top() + vec2(-1., 34.),
            LINE,
        );
        let body = Rect::from_min_max(rect.min + vec2(12., 43.), rect.max - vec2(5., 8.));
        let mut contents = Pane::layer(ui.ctx(), id.with("body"), body, Order::Foreground);
        contents.set_clip_rect(body);
        if inside {
            ui.input_mut(|i| i.scroll = self.wheel);
        }
        let mut scroll = Scroller::vertical().auto_shrink([false, false]);
        if !inside {
            scroll = scroll.vertical_scroll_offset(0.);
        }
        scroll.show(&mut contents, |u| {
            u.set_min_height(block.size().y);
            u.painter().paragraph(u.min_rect().min, block.clone());
        });
        if inside {
            ui.input_mut(|i| i.scroll = Delta::ZERO);
        }
    }
}

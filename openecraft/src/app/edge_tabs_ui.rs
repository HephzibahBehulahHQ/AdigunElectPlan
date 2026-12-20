use super::*;
use crate::dock::{Edge, PeekInput};
pub(crate) use openecraft_panes::app::edge_tabs_ui::*;

impl App {
    /// The pane Hide pane to edge hides: the active pane, if it is docked and no document.
    pub(super) fn hide_target(&self) -> Option<Pane> {
        self.active_pane.filter(|p| p.edge().is_some() && crate::dock::find(&self.dock, *p).is_some() && crate::dock::can_close(&self.dock, *p))
    }

    /// The pane Dock pane puts back: the one shown over the dock, the active one or the
    /// one hidden last.
    pub(super) fn dock_target(&self) -> Option<Pane> {
        let hidden = &self.shell.hidden;
        self.peek.pane().or(self.active_pane).filter(|p| hidden.contains(*p)).or_else(|| hidden.last())
    }

    pub(super) fn hide_pane(&mut self, pane: Pane) {
        if self.shell.hidden.hide(&mut self.dock, pane) && self.focus_pane == Some(pane) {
            self.focus_pane = None;
        }
    }

    /// Esc closes the hidden pane shown when it is above every window (`order`: the
    /// windows from the bottom up); `true` if it did.
    pub(super) fn peek_escape(&mut self, order: &[egui::Id]) -> bool {
        let on_top = self.peek.pane().is_some() && order.last() == Some(&peek_id());
        if on_top {
            self.peek.close();
        }
        on_top
    }

    pub(super) fn dock_hidden(&mut self, pane: Pane) {
        self.peek.close();
        if self.shell.hidden.restore(&mut self.dock, pane) {
            self.active_pane = Some(pane);
        }
    }

    /// Reserve space inside overlays only; the native drawing rectangle is unchanged.
    fn studio_top(&self, ctx: &egui::Context) -> f32 {
        if !self.ribbon.chrome[0] && !self.toolbar_visible() { return 8.0; }
        ctx.memory(|m| m.area_rect(egui::Id::unique("adigun-studio-bars")))
            .map(|r| r.bottom() - ctx.content_rect().top() + 8.0)
            .unwrap_or(80.0)
    }

    /// The strips of edge tabs around the dock; what the pointer does on them.
    pub(super) fn edge_tabs(&mut self, ui: &mut egui::Ui) -> PeekInput {
        let mut input = PeekInput::default();
        if self.peek.pane().is_some_and(|p| !self.shell.hidden.contains(p)) {
            self.peek.close();
        }
        let mut dock = None;
        for edge in [Edge::Left, Edge::Right, Edge::Bottom] {
            let mut panes = self.shell.hidden.on(edge);
            if panes.is_empty() {
                continue;
            }
            let panel = match edge {
                Edge::Left => egui::Panel::left("edge_tabs_left"),
                Edge::Right => egui::Panel::right("edge_tabs_right"),
                Edge::Bottom => egui::Panel::bottom("edge_tabs_bottom"),
            };
            let shown = match edge { Edge::Left => self.ribbon.chrome[2], Edge::Right => self.ribbon.chrome[3], Edge::Bottom => self.ribbon.chrome[4] };
            let frame = egui::Frame::NONE.fill(if shown { ui.visuals().panel_fill } else { egui::Color32::TRANSPARENT }).inner_margin(1);
            // The icons and margins already fill STRIP. The default separator
            // adds a point outside the frame, changing the right/bottom cursor
            // when the controls disappear. Reserve identical bounds both ways.
            panel.exact_size(STRIP).show_separator_line(false).resizable(false).frame(frame).show(ui, |ui| {
                if edge != Edge::Bottom && shown {
                    ui.add_space(self.studio_top(ui.ctx()));
                    if edge == Edge::Left {
                        self.icon_cmd(ui, Cmd::NewProject);
                        // Keep the Insert center shortcut in the fixed area once.
                        if self.shell.hidden.edge_of(Pane::Library) == Some(Edge::Left) {
                            panes.retain(|p| *p != Pane::Library);
                            self.edge_control(ui, Pane::Library, edge, &mut input, &mut dock);
                        } else {
                            self.icon_cmd(ui, Cmd::InsertCenter);
                        }
                        ui.separator();
                    }
                }
                // Many or long tabs scroll along the strip (the wheel, without a bar).
                let (scroll, layout) = match edge {
                    Edge::Bottom => (egui::ScrollArea::horizontal(), egui::Layout::left_to_right(egui::Align::Center)),
                    _ => (egui::ScrollArea::vertical(), egui::Layout::top_down(egui::Align::Center)),
                };
                let scroll = scroll.id_salt(("edge_tabs", edge)).auto_shrink(false).scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden);
                scroll.show(ui, |ui| ui.with_layout(layout, |ui| {
                    for pane in panes {
                        if !shown { continue; }
                        self.edge_control(ui, pane, edge, &mut input, &mut dock);
                    }
                }));
            });
        }
        if let Some(p) = dock {
            self.dock_hidden(p);
        }
        // Panel::show advances the parent cursor, leaving max_rect unchanged.
        // Match the exact remaining region used by the drawing tree.
        self.dock_rect = ui.available_rect_before_wrap();
        input
    }

    fn edge_control(&self, ui: &mut egui::Ui, pane: Pane, edge: Edge, input: &mut PeekInput, dock: &mut Option<Pane>) {
        let dock_def = crate::commands::def(Cmd::DockPane);
        let r = self.edge_tab(ui, pane, edge);
        if r.clicked() {
            input.clicked = Some(pane);
        } else if r.hovered() {
            input.tab = Some(pane);
        }
        let title = tr(dock_def.title);
        r.context_menu(|ui| {
            if icons::text_button(ui, dock_def.icon, title).clicked() {
                *dock = Some(pane);
                ui.close();
            }
        });
    }

    fn edge_tab(&self, ui: &mut egui::Ui, pane: Pane, edge: Edge) -> egui::Response {
        let title = self.pane_title(pane).text().to_string();
        let size = egui::Vec2::splat(STRIP - 2.0);
        let (rect, r) = ui.allocate_exact_size(size, egui::Sense::click());
        let open = self.peek.pane() == Some(pane);
        let visuals = ui.style().interact_selectable(&r, open);
        if open || r.hovered() {
            ui.painter().rect_filled(rect, 2.0, visuals.weak_bg_fill);
        }
        let color = visuals.text_color();
        let icon_at = if edge == Edge::Bottom { egui::pos2(rect.left() + 11.0, rect.center().y) } else { egui::pos2(rect.center().x, rect.top() + 11.0) };
        icons::paint(ui.painter(), egui::Rect::from_center_size(icon_at, egui::Vec2::splat(13.0)), super::dock_ui::pane_icon(pane), color);
        r.on_hover_text(title)

    }

    /// The hidden pane shown over the dock, anchored to its edge.
    pub(super) fn edge_peek(&mut self, ctx: &egui::Context, idx: &Index, mut input: PeekInput) {
        let id = peek_id();
        let shown = self.peek.pane().is_some();
        let pointer = ctx.pointer_hover_pos();
        let last = ctx.memory(|m| m.area_rect(id));
        input.inside = shown && matches!((pointer, last), (Some(p), Some(r)) if r.contains(p));
        input.pressed = input.clicked.is_none() && input.tab.is_none() && ctx.input(|i| i.pointer.any_pressed());
        // A menu of the pane stays usable; a press this frame is a click, not a hold.
        input.busy = egui::Popup::is_any_open(ctx) || ctx.input(|i| i.pointer.any_down() && !i.pointer.any_pressed());
        input.now = ctx.input(|i| i.time);
        if self.peek.frame(input) {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(crate::dock::Peek::DELAY / 4.0));
        }
        let Some(pane) = self.peek.pane() else { return };
        let Some(edge) = self.shell.hidden.edge_of(pane) else { return };
        let mut dock = self.dock_rect;
        dock.min.y = dock.min.y.max(ctx.content_rect().top() + self.studio_top(ctx));
        dock.max.y = dock.max.y.min(ctx.content_rect().bottom() - 48.0);
        if dock.width() < 100.0 || dock.height() < 60.0 { return; }
        let [w, h] = match pane {
            Pane::Tool(t) => t.window_size(),
            _ => [300.0, 240.0],
        };
        // At phone widths leave the opposite strip and a canvas target visible.
        let width = w.min((dock.width() * 0.45).max(260.0).min(dock.width() * 0.85));
        let rect = match edge {
            Edge::Left => egui::Rect::from_min_size(dock.min, egui::vec2(width, dock.height())),
            Edge::Right => egui::Rect::from_min_max(egui::pos2(dock.right() - width, dock.top()), dock.max),
            Edge::Bottom => egui::Rect::from_min_max(egui::pos2(dock.left(), dock.bottom() - h.min(dock.height() * 0.45)), dock.max),
        };
        let frame = egui::Frame::window(&ctx.global_style()).corner_radius(0).shadow(egui::epaint::Shadow::NONE);
        let inner = (rect.size() - frame.total_margin().sum()).max(egui::Vec2::splat(40.0));
        let mut close = false;
        let mut toggle_pin = false;
        let r = egui::Area::new(id).order(egui::Order::Middle).fixed_pos(rect.min).constrain(false).show(ctx, |ui| {
            frame.show(ui, |ui| {
                ui.set_min_size(inner);
                ui.set_max_size(inner);
                ui.shrink_clip_rect(rect);
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        close = icons::button(ui, Icon::Close, tr("Close")).clicked();
                        toggle_pin = icons::toggle_button(ui, Icon::Pin, tr("Pin"), self.peek.kept_open()).clicked();
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            icons::show(ui, super::dock_ui::pane_icon(pane), 14.0);
                            let name = self.pane_title(pane);
                            ui.add(egui::Label::new(RichText::new(name.text()).strong()).truncate());
                        });
                    });
                });
                ui.separator();
                let was = self.in_dock;
                self.in_dock = true;
                self.pane_ui(ui, pane, idx);
                self.in_dock = was;
            });
        });
        // Above the windows when it starts to show; windows opened from it come above it.
        if self.peek.take_raise() {
            ctx.move_to_top(r.response.layer_id);
        }
        if close {
            self.peek.close();
        } else if toggle_pin {
            self.peek.toggle_keep_open();
        }
    }
}

#[cfg(test)]
mod tests;

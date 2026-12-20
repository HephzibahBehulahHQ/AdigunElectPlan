use super::*;

fn frame(app: &mut App, ctx: &egui::Context, size: egui::Vec2) -> egui::Rect {
    let mut drawing = egui::Rect::NOTHING;
    ctx.run_ui(egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)), ..Default::default() }, |ui| {
        let idx = std::mem::take(&mut app.session.index);
        egui::CentralPanel::default().show(ui, |ui| app.docked(ui, &idx));
        drawing = app.dock_rect;
        app.session.index = idx;
        app.studio_hud(ctx);
    }).drop_without_applying_deltas();
    drawing
}

#[test]
fn native_menu_popups_and_hidden_chrome_do_not_resize_or_edit_the_drawing() {
    for size in [egui::vec2(1440.0, 900.0), egui::vec2(1024.0, 768.0)] {
        let ctx = egui::Context::default();
        let mut app = App::new(&eframe::CreationContext::_new_kittest(ctx.clone()));
        for pane in crate::dock::panes(&app.dock) {
            if !pane.is_document() { app.shell.hidden.hide(&mut app.dock, pane); }
        }
        frame(&mut app, &ctx, size);
        let before = frame(&mut app, &ctx, size);
        let project = app.session.prj.to_json();
        for tab in app.shown_tabs() {
            egui::Popup::open_id(&ctx, egui::Id::unique(("adigun-native-menu", ribbon::tab(tab).key)));
            assert_eq!(frame(&mut app, &ctx, size), before, "menu {:?} resized the drawing", tab);
        }
        app.show_pane(Pane::Properties);
        assert_eq!(frame(&mut app, &ctx, size), before, "properties overlay resized the drawing");
        app.peek.close();
        app.ribbon.chrome = [false; 5];
        assert_eq!(frame(&mut app, &ctx, size), before);
        app.ribbon.chrome = [true; 5];
        assert_eq!(frame(&mut app, &ctx, size), before);
        assert_eq!(app.session.prj.to_json(), project, "UI visibility changed project data");
    }
}

#[test]
fn a_native_document_window_cannot_cover_the_floating_controls() {
    let ctx = egui::Context::default();
    let mut app = App::new(&eframe::CreationContext::_new_kittest(ctx.clone()));
    let size = egui::vec2(1440.0, 900.0);
    for _ in 0..3 {
        ctx.run_ui(egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)), ..Default::default() }, |_| {
            app.studio_hud(&ctx);
            egui::Area::new(egui::Id::unique("native-document-window-layer-regression"))
                .order(egui::Order::Middle).fixed_pos(egui::Pos2::ZERO).show(&ctx, |ui| {
                    ui.set_min_size(size);
                    ui.label("Native document window");
                });
        }).drop_without_applying_deltas();
    }
    let layer = ctx.layer_id_at(egui::pos2(30.0, 25.0)).expect("the File button is present");
    assert_eq!(layer.id, egui::Id::unique("adigun-studio-bars"));
}

#[test]
fn header_account_indicator_requires_actual_authenticated_state() {
    let ctx = egui::Context::default();
    let mut app = App::new(&eframe::CreationContext::_new_kittest(ctx));
    assert!(!app.header_signed_in());
    app.remote.user = "not-an-authenticated-user".into();
    assert!(!app.header_signed_in());
    app.remote.sign_in.signed_in = true;
    assert!(app.header_signed_in());
    app.remote.sign_in.signed_in = false;
    assert!(!app.header_signed_in());
}

#[test]
fn minimizing_the_toolbar_keeps_the_native_drawing_and_menu_row() {
    let ctx = egui::Context::default();
    let mut app = App::new(&eframe::CreationContext::_new_kittest(ctx.clone()));
    let size = egui::vec2(1440.0, 900.0);
    frame(&mut app, &ctx, size);
    let drawing = frame(&mut app, &ctx, size);
    let project = app.session.prj.to_json();
    let height = || ctx.memory(|m| m.area_rect(egui::Id::unique("adigun-studio-bars"))).unwrap().height();
    let expanded = height();
    app.run(&ctx, Cmd::MinimizeRibbon);
    assert!(!app.toolbar_visible());
    assert!(app.ribbon.chrome[0]);
    assert_eq!(frame(&mut app, &ctx, size), drawing);
    assert!(height() > 0.0 && height() < expanded);
    app.run(&ctx, Cmd::MinimizeRibbon);
    assert_eq!(frame(&mut app, &ctx, size), drawing);
    assert_eq!(height(), expanded);
    assert_eq!(app.session.prj.to_json(), project);
}

#[test]
fn left_overlays_leave_the_selector_strip_and_drawing_in_place() {
    use crate::dock::{Edge, PeekInput};
    let ctx = egui::Context::default();
    let mut app = App::new(&eframe::CreationContext::_new_kittest(ctx.clone()));
    for pane in crate::dock::panes(&app.dock) {
        if !pane.is_document() {
            app.shell.hidden.hide(&mut app.dock, pane);
        }
    }
    app.shell.hidden.set_edge(Pane::Library, Edge::Left);
    let panes = app.shell.hidden.on(Edge::Left);
    assert!(panes.contains(&Pane::Navigator(LeftTab::Connections)));
    for size in [egui::vec2(1440.0, 900.0), egui::vec2(420.0, 670.0)] {
        frame(&mut app, &ctx, size);
        let drawing = frame(&mut app, &ctx, size);
        assert!(drawing.left() >= openecraft_panes::app::edge_tabs_ui::STRIP);
        for &pane in &panes {
            let press = PeekInput { clicked: Some(pane), ..Default::default() };
            app.peek.frame(press);
            assert_eq!(frame(&mut app, &ctx, size), drawing);
            let area = ctx.memory(|m| m.area_rect(openecraft_panes::app::edge_tabs_ui::peek_id())).unwrap();
            assert!(area.left() >= drawing.left() - 0.5, "{pane:?} covers the strip");
            app.peek.toggle_keep_open();
            app.peek.frame(PeekInput { pressed: true, ..Default::default() });
            assert_eq!(app.peek.pane(), Some(pane));
            assert_eq!(frame(&mut app, &ctx, size), drawing);
            app.peek.frame(press);
            assert_eq!(app.peek.pane(), None);
        }
    }
}

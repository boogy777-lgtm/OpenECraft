use super::*;
use crate::editor::Palette;
use egui::{vec2, Event, Modifiers, PointerButton, Pos2, RawInput, Rect};

#[test]
fn the_symbol_canvas_fills_the_pane_and_can_reclaim_the_side_panels() {
    let ctx = egui::Context::default();
    let mut app = App::new(&eframe::CreationContext::_new_kittest(ctx.clone()));
    app.session.prj.legacy_mut().symbols.push(UserSymbol {
        key: "user:layout".into(),
        ..Default::default()
    });
    let draw = |app: &mut App, width, height| {
        let screen = Rect::from_min_size(Pos2::ZERO, vec2(width, height));
        let mut output = ctx.run_ui(
            RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            },
            |ui| {
                app.symbol_editor_pane(ui);
            },
        );
        output.textures_delta.clear();
        let paper = Palette::new(ctx.style_of(ctx.theme()).visuals.dark_mode).paper;
        output
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Rect(r)
                    if r.fill == paper && r.corner_radius == egui::CornerRadius::same(4) =>
                {
                    Some(r.rect)
                }
                _ => None,
            })
            .expect("symbol canvas")
    };
    let narrow = draw(&mut app, 800.0, 500.0);
    let wide = draw(&mut app, 1600.0, 900.0);
    assert!(narrow.width() > 200.0 && narrow.height() > 250.0);
    assert!(wide.width() > 800.0 && wide.height() > 790.0);
    assert!(wide.right() < 1500.0, "properties have a separate area");
    app.symed.show_library = false;
    app.symed.show_properties = false;
    assert!(draw(&mut app, 800.0, 500.0).width() > 770.0);
}

#[test]
fn a_symbol_made_from_a_picture_is_shown_whole() {
    let ctx = egui::Context::default();
    let mut app = App::new(&eframe::CreationContext::_new_kittest(ctx.clone()));
    (app.symed.zoom, app.symed.pan) = (40.0, vec2(300.0, -200.0));
    let svg = r#"<svg viewBox="0 0 20 10"><rect x="0" y="0" width="20" height="10" fill="none" stroke="black"/></svg>"#;
    app.symbol_image_loaded(&ctx, "board.svg", svg.as_bytes());
    let se = &mut app.symed;
    let mut symbol = app.session.prj.symbols.iter()
        .find(|u| se.sel.as_ref() == Some(&u.key)).expect("selected").clone();
    let input = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 340.0))), ..Default::default() };
    let mut rect = Rect::NOTHING;
    ctx.run_ui(input, |ui| rect = canvas(ui, se, &mut symbol)).textures_delta.clear();
    let bounds = symbols::bounds_of(&symbol.prims, symbol.pins.iter().map(|pin| pin.pos));
    for q in [bounds.min, bounds.max] {
        let screen = rect.center() + se.pan + vec2(q.x, q.y) * se.zoom;
        assert!(rect.contains(screen), "{q:?} at {screen:?} outside {rect:?}");
    }
    assert!(bounds.width() * se.zoom > rect.width() / 2.0);
}

#[test]
fn dragging_symbol_panels_moves_the_clip_and_canvas_together() {
    openecraft_i18n::with_lang(openecraft_i18n::Lang::Ru, || {
        let ctx = egui::Context::default();
        let mut app = App::new(&eframe::CreationContext::_new_kittest(ctx.clone()));
        let name = "OWEN 210-04";
        app.session.prj.legacy_mut().symbols.push(UserSymbol {
            key: "user:layout".into(),
            name: name.into(),
            ..Default::default()
        });
        let properties_heading = tr("Symbol");
        let screen = Rect::from_min_size(Pos2::ZERO, vec2(1500.0, 180.0));
        let mut draw = |events| {
            let mut output = ctx.run_ui(
                RawInput {
                    screen_rect: Some(screen),
                    events,
                    ..Default::default()
                },
                |ui| app.symbol_editor_pane(ui),
            );
            output.textures_delta.clear();
            let paper = Palette::new(ctx.style_of(ctx.theme()).visuals.dark_mode).paper;
            let canvas = output.shapes.iter().find_map(|s| match &s.shape {
                egui::Shape::Rect(r) if r.fill == paper && r.corner_radius == egui::CornerRadius::same(4) => Some(r.rect),
                _ => None,
            }).expect("visible canvas");
            let text_shape = |label| {
                output.shapes.iter().find(|s| {
                    matches!(&s.shape, egui::Shape::Text(t) if t.galley.text() == label)
                }).expect(label)
            };
            let library = text_shape(name);
            let import = text_shape(tr("Import…"));
            let import_text = import.shape.visual_bounding_rect();
            assert!(import.clip_rect.expand(0.5).contains_rect(import_text), "import label fits");
            let center_y = |label| text_shape(label).shape.visual_bounding_rect().center().y;
            let creation_paired = (center_y(tr("New")) - center_y(tr("Copy built-in…"))).abs() < 3.0;
            let transfer_paired = (import_text.center().y - center_y(tr("Export…"))).abs() < 3.0;
            assert_eq!(creation_paired, transfer_paired, "both pairs use the same layout");
            (canvas, library.clip_rect, text_shape(properties_heading).clip_rect,
                library.shape.visual_bounding_rect().top(), import.clip_rect.right() - import_text.right(), transfer_paired)
        };
        let button = |pos, pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        draw(vec![]);
        for left in [true, false] {
            let (before, _, _, library_top, _, initially_paired) = draw(vec![]);
            let edge = |canvas: Rect| if left { canvas.left() - 6.0 } else { canvas.right() + 6.0 };
            let start = egui::pos2(edge(before), before.center().y);
            assert_eq!(draw(vec![Event::PointerMoved(start)]).0, before, "hover does not resize");
            draw(vec![button(start, true)]);
            for dx in if left { [128.0, -30.0] } else { [75.0, 180.0] } {
                let at = start + vec2(dx, 0.0);
                let (during, library, properties, row_top, _, paired) = draw(vec![Event::PointerMoved(at)]);
                assert!((edge(during) - at.x).abs() <= 1.0, "divider follows the pointer: {during:?}, {at:?}");
                let clip_edge = if left { library.right() } else { properties.left() };
                assert!((clip_edge - at.x).abs() <= 14.0, "content is clipped near the divider: {clip_edge}, {at:?}");
                assert_eq!(during.y_range(), before.y_range(), "toolbar keeps the same height");
                assert_eq!(paired, if left { dx > 0.0 } else { initially_paired });
                if paired == initially_paired {
                    assert_eq!(row_top, library_top, "library row is stable within the same layout");
                }
            }
            if left {
                let at = egui::pos2(screen.left() + 40.0, start.y);
                let (minimum, _, _, row_top, import_slack, paired) = draw(vec![Event::PointerMoved(at)]);
                assert!(edge(minimum) > at.x, "splitter stops at the minimum");
                assert!(import_slack < 14.0, "the import button sets the minimum width: {import_slack}");
                assert!(!paired);
                assert_eq!(row_top, library_top, "the buttons and library row return to the narrow layout");
                let (wide, _, _, row_top, _, paired) = draw(vec![Event::PointerMoved(start + vec2(128.0, 0.0))]);
                assert!(paired, "the two pairs return when widening again");
                assert!(row_top < library_top && (edge(wide) - start.x - 128.0).abs() <= 1.0);
            }
            let expected = draw(vec![]).0;
            let at = egui::pos2(edge(expected), start.y);
            draw(vec![button(at, false)]);
            assert_eq!(draw(vec![]).0, expected, "width persists after release");
        }
    });
}

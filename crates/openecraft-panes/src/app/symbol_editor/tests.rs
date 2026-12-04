use super::*;
use egui::{Event, Modifiers, RawInput, Rect};

#[test]
fn fit_includes_off_origin_text_and_pins_and_preserves_a_manual_view() {
    let ctx = egui::Context::default();
    let mut editor = SymbolEditor::default();
    let mut symbol = UserSymbol {
        prims: vec![Prim::Text {
            pos: p(140.0, 180.0),
            text: "Rotated caption".into(),
            size: 6.0,
            anchor: Anchor::Left,
            angle: Some(90.0),
            color: None,
        }],
        pins: vec![UserPin {
            pos: p(210.0, 220.0),
            label: "Connection point".into(),
            internal: false,
        }],
        ..Default::default()
    };
    let draw = |editor: &mut SymbolEditor, symbol: &mut UserSymbol, size| {
        let mut rect = Rect::NOTHING;
        let screen_rect = Some(Rect::from_min_size(Pos2::ZERO, size));
        let mut output = ctx.run_ui(RawInput { screen_rect, ..Default::default() }, |ui| {
            rect = canvas(ui, editor, symbol);
        });
        output.textures_delta.clear();
        (rect, output.shapes)
    };
    let (rect, shapes) = draw(&mut editor, &mut symbol, vec2(750.0, 460.0));
    for label in ["Rotated caption", "Connection point"] {
        let shape = shapes.iter().find(|s| matches!(&s.shape, egui::Shape::Text(t) if t.galley.text() == label)).expect(label);
        assert!(rect.shrink(8.0).contains_rect(shape.shape.visual_bounding_rect()));
    }
    let manual_view = (4.0, vec2(30.0, -20.0));
    (editor.zoom, editor.pan) = manual_view;
    draw(&mut editor, &mut symbol, vec2(900.0, 700.0));
    assert_eq!((editor.zoom, editor.pan), manual_view);
    assert!(!editor.fit_pending);
}

#[test]
fn the_wheel_can_return_to_a_fit_below_the_normal_minimum_zoom() {
    let ctx = egui::Context::default();
    let mut editor = SymbolEditor::default();
    let mut symbol = UserSymbol {
        prims: vec![Prim::Line { a: p(-1000.0, 0.0), b: p(1000.0, 0.0), dashed: false }],
        ..Default::default()
    };
    let mut frame = |events| {
        let screen = Rect::from_min_size(Pos2::ZERO, vec2(140.0, 120.0));
        ctx.run_ui(RawInput { screen_rect: Some(screen), events, ..Default::default() }, |ui| {
            canvas(ui, &mut editor, &mut symbol);
        }).textures_delta.clear();
        editor.zoom
    };
    let fit = frame(vec![]);
    assert!(fit < MIN_ZOOM);
    frame(vec![Event::PointerMoved(pos2(70.0, 60.0))]);
    let wheel = |delta| Event::MouseWheel {
        unit: egui::MouseWheelUnit::Line,
        delta: vec2(0.0, delta),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
        modifiers: Modifiers::NONE,
    };
    let closer = frame(vec![wheel(1.0)]);
    assert!(closer > fit && closer < MIN_ZOOM);
    assert!((frame(vec![wheel(-1.0)]) - fit).abs() < 1e-6);
}

#[test]
fn trim_canvas_colors_only_the_span_that_the_click_removes() {
    let ctx = egui::Context::default();
    let mut editor = SymbolEditor {
        tool: SymTool::Trim,
        fit_pending: false,
        zoom: 10.0,
        ..Default::default()
    };
    let line = |a, b| Prim::Line {
        a,
        b,
        dashed: false,
    };
    let mut symbol = UserSymbol {
        prims: vec![
            line(p(-8.0, 0.0), p(8.0, 0.0)),
            line(p(-3.0, -4.0), p(-3.0, 4.0)),
            line(p(3.0, -4.0), p(3.0, 4.0)),
        ],
        ..Default::default()
    };
    let original = symbol.clone();
    let frame = |editor: &mut SymbolEditor, symbol: &mut UserSymbol, events| {
        let mut origin = Pos2::ZERO;
        let screen_rect = Some(Rect::from_min_size(Pos2::ZERO, vec2(600.0, 450.0)));
        let mut output = ctx.run_ui(
            RawInput {
                screen_rect,
                events,
                ..Default::default()
            },
            |ui| {
                origin = canvas(ui, editor, symbol).center();
            },
        );
        output.textures_delta.clear();
        (origin, output.shapes)
    };
    let (at, _) = frame(&mut editor, &mut symbol, vec![]);
    let (_, hover) = frame(&mut editor, &mut symbol, vec![Event::PointerMoved(at)]);
    let red = Palette::new(ctx.style_of(ctx.theme()).visuals.dark_mode).error;
    let mut lines = hover.iter().filter_map(|s| match s.shape {
        egui::Shape::LineSegment { points, stroke } if stroke.color == red => Some(points),
        _ => None,
    });
    assert_eq!(
        lines.next(),
        Some([at - vec2(30.0, 0.0), at + vec2(30.0, 0.0)])
    );
    assert_eq!(lines.next(), None);
    assert!(!hover
        .iter()
        .any(|s| matches!(&s.shape, egui::Shape::Circle(c) if c.stroke.color == red)));
    assert_eq!(symbol, original, "hover does not edit");
    for pressed in [true, false] {
        frame(
            &mut editor,
            &mut symbol,
            vec![Event::PointerButton {
                pos: at,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            }],
        );
    }
    assert_eq!(
        symbol.prims[..2],
        [
            line(p(-8.0, 0.0), p(-3.0, 0.0)),
            line(p(3.0, 0.0), p(8.0, 0.0)),
        ]
    );
    assert_eq!(symbol.prims[2..], original.prims[1..]);
    assert_eq!(editor.tool, SymTool::Trim);
}

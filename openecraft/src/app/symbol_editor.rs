use openecraft_ui::icons::{self, Icon};
use openecraft_i18n::{tr, tr_fmt};
use super::App;
use crate::editor::Tool;
use openecraft_core::geom::p;
use openecraft_core::model::Project;
use openecraft_core::letter_codes;
use crate::io::Purpose;
use openecraft_core::symbols::{self, Prim};
use openecraft_core::symlib::{self, SymbolLibrary, UserPin, UserSymbol};
use openecraft_core::symlib::trim::TrimMode;
use egui::RichText;
pub(crate) use openecraft_panes::app::symbol_editor::*;

impl App {
    #[allow(clippy::too_many_lines)]
    pub(super) fn symbol_editor_pane(&mut self, ui: &mut egui::Ui) {
        let ctx = &ui.ctx().clone();
        let mut action = None;
        let (prj, se) = (self.session.prj.legacy_mut(), &mut self.symed);
        if se.sel.as_ref().map(|k| !prj.symbols.iter().any(|u| &u.key == k)).unwrap_or(true) {
            se.select_symbol(prj.symbols.first().map(|u| u.key.clone()));
        }
        ui.scope(|ui| {
            let width = ui.available_width();
            egui::Panel::top("symbol_view_tools").show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    if icons::toggle_button(ui, Icon::Panes, tr("Library"), se.show_library).clicked() {
                        se.show_library = !se.show_library;
                    }
                    ui.add_enabled_ui(se.sel.is_some(), |ui| {
                        if icons::toggle_button(ui, Icon::Properties, tr("Properties"), se.show_properties).clicked() {
                            se.show_properties = !se.show_properties;
                        }
                        if icons::text_button(ui, Icon::Fit, tr("Fit")).clicked() {
                            se.fit_pending = true;
                        }
                    });
                });
            });
            if se.show_library {
                let max_width = (width * 0.28).min(360.0);
                let frame = egui::Frame::side_top_panel(ui.style());
                let separator = ui.visuals().widgets.noninteractive.bg_stroke.width.round();
                let import_button = ui.spacing().interact_size.y + button_text_width(ui, tr("Import…"));
                let min_width = (import_button + frame.total_margin().sum().x + separator).ceil().min(max_width);
                egui::Panel::left("symbol_library").resizable(min_width < max_width).size_range(min_width..=max_width)
                    .frame(frame).default_size(225.0_f32.clamp(min_width, max_width)).show(ui, |ui| {
                    egui::ScrollArea::horizontal().id_salt("symbol_library_tools").min_scrolled_width(0.0)
                        .auto_shrink([false, true]).show(ui, |ui| library_tools(ui, se, prj, &mut action));
                    ui.separator();
                    // Report the requested panel width even when a long translation or name cannot fit.
                    egui::ScrollArea::both().id_salt("symlist").min_scrolled_width(0.0).min_scrolled_height(0.0)
                        .auto_shrink([false, false]).show(ui, |ui| {
                        let mut libs: Vec<&str> = prj.symbols.iter().map(|u| u.library.as_str()).collect();
                        libs.sort();
                        libs.dedup();
                        let mut pick = None;
                        for lib in libs {
                            ui.add(egui::Label::new(RichText::new(if lib.is_empty() { "(no library)" } else { lib }).strong()).truncate());
                            for u in prj.symbols.iter().filter(|u| u.library == lib) {
                                let n = symlib::usage(prj, &u.key);
                                let text = if n > 0 { format!("{}  ({n}×)", u.name) } else { u.name.clone() };
                                if ui.add(egui::Button::selectable(se.sel.as_ref() == Some(&u.key), &text).truncate()).on_hover_text(text).clicked() {
                                    pick = Some(u.key.clone());
                                }
                            }
                        }
                        if let Some(k) = pick {
                            se.select_symbol(Some(k));
                        }
                        if prj.symbols.is_empty() {
                            ui.weak(tr("No user symbols yet. Create one or copy a built-in symbol."));
                        }
                    });
                });
            }
            let Some(si) = se.sel.as_ref().and_then(|k| prj.symbols.iter().position(|u| &u.key == k)) else {
                return;
            };
            // The widgets take mutable values even when the user is only viewing the symbol.
            let mut edited = prj.symbols[si].clone();
            if se.show_properties {
                let max_width = (width * 0.42).min(560.0);
                let min_width = 190.0_f32.min(max_width);
                egui::Panel::right("symbol_properties").resizable(min_width < max_width).size_range(min_width..=max_width)
                    .default_size(420.0_f32.min(max_width)).show(ui, |ui| {
                    let usage = symlib::usage(prj, &edited.key);
                    let u = &mut edited;
                    egui::ScrollArea::both().id_salt("symprops").min_scrolled_width(0.0).min_scrolled_height(0.0)
                        .auto_shrink([false, false]).show(ui, |ui| {
                        symbol_properties(ui, prj, u);
                        ui.separator();
                        if let Some(a) = element_properties(ui, prj, se, u) {
                            action = Some(a);
                        }
                        ui.separator();
                        let problems = symlib::problems(u);
                        for msg in &problems {
                            ui.colored_label(crate::style::lock(), format!("⚠ {msg}"));
                        }
                        ui.label(tr_fmt!("Placed {}× in the project", usage));
                        ui.horizontal_wrapped(|ui| {
                            if ui.add_enabled_ui(problems.is_empty(), |ui| icons::text_button(ui, Icon::Markup, tr("Place in schematic"))).inner.clicked() {
                                action = Some(Action::Place(u.key.clone()));
                            }
                            if ui.button(tr("Duplicate")).clicked() {
                                action = Some(Action::Duplicate(si));
                            }
                            let del = ui.add_enabled_ui(usage == 0, |ui| icons::text_button(ui, Icon::Delete, tr("Delete"))).inner.on_disabled_hover_text(tr("The symbol is placed in the project"));
                            if del.clicked() {
                                action = Some(Action::Delete(si));
                            }
                        });
                    });
                });
            }
            egui::CentralPanel::default().frame(egui::Frame::NONE.inner_margin(6)).show(ui, |ui| {
                drawing_tools(ui, se);
                if se.tool == SymTool::Text {
                    ui.horizontal(|ui| {
                        ui.label(tr("Text"));
                        ui.text_edit_singleline(&mut se.text);
                    });
                }
                let hint = if se.tool == SymTool::Trim {
                    let label = match se.trim_mode {
                        TrimMode::Remove => tr("Remove indicated span"),
                        TrimMode::Keep => tr("Keep indicated span"),
                    };
                    egui::ComboBox::from_id_salt("symbol_trim_mode").selected_text(label).truncate().show_ui(ui, |ui| {
                        ui.selectable_value(&mut se.trim_mode, TrimMode::Remove, tr("Remove indicated span"));
                        ui.selectable_value(&mut se.trim_mode, TrimMode::Keep, tr("Keep indicated span"));
                    });
                    tr("Point at a stroke to preview the span · click to trim · Esc to finish")
                } else {
                    tr("Wheel: zoom · right click: cancel · graphics snap to 0.5 mm, connection points to the 4 mm grid")
                };
                if ui.available_height() >= 64.0 {
                    egui::Panel::bottom("symbol_canvas_hint").frame(egui::Frame::NONE).show(ui, |ui| {
                        ui.add(egui::Label::new(RichText::new(hint).weak()).truncate()).on_hover_text(hint);
                    });
                }
                canvas(ui, se, &mut edited);
            });
            if edited != prj.symbols[si] {
                prj.symbols[si] = edited;
            }
        });
        match action {
            Some(Action::Import) => self.io.open(ctx, Purpose::Symbols),
            Some(Action::Export) => {
                let lib = SymbolLibrary { symbols: self.session.prj.symbols.to_vec() };
                let json = serde_json::to_string_pretty(&lib).unwrap_or_default();
                self.export(ctx, "symbols.json".into(), (tr("OpenECraft symbol library"), "json"), json);
            }
            Some(Action::Place(key)) => {
                if let Some((key, name)) = self.session.prj.symbol(&key).map(|def| (def.key, def.name)) {
                    self.set_workspace(super::Workspace::Schematic);
                    self.editor.set_tool(Tool::Place(key));
                    self.notify(ctx, tr_fmt!("Click into the page to place {}", tr(name)));
                }
            }
            Some(Action::Duplicate(si)) => {
                let mut copy = self.session.prj.symbols[si].clone();
                copy.name = format!("{} (copy)", copy.name);
                copy.key = symlib::new_key(&self.session.prj.symbols, &copy.name);
                self.symed.select_symbol(Some(copy.key.clone()));
                self.session.prj.legacy_mut().symbols.push(copy);
            }
            Some(Action::Delete(si)) => {
                self.session.prj.legacy_mut().symbols.remove(si);
                self.symed.select_symbol(None);
            }
            Some(Action::FallbackImage) => self.io.open(ctx, Purpose::SymbolPicture),
            Some(Action::FromImage) => self.io.open(ctx, Purpose::SymbolImage),
            Some(Action::EditFormat(key)) => self.open_format(&key),
            None => {}
        }
    }

    /// Makes the bitmap `file` the fallback image of the part picture selected in the
    /// symbol editor.
    pub(super) fn symbol_picture_loaded(&mut self, file: openecraft_core::document::Document) {
        let se = &self.symed;
        let Some(key) = se.sel.clone() else { return };
        self.session.edit(openecraft_core::engine::Origin::Editor, "set_part_picture", |prj| {
            let Some(u) = prj.symbols.iter_mut().find(|u| u.key == key) else { return };
            if let Some(Prim::PartPicture { name, data, .. }) = se.selected(u).and_then(|i| u.prims.get_mut(i)) {
                *name = file.name;
                *data = file.data;
            }
        });
    }

    /// Adds a symbol showing the picture or SVG drawing `file`, named after it, and
    /// selects it, shown whole; its connection points are added in the symbol editor.
    pub(super) fn symbol_image_loaded(&mut self, ctx: &egui::Context, file: &str, bytes: &[u8]) {
        let name = file.rsplit_once('.').map_or(file, |(stem, _)| stem);
        match openecraft_core::symbol_image::symbol(&self.session.prj.symbols, name, file, bytes, openecraft_core::symbol_image::WIDTH, None, Vec::new()) {
            Ok(u) => {
                self.symed.select_symbol(Some(u.key.clone()));
                self.session.edit(openecraft_core::engine::Origin::Editor, "create_symbol_from_image", |prj| prj.symbols.push(u));
            }
            Err(e) => self.notify_error(ctx, e),
        }
    }
}

fn button_text_width(ui: &egui::Ui, text: &str) -> f32 {
    let style = egui::TextStyle::Button.resolve(ui.style());
    ui.fonts_mut(|fonts| fonts.layout_no_wrap(text.to_owned(), style, egui::Color32::WHITE).size().x)
        + 2.0 * ui.spacing().button_padding.x
}

fn library_tools(ui: &mut egui::Ui, se: &mut SymbolEditor, prj: &mut Project, action: &mut Option<Action>) {
    let (new, copy, import, export) = (tr("New"), tr("Copy built-in…"), tr("Import…"), tr("Export…"));
    let icon_width = ui.spacing().interact_size.y;
    let gap = ui.spacing().item_spacing.x;
    let creation_width = icon_width + button_text_width(ui, new) + gap
        + button_text_width(ui, copy).max(ui.spacing().interact_size.x);
    let transfer_width = icon_width + button_text_width(ui, import) + gap
        + icon_width + button_text_width(ui, export);
    let paired = ui.available_width() >= creation_width.max(transfer_width).ceil();
    ui.horizontal_wrapped(|ui| {
        if icons::text_button(ui, Icon::Plus, new).clicked() {
            let mut u = UserSymbol::default();
            u.key = symlib::new_key(&prj.symbols, &u.name);
            u.prims.push(Prim::Poly { pts: vec![p(-4.0, -4.0), p(4.0, -4.0), p(4.0, 4.0), p(-4.0, 4.0)], closed: true, fill: false });
            u.pins = vec![UserPin { pos: p(0.0, -8.0), label: "1".into(), internal: false }, UserPin { pos: p(0.0, 8.0), label: "2".into(), internal: false }];
            u.prims.push(Prim::Line { a: p(0.0, -8.0), b: p(0.0, -4.0), dashed: false });
            u.prims.push(Prim::Line { a: p(0.0, 4.0), b: p(0.0, 8.0), dashed: false });
            se.select_symbol(Some(u.key.clone()));
            prj.symbols.push(u);
        }
        if !paired {
            ui.end_row();
        }
        let menu = egui::menu::MenuButton::from_button(egui::Button::new(copy).truncate());
        let (response, _) = menu.ui(ui, |ui| {
            egui::ScrollArea::vertical().max_height(400.0).show(ui, |ui| {
                for cat in symbols::Category::ALL {
                    ui.menu_button(cat.title(), |ui| {
                        for def in symbols::library().iter().filter(|d| d.category == cat) {
                            if ui.button(tr(def.name)).clicked() {
                                let mut u = symlib::from_def(def, &prj.symbols);
                                if u.class.is_empty() {
                                    u.class = letter_codes::class_of_symbol(def).unwrap_or_default().to_string();
                                }
                                se.select_symbol(Some(u.key.clone()));
                                prj.symbols.push(u);
                                ui.close();
                            }
                        }
                    });
                }
            });
        });
        response.on_hover_text(copy);
        ui.end_row();
        if icons::text_button(ui, Icon::Upload, import).on_hover_text(tr("Merge a symbol library file")).clicked() {
            *action = Some(Action::Import);
        }
        let enabled = !prj.symbols.is_empty();
        let export = if paired {
            ui.add_enabled(enabled, |ui: &mut egui::Ui| icons::text_button(ui, Icon::Download, export))
        } else {
            ui.end_row();
            ui.add_enabled(enabled, egui::Button::new(export).truncate())
        };
        if export.on_hover_text(tr("All user symbols as library file")).clicked() {
            *action = Some(Action::Export);
        }
        ui.end_row();
        if icons::text_button(ui, Icon::Image, tr("From image…")).on_hover_text(tr("New symbol showing a picture (PNG, JPEG) or an SVG drawing, named after the file; its connection points are added afterwards")).clicked() {
            *action = Some(Action::FromImage);
        }
    });
}

fn drawing_tools(ui: &mut egui::Ui, se: &mut SymbolEditor) {
    let icon_width = ui.spacing().interact_size.y;
    let gap = ui.spacing().item_spacing.x;
    let trim = tr("Trim curve");
    let full_width = SymTool::ALL.iter().map(|(_, label, _)| {
        button_text_width(ui, tr(label)).max(ui.spacing().interact_size.x)
    }).sum::<f32>() + gap * SymTool::ALL.len() as f32 + icon_width + button_text_width(ui, trim);
    let full = ui.available_width() >= full_width.ceil();
    let quick = ui.available_width() >= 2.0 * icon_width + gap;
    ui.horizontal(|ui| {
        if full {
            for (tool, label, tip) in SymTool::ALL {
                if ui.selectable_label(se.tool == tool, tr(label)).on_hover_text(tr(tip)).clicked() {
                    se.set_tool(tool);
                }
            }
            if icons::toggle_button(ui, Icon::TrimCurve, trim, se.tool == SymTool::Trim).clicked() {
                se.set_tool(SymTool::Trim);
            }
        } else if quick && icons::toggle_button(ui, Icon::Select, tr("⬉ Select"), se.tool == SymTool::Select).clicked() {
            se.set_tool(SymTool::Select);
        }
        if !full {
            let menu = icons::button(ui, Icon::ChevronDown, tr("Tools"));
            egui::Popup::menu(&menu).show(|ui| {
                for (tool, label, tip) in SymTool::ALL {
                    if ui.selectable_label(se.tool == tool, tr(label)).on_hover_text(tr(tip)).clicked() {
                        se.set_tool(tool);
                        ui.close();
                    }
                }
                if ui.selectable_label(se.tool == SymTool::Trim, trim).clicked() {
                    se.set_tool(SymTool::Trim);
                    ui.close();
                }
            });
        }
    });
}

#[cfg(test)]
mod tests;

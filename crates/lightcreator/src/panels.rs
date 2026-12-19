use base_ui::units_ui::UnitAfter;
use base_ui::widgets::section_title;
use base_ui::clipart_ui::ClipGallery;
use crate::app::{App, SideTab};
use crate::units_ui::{drag_len, drag_speed};
use crate::i18n::{tr, trf};
use crate::laser::Cmd;
use crate::theme;
use eframe::egui::{self, Color32, RichText};
use lc_core::{Dither, Kind, LayerMode, PALETTE};

impl App {
    /// The ids of the tabs that exist only sometimes: the camera view, and the tab of every plugin that has settings.
    pub(crate) fn extra_tabs(&self) -> Vec<&'static str> {
        let camera_tab = self.show_stream && self.stream_mode == crate::stream_ui::StreamMode::Tab;
        camera_tab.then_some("camera").into_iter().chain(base_ui::editor::group_tree::group_selected(self).then_some(base_ui::editor::group_tree::TAB_ID)).chain((!self.doc.device.zones.is_empty()).then_some("zones")).chain(self.plugins.side_tabs().into_iter().map(|(id, _)| id)).chain(base_ui::editor::style_gallery::picture_selected(self).then_some(base_ui::editor::style_gallery::TAB_ID)).collect()
    }

    /// The label of a tab (translated), also of a tab of a plugin.
    fn tab_label(&self, id: &str) -> String {
        if base_ui::plugins_ui::PluginsUi::is_side_tab(id) {
            return self.plugins.side_tab_label(id);
        }
        if id == base_ui::editor::style_gallery::TAB_ID {
            return base_ui::editor::style_gallery::tab_label().to_string();
        }
        if id == base_ui::editor::group_tree::TAB_ID {
            return base_ui::editor::group_tree::tab_label().to_string();
        }
        SideTab::from_id(id).map(|t| tr(t.label()).to_string()).unwrap_or_default()
    }

    /// The id of the tab that is shown (of the plugin tab, when one is).
    fn shown_tab_id(&self) -> &'static str {
        if self.side_tab == SideTab::Plugin {
            self.plugin_tab
        } else {
            self.side_tab.id()
        }
    }

    /// A click on the tab `id`.
    fn pick_side_tab(&mut self, id: &'static str) {
        if base_ui::plugins_ui::PluginsUi::is_side_tab(id) {
            self.plugin_tab = id;
            self.side_tab = SideTab::Plugin;
        } else if let Some(t) = SideTab::from_id(id) {
            self.side_tab = t;
        }
    }

    /// The collapsed side panel: a narrow strip with the names of the tabs; a click on one opens the panel on it.
    pub fn side_strip(&mut self, ui: &mut egui::Ui) {
        let extra = self.extra_tabs();
        let labels: std::collections::HashMap<&str, String> = SideTab::IDS.iter().copied().chain(extra.iter().copied()).map(|id| (id, self.tab_label(id))).collect();
        let label = |id: &str| labels.get(id).cloned().unwrap_or_default();
        if let Some(t) = self.tabs.strip(ui, self.shown_tab_id(), &extra, &label) {
            self.pick_side_tab(t);
        }
    }

    pub fn side_panel(&mut self, ui: &mut egui::Ui) {
        self.side_w = ui.max_rect().width();
        let extra = self.extra_tabs();
        // A tab that is gone (the stream was closed, the plugin removed or switched off) gives way to the first one.
        if self.side_tab == SideTab::Camera && !extra.contains(&"camera") || self.side_tab == SideTab::Zones && !extra.contains(&"zones") || self.side_tab == SideTab::Plugin && !extra.contains(&self.plugin_tab) || self.side_tab == SideTab::PictureStyles && !extra.contains(&base_ui::editor::style_gallery::TAB_ID) {
            self.side_tab = SideTab::Properties;
        }
        // The tab of the groups goes with the last grouped shape and comes back with the next one, when it was shown.
        match base_ui::editor::group_tree::follow(self, self.side_tab == SideTab::Groups, self.side_tab == SideTab::Properties) {
            Some(base_ui::editor::group_tree::Go::Properties) => self.side_tab = SideTab::Properties,
            Some(base_ui::editor::group_tree::Go::Groups) => self.side_tab = SideTab::Groups,
            None => {}
        }
        // A picture that becomes selected shows the tab of its styles (a picture picked in the tree of the groups leaves the tree open).
        let picture = base_ui::editor::style_gallery::picture_selected(self);
        if picture && !self.picture_was_selected && self.side_tab != SideTab::Groups {
            self.side_tab = SideTab::PictureStyles;
        }
        self.picture_was_selected = picture;
        let labels: std::collections::HashMap<&str, String> = SideTab::IDS.iter().copied().chain(extra.iter().copied()).map(|id| (id, self.tab_label(id))).collect();
        let label = |id: &str| labels.get(id).cloned().unwrap_or_default();
        if let Some(t) = self.tabs.bar(ui, self.shown_tab_id(), &extra, &label) {
            self.pick_side_tab(t);
        }
        ui.separator();
        match self.side_tab {
            SideTab::Properties => {
                egui::ScrollArea::vertical().id_salt("tab_props").auto_shrink([false, false]).show(ui, |ui| self.properties(ui));
            }
            SideTab::Layers => {
                egui::ScrollArea::vertical().id_salt("tab_layers").auto_shrink([false, false]).show(ui, |ui| self.layers_panel(ui));
            }
            SideTab::Device => {
                egui::ScrollArea::vertical().id_salt("tab_device").auto_shrink([false, false]).show(ui, |ui| self.device_tab(ui));
            }
            SideTab::Control => self.control_panel(ui),
            SideTab::Console => self.console_panel(ui),
            SideTab::Clipart => self.clipart_panel(ui),
            SideTab::Description => self.description_panel(ui),
            SideTab::Recording => {
                egui::ScrollArea::vertical().id_salt("tab_recording").auto_shrink([false, false]).show(ui, |ui| self.recording_tab(ui));
            }
            SideTab::Plugin => {
                let id = self.plugin_tab;
                egui::ScrollArea::vertical().id_salt("tab_plugin").auto_shrink([false, false]).show(ui, |ui| {
                    self.plugins.side_tab_ui(ui, id);
                });
            }
            SideTab::PictureStyles => base_ui::editor::style_gallery::panel(self, ui),
            SideTab::Groups => base_ui::editor::group_tree::panel(self, ui),
            SideTab::Zones => {
                let u = self.doc.device.units;
                let has_z = self.doc.device.axes.has_z;
                let mut zones = self.doc.device.zones.clone();
                if base_ui::zones_ui::panel(ui, u, &mut zones, has_z, &tr(crate::device_ui::ZONE_HEIGHTS)) {
                    self.set_zones(zones);
                }
            }
            SideTab::Camera => {
                egui::ScrollArea::vertical().id_salt("tab_camera").auto_shrink([false, false]).show(ui, |ui| self.stream_view(ui));
            }
        }
    }

    /// New no-go zones of the device in use: into the document's device and into the list of devices, where they are kept.
    pub fn set_zones(&mut self, zones: Vec<lc_core::Zone>) {
        if let Some(d) = self.profiles.get_mut(self.active) {
            d.zones = zones.clone();
        }
        self.doc.device.zones = zones;
        self.touch();
    }

    /// The description of the project, saved in the project file (the tab is the one of baseCreator).
    fn description_panel(&mut self, ui: &mut egui::Ui) {
        if base_ui::description_ui::panel(ui, &mut self.doc.description) {
            self.touch();
        }
    }

    fn properties(&mut self, ui: &mut egui::Ui) {
        let picked: Vec<_> = self.ed.sel.iter().filter_map(|id| self.doc.shape(*id)).collect();
        let locked = !picked.is_empty() && picked.iter().all(|s| s.locked);
        if locked {
            ui.horizontal_wrapped(|ui| {
                if let Some(img) = crate::icons::image("lock", 15.0, theme::accent()) {
                    ui.add(img);
                }
                ui.label(RichText::new(tr("Locked: unlock to edit. Copies are not locked.")).color(theme::accent()));
            });
        }
        ui.add_enabled_ui(!locked, |ui| self.properties_inner(ui));
    }

    fn properties_inner(&mut self, ui: &mut egui::Ui) {
        // Position and size, rotation, mirror and centre, alignment: the sections shared with MillCreator.
        if !base_ui::editor::properties_sections(self, ui) {
            ui.label(RichText::new(tr("Nothing selected")).color(theme::text_dim()));
            return;
        }
        ui.separator();
        // Layer of selection
        section_title(ui, "layers", &tr("Layer"));
        let first = self.doc.shape(self.ed.sel[0]).map(|s| s.layer).unwrap_or(0);
        let mut layer = first;
        ui.horizontal_wrapped(|ui| {
            let lc = PALETTE[self.doc.layers[layer].color.min(lc_core::LAYER_COUNT - 1)];
            let (r, _) = ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
            ui.painter().rect_filled(r, 3.0, Color32::from_rgb(lc[0], lc[1], lc[2]));
            ui.painter().rect_stroke(r, 3.0, egui::Stroke::new(1.0, theme::border()), egui::StrokeKind::Inside);
            ui.label(tr("Layer"));
            egui::ComboBox::from_id_salt("sel_layer").selected_text(self.doc.layers[layer].name.clone()).show_ui(ui, |ui| {
                for i in 0..lc_core::LAYER_COUNT {
                    ui.selectable_value(&mut layer, i, self.doc.layers[i].name.clone());
                }
            });
        });
        if layer != first {
            self.assign_layer(layer);
        }
        if self.ed.sel.len() == 1 {
            self.image_props(ui);
        }
    }

    fn image_props(&mut self, ui: &mut egui::Ui) {
        let id = self.ed.sel[0];
        let Some(Kind::Image(im)) = self.doc.shape(id).map(|s| s.kind.clone()) else { return };
        let units = self.doc.device.units;
        // The heading "Image" and the buttons Adjust image and Trace image come from the shared Properties sections.
        ui.label(RichText::new(&im.name).color(theme::text_dim()));
        let dpi = im.px_w as f64 / (im.w / 25.4).max(1e-6);
        ui.label(format!("{} × {} px   {:.0} DPI   {} × {}", im.px_w, im.px_h, dpi, crate::units_ui::fmt_len(units, im.w, 1), crate::units_ui::fmt_len(units, im.h, 1)));
        ui.label(RichText::new(tr("Engraving uses the layer's interval, speed, power and dithering.")).color(theme::text_dim()));
    }

    fn layers_panel(&mut self, ui: &mut egui::Ui) {
        let (units, su) = (self.doc.device.units, self.doc.device.speed_unit);
        let before = self.doc.layers.clone();
        let used: Vec<bool> = (0..lc_core::LAYER_COUNT).map(|i| self.doc.scene.shapes.iter().any(|s| s.layer == i)).collect();
        self.material_header(ui);
        ui.label(RichText::new(tr("Layers are burnt from top to bottom.")).color(theme::text_dim()));
        // Headings of the three switches at the end of each row.
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                for (icon, tip) in [("wind", "Air pump on"), ("eye", "Visible"), ("zap", "Output (burn this layer)")] {
                    ui.allocate_ui_with_layout(egui::vec2(SWITCH_W, 18.0), egui::Layout::top_down(egui::Align::Center), |ui| {
                        let r = ui.add(crate::icons::slot(Some(icon), theme::text_dim()));
                        r.on_hover_text(tr(tip));
                    });
                }
            });
        });
        let order = self.doc.layer_order();
        let mut move_req: Option<(usize, bool)> = None;
        base_ui::widgets::list_with_splitter(ui, "layers_list", 230.0, |ui| {
        for &i in &order {
            if !(used[i] || self.show_all_layers || i == self.ed.active_layer) {
                continue;
            }
            let c = PALETTE[i];
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 3.0;
                if ui.add(egui::Button::image(crate::icons::slot(Some("chevron-up"), theme::text())).small()).on_hover_text(tr("Burn earlier")).clicked() {
                    move_req = Some((i, true));
                }
                if ui.add(egui::Button::image(crate::icons::slot(Some("chevron-down"), theme::text())).small()).on_hover_text(tr("Burn later")).clicked() {
                    move_req = Some((i, false));
                }
                let (r, resp) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::click());
                ui.painter().rect_filled(r, 3.0, Color32::from_rgb(c[0], c[1], c[2]));
                if self.ed.active_layer == i {
                    ui.painter().rect_stroke(r.expand(1.5), 4.0, egui::Stroke::new(2.0, theme::accent()), egui::StrokeKind::Outside);
                }
                if resp.clicked() {
                    self.ed.active_layer = i;
                }
                let image_layer = self.doc.is_image_layer(i);
                let l = &mut self.doc.layers[i];
                let tip = if l.description.trim().is_empty() { tr("Double-click to edit the layer options").to_string() } else { format!("{}\n\n{}", l.description.trim(), tr("Double-click to edit the layer options")) };
                let name = ui.selectable_label(self.ed.active_layer == i, &l.name).on_hover_text(tip);
                if name.clicked() {
                    self.ed.active_layer = i;
                }
                if name.double_clicked() {
                    self.ed.active_layer = i;
                    self.layer_dlg = Some(i);
                }
                mode_button(ui, &mut l.mode, image_layer);
                drag_speed(ui, units, su, false, &mut l.speed, 0.5, Some((0.5, 1000.0)));
                ui.add(egui::DragValue::new(&mut l.power).range(0.0..=100.0).unit(" %"));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    // Right to left: air pump, visible, output.
                    for (flag, tip) in [(&mut l.air_assist, "Air assist"), (&mut l.visible, "Visible"), (&mut l.output, "Output (burn this layer)")] {
                        ui.allocate_ui_with_layout(egui::vec2(SWITCH_W, 20.0), egui::Layout::top_down(egui::Align::Center), |ui| {
                            ui.checkbox(flag, "").on_hover_text(tr(tip));
                        });
                    }
                });
            });
        }
        });
        if let Some((i, up)) = move_req {
            self.checkpoint();
            self.doc.move_layer(i, up);
        }
        ui.checkbox(&mut self.show_all_layers, trf("Show all {} layers", &[&lc_core::LAYER_COUNT]));
        let has_images = self.doc.scene.shapes.iter().any(|s| s.layer == self.ed.active_layer && s.is_image());
        let mut layer_ctx = LayerCtx::of(&self.doc.device);
        layer_ctx.image_only = self.doc.is_image_layer(self.ed.active_layer);
        let l = &mut self.doc.layers[self.ed.active_layer];
        ui.horizontal(|ui| {
            let c = PALETTE[l.color.min(lc_core::LAYER_COUNT - 1)];
            let (r, _) = ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
            ui.painter().rect_filled(r, 3.0, Color32::from_rgb(c[0], c[1], c[2]));
            ui.painter().rect_stroke(r, 3.0, egui::Stroke::new(1.0, theme::border()), egui::StrokeKind::Inside);
            ui.label(RichText::new(trf("Cut settings — {}", &[&l.name])).strong());
        });
        let presets_ui = &mut self.presets_ui;
        ui.horizontal(|ui| {
            if ui.button(tr("Save preset…")).on_hover_text(tr("Keep the settings of this layer under this name")).clicked() {
                presets_ui.show();
            }
            if ui.button(tr("Load preset")).on_hover_text(tr("Put these settings on the layer")).clicked() {
                presets_ui.show();
            }
        });
        let panel_scope = format!("panel-{}", self.ed.active_layer);
        layer_settings_ui(ui, (units, su), l, panel_scope.as_str(), has_images, &layer_ctx);
        let now = ui.input(|i| i.time);
        self.commit_layer_edit(now, before);
    }

    /// Record an undo step (one per editing burst) and refresh when the layers changed.
    pub fn commit_layer_edit(&mut self, now: f64, before: Vec<lc_core::Layer>) {
        if self.doc.layers != before {
            // The settings of the layers belong to the project (and to the material it was made with), not to the device.
            if now - self.last_layer_undo > 0.8 {
                let mut snap = self.doc.clone();
                snap.layers = before;
                self.undo.push(snap);
                self.redo.clear();
            }
            self.last_layer_undo = now;
            self.touch();
        }
    }

    /// The window of the layer presets: the list, search, rename, delete, export and import; a click puts the preset on the active
    /// layer, with a step of undo. The name, colour, output and visibility of the layer stay.
    pub(crate) fn layer_presets_window(&mut self, ctx: &egui::Context) {
        use base_ui::layer_presets_ui::{window, Library, Pick};
        if !self.presets_ui.open {
            return;
        }
        let lib = self.presets.get_or_insert_with(|| Library::load(crate::layer_presets::FILE, &crate::layer_presets::valid));
        let li = self.ed.active_layer.min(self.doc.layers.len().saturating_sub(1));
        let current = self.doc.layers[li].clone();
        if let Some(Pick::Apply(i)) = window(ctx, &mut self.presets_ui, lib, &|| current.clone(), &crate::layer_presets::valid) {
            if let Some(p) = lib.items.get(i).map(|p| p.layer.clone()) {
                self.checkpoint();
                self.doc.layers[li].take_settings(&p);
                self.touch();
            }
        }
    }

    /// Window with every option of one layer (opened by double-clicking its name).
    pub fn layer_dialog(&mut self, ctx: &egui::Context) {
        let Some(i) = self.layer_dlg else { return };
        let before = self.doc.layers.clone();
        let (units, su) = (self.doc.device.units, self.doc.device.speed_unit);
        let has_images = self.doc.scene.shapes.iter().any(|s| s.layer == i && s.is_image());
        let mut layer_ctx = LayerCtx::of(&self.doc.device);
        layer_ctx.image_only = self.doc.is_image_layer(i);
        let mut open = true;
        let title = trf("Layer options — {}", &[&self.doc.layers[i].name]);
        crate::window_ui::popup(ctx, "layer_dialog", &title, [340.0, 220.0], &mut open, |ui| {
            let l = &mut self.doc.layers[i];
            egui::Grid::new("layer_head").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
                base_ui::widgets::var_label(ui, tr("Name"), "layer_name");
                ui.add(egui::TextEdit::singleline(&mut l.name).desired_width(140.0));
                ui.end_row();
                ui.label(tr("Colour"));
                let c = PALETTE[l.color.min(lc_core::LAYER_COUNT - 1)];
                let (r, _) = ui.allocate_exact_size(egui::vec2(34.0, 18.0), egui::Sense::hover());
                ui.painter().rect_filled(r, 3.0, Color32::from_rgb(c[0], c[1], c[2]));
                ui.end_row();
                ui.label(tr("Output (burn this layer)"));
                ui.checkbox(&mut l.output, "");
                ui.end_row();
                ui.label(tr("Visible"));
                ui.checkbox(&mut l.visible, "");
                ui.end_row();
            });
            ui.separator();
            layer_settings_ui(ui, (units, su), l, "dialog", has_images, &layer_ctx);
        });
        let now = ctx.input(|i| i.time);
        self.commit_layer_edit(now, before);
        if !open {
            self.layer_dlg = None;
        }
    }

    /// Live view of everything crossing the serial port.
    fn console_panel(&mut self, ui: &mut egui::Ui) {
        if let Some(line) = self.console.show(ui, self.connected, &self.ed.grid_prefs.console) {
            self.link.send(Cmd::Line(line));
        }
    }
}

/// Width of the cell of one of the switches (output, visible, air pump) in the layer list.
const SWITCH_W: f32 = 22.0;

/// The icon of a layer mode in the list of layers.
fn mode_icon(m: LayerMode) -> &'static str {
    match m {
        LayerMode::Line => "route",
        LayerMode::Fill => "grid-3x3",
        LayerMode::FillAndLine => "layers",
        LayerMode::Offset => "target",
        LayerMode::Image => "image",
    }
}

/// The mode of a layer in its row of the list: an icon (the name of the mode is in the tip) that opens the choice of another
/// mode. A layer of pictures is always in the Image mode, so there is nothing to choose.
fn mode_button(ui: &mut egui::Ui, mode: &mut LayerMode, image_layer: bool) {
    let shown = if image_layer { LayerMode::Image } else { *mode };
    let tip = format!("{}: {}", tr("Mode"), tr(shown.label()));
    ui.add_enabled_ui(!image_layer, |ui| {
        let r = ui.menu_button(crate::icons::slot(Some(mode_icon(shown)), theme::text()), |ui| {
            for m in LayerMode::ALL {
                let b = egui::Button::image_and_text(crate::icons::slot(Some(mode_icon(m)), theme::text()), tr(m.label())).selected(*mode == m);
                if ui.add(b).clicked() {
                    *mode = m;
                    ui.close();
                }
            }
        });
        r.response.on_hover_text(tip);
    });
}

/// The cut settings of one layer: mode, speed, power, passes, fill options and image options.
/// `id_scope` keeps the widget ids apart when the same settings are shown in the panel and in the dialog.
/// What the layer settings need to know about the device.
pub struct LayerCtx {
    /// Acceleration of the machine, mm/s² (0 = not known): the braking distance at the layer's speed is suggested as overscan.
    pub accel: f64,
    /// The GRBL-like dialects can switch between constant and dynamic power per layer.
    pub power_modes: bool,
    /// The machine has a Z axis: layers can set a height and a step per pass.
    pub has_z: bool,
    /// The machine has a rotary attachment switched on: layers can be marked as rotary.
    pub rotary: bool,
    /// Names and beam spots (mm, the smaller side; 0 = not known) of the laser heads.
    pub heads: Vec<(String, f64)>,
    /// The layer holds only images: its mode is Image and cannot be changed.
    pub image_only: bool,
}

impl LayerCtx {
    pub fn of(dev: &lc_core::Device) -> LayerCtx {
        LayerCtx {
            accel: dev.speeds.acceleration,
            power_modes: dev.dialect().is_grbl(),
            has_z: dev.axes.has_z,
            rotary: dev.rotary.enabled,
            image_only: false,
            heads: dev.heads.iter().enumerate().map(|(i, h)| (if h.name.trim().is_empty() { trf("Head {}", &[&(i + 1)]) } else { h.name.clone() }, if h.spot_x > 0.0 && h.spot_y > 0.0 { h.spot_x.min(h.spot_y) } else { h.spot_x.max(h.spot_y) })).collect(),
        }
    }
}

pub fn layer_settings_ui(ui: &mut egui::Ui, (units, su): (lc_core::Units, lc_core::SpeedUnit), l: &mut lc_core::Layer, id_scope: &str, has_images: bool, dev: &LayerCtx) {
    let overscan_hint = |v: f64| (dev.accel > 0.0).then(|| v * v / (2.0 * dev.accel));
    let power_modes = dev.power_modes;
    egui::Grid::new(("cut", id_scope)).num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
        ui.label(tr("Description"));
        ui.add(egui::TextEdit::multiline(&mut l.description).desired_rows(2).desired_width(f32::INFINITY));
        l.trim_description();
        ui.end_row();
        ui.label(tr("Mode"));
        // A layer of images is in the Image mode and stays there; everything else can still be set.
        ui.add_enabled_ui(!dev.image_only, |ui| {
            egui::ComboBox::from_id_salt(("cm", id_scope)).selected_text(tr(l.mode.label())).show_ui(ui, |ui| {
                for m in LayerMode::ALL {
                    ui.selectable_value(&mut l.mode, m, tr(m.label()));
                }
            });
        });
        ui.end_row();
        ui.label(tr("Speed"));
        drag_speed(ui, units, su, false, &mut l.speed, 0.5, Some((0.5, 1000.0)));
        ui.end_row();
        ui.label(tr("Power (%)"));
        ui.add(egui::Slider::new(&mut l.power, 0.0..=100.0));
        ui.end_row();
        ui.label(tr("Passes"));
        ui.add(egui::DragValue::new(&mut l.passes).range(1..=100));
        ui.end_row();
        if matches!(l.mode, LayerMode::Line | LayerMode::FillAndLine) {
            ui.label(tr("Kerf offset"));
            drag_len(ui, units, &mut l.kerf, 0.01, Some((-5.0, 5.0))).on_hover_text(tr("Moves the outline out (in, when negative) to make up for the width of the cut. 0 = off."));
            ui.end_row();
        }
        if dev.rotary {
            ui.label(tr("Rotary"));
            ui.checkbox(&mut l.rotary, tr("Burn this layer on the rotary")).on_hover_text(tr("All burning layers must be rotary, or none. The design may not be higher than the way round the workpiece."));
            ui.end_row();
        }
        if dev.has_z {
            ui.label(tr("Z height"));
            ui.add(egui::DragValue::new(&mut l.z_start).speed(0.1).unit(" mm")).on_hover_text(tr("Machine Z the head goes to before the first pass. 0 together with 0 per pass = Z is not moved."));
            ui.end_row();
            ui.label(tr("Z per pass"));
            ui.add(egui::DragValue::new(&mut l.z_step).speed(0.05).unit(" mm")).on_hover_text(tr("How far Z moves with each further pass (negative goes down on a machine where up is +Z). 0 = Z stays."));
            ui.end_row();
        }
        if dev.heads.len() > 1 {
            ui.label(tr("Laser head"));
            let shown = dev.heads.get(l.head).map(|h| h.0.clone()).unwrap_or_else(|| dev.heads[0].0.clone());
            egui::ComboBox::from_id_salt(("head", id_scope)).selected_text(shown).show_ui(ui, |ui| {
                for (i, (name, _)) in dev.heads.iter().enumerate() {
                    ui.selectable_value(&mut l.head, i, name);
                }
            });
            ui.end_row();
        }
        ui.label(tr("Air assist"));
        ui.checkbox(&mut l.air_assist, tr("Air pump on")).on_hover_text(tr("Switch the air pump on while this layer burns (M8 / M9)"));
        ui.end_row();
        if power_modes {
            ui.label(tr("Power mode"));
            egui::ComboBox::from_id_salt(("pm", id_scope)).selected_text(tr(l.power_mode.label())).show_ui(ui, |ui| {
                for m in lc_core::PowerMode::ALL {
                    ui.selectable_value(&mut l.power_mode, m, tr(m.label()));
                }
            })
            .response
            .on_hover_text(tr("M4 (dynamic) lowers the power in corners and while accelerating; M3 (constant) keeps it. The G-code switches between them when layers differ."));
            ui.end_row();
        }
        if l.mode == LayerMode::Offset {
            ui.label(tr("Interval"));
            drag_len(ui, units, &mut l.interval, 0.005, Some((0.01, 5.0)));
            ui.end_row();
            let spot = dev.heads.get(l.head).map(|h| h.1).unwrap_or(0.0);
            if spot > 0.0 && l.interval < spot - 1e-9 {
                ui.label("");
                ui.label(RichText::new(trf("The interval is smaller than the beam spot ({}): neighbouring lines overlap.", &[&crate::units_ui::fmt_len(units, spot, 3)])).small().color(Color32::from_rgb(0xe8, 0x8a, 0x1f)));
                ui.end_row();
            }
        } else if l.mode != LayerMode::Line {
            ui.label(tr("Interval"));
            drag_len(ui, units, &mut l.interval, 0.005, Some((0.01, 5.0)));
            ui.end_row();
            let spot = dev.heads.get(l.head).map(|h| h.1).unwrap_or(0.0);
            if spot > 0.0 && l.interval < spot - 1e-9 {
                ui.label("");
                ui.label(RichText::new(trf("The interval is smaller than the beam spot ({}): neighbouring lines overlap.", &[&crate::units_ui::fmt_len(units, spot, 3)])).small().color(Color32::from_rgb(0xe8, 0x8a, 0x1f)));
                ui.end_row();
            }
            ui.label(tr("Scan angle"));
            ui.add(egui::DragValue::new(&mut l.angle).range(-180.0..=180.0).unit("°"));
            ui.end_row();
            ui.label(tr("Overscan"));
            let r = drag_len(ui, units, &mut l.overscan, 0.1, Some((0.0, 20.0)));
            if let Some(mm) = overscan_hint(l.speed) {
                r.on_hover_text(trf("Suggested: {} (the braking distance at this speed and the machine's acceleration)", &[&crate::units_ui::fmt_len(units, mm, 2)]));
            }
            ui.end_row();
            ui.label(tr("Bidirectional"));
            ui.checkbox(&mut l.bidirectional, "");
            ui.end_row();
        }
    });
    if matches!(l.mode, LayerMode::Line | LayerMode::FillAndLine) {
        cut_options_ui(ui, units, l, id_scope);
    }
    if l.mode == LayerMode::Image && !dev.image_only {
        ui.label(RichText::new(tr("Vector shapes on a layer in the Image mode are not burnt.")).small().color(Color32::from_rgb(0xe8, 0x8a, 0x1f)));
    }
    // Dithering only matters for bitmap images, not for vector shapes.
    if !has_images {
        return;
    }
    egui::CollapsingHeader::new(tr("Image settings")).id_salt(("img_hdr", id_scope)).default_open(dev.image_only).show(ui, |ui| {
        ui.label(RichText::new(tr("Images use the interval, speed, power and overscan of their layer.")).color(theme::text_dim()));
        egui::Grid::new(("img_cut", id_scope)).num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
            ui.label(tr("Dithering"));
            egui::ComboBox::from_id_salt(("dither", id_scope)).selected_text(tr(l.dither.label())).show_ui(ui, |ui| {
                for d in Dither::ALL {
                    ui.selectable_value(&mut l.dither, d, tr(d.label())).on_hover_text(tr(d.hint()));
                }
            })
            .response
            .on_hover_text(tr(l.dither.hint()));
            ui.end_row();
            ui.label(tr("Min power (%)"));
            let max = l.power;
            ui.add(egui::Slider::new(&mut l.min_power, 0.0..=max));
            ui.end_row();
        });
    });
}

/// Perforation and tabs of a line layer (collapsed until switched on).
fn cut_options_ui(ui: &mut egui::Ui, units: lc_core::Units, l: &mut lc_core::Layer, id_scope: &str) {
    use lc_core::cutopts::TabMode;
    egui::CollapsingHeader::new(format!("{} / {}", tr("Lead in"), tr("Lead out"))).id_salt(("lead", id_scope)).default_open(!l.lead.is_off()).show(ui, |ui| {
        egui::Grid::new(("lead_g", id_scope)).num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
            base_ui::lead_ui::rows(ui, units, &mut l.lead);
        });
    });
    egui::CollapsingHeader::new(tr("Perforation")).id_salt(("perf", id_scope)).default_open(l.perforation.enabled).show(ui, |ui| {
        ui.checkbox(&mut l.perforation.enabled, tr("Perforation mode")).on_hover_text(tr("Alternates cutting and skipping along the outline."));
        ui.add_enabled_ui(l.perforation.enabled, |ui| {
            egui::Grid::new(("perf_g", id_scope)).num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
                ui.label(tr("Cut length"));
                drag_len(ui, units, &mut l.perforation.cut, 0.05, Some((0.01, 100.0)));
                ui.end_row();
                ui.label(tr("Skip length"));
                drag_len(ui, units, &mut l.perforation.skip, 0.05, Some((0.01, 100.0)));
                ui.end_row();
            });
        });
    });
    egui::CollapsingHeader::new(tr("Tabs / bridges")).id_salt(("tabs", id_scope)).default_open(l.tabs.enabled).show(ui, |ui| {
        ui.checkbox(&mut l.tabs.enabled, tr("Tabs / bridges")).on_hover_text(tr("Leaves short stretches of the outline uncut (or cut weakly) so the piece stays in place. They are placed automatically."));
        ui.add_enabled_ui(l.tabs.enabled, |ui| {
            egui::Grid::new(("tabs_g", id_scope)).num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
                ui.label(tr("Tab size"));
                drag_len(ui, units, &mut l.tabs.size, 0.05, Some((0.05, 100.0)));
                ui.end_row();
                ui.label(tr("Placement"));
                ui.vertical(|ui| {
                    ui.selectable_value(&mut l.tabs.mode, TabMode::Even, tr("Even spacing"));
                    ui.selectable_value(&mut l.tabs.mode, TabMode::PerShape, tr("Tabs per shape"));
                });
                ui.end_row();
                if l.tabs.mode == TabMode::Even {
                    ui.label(tr("Spacing"));
                    drag_len(ui, units, &mut l.tabs.spacing, 0.5, Some((0.5, 10_000.0)));
                    ui.end_row();
                    ui.label(tr("Min tabs"));
                    ui.add(egui::DragValue::new(&mut l.tabs.min_tabs).range(0..=1000));
                    ui.end_row();
                } else {
                    ui.label(tr("Tabs per shape"));
                    ui.add(egui::DragValue::new(&mut l.tabs.per_shape).range(0..=1000));
                    ui.end_row();
                }
                ui.label(tr("Limit max tabs"));
                ui.horizontal(|ui| {
                    ui.checkbox(&mut l.tabs.limit_max, "");
                    ui.add_enabled(l.tabs.limit_max, egui::DragValue::new(&mut l.tabs.max_tabs).range(0..=1000));
                });
                ui.end_row();
                ui.label(tr("Tab cut power"));
                ui.add(egui::DragValue::new(&mut l.tabs.cut_power).range(0.0..=100.0).unit(" %")).on_hover_text(tr("Percent of the layer's power over a tab; 0 = the laser is off."));
                ui.end_row();
                ui.label(tr("Skip inner shapes"));
                ui.checkbox(&mut l.tabs.skip_inner, "");
                ui.end_row();
            });
        });
    });
}

#[cfg(test)]
mod mode_tests {
    use super::*;

    #[test]
    fn every_layer_mode_has_its_own_icon_that_exists() {
        let have: std::collections::HashSet<&str> = base_ui::icons::all_names().into_iter().collect();
        let modes = [LayerMode::Line, LayerMode::Fill, LayerMode::FillAndLine, LayerMode::Offset, LayerMode::Image];
        let icons: Vec<&str> = modes.iter().map(|m| mode_icon(*m)).collect();
        for i in &icons {
            assert!(have.contains(i), "{i}");
        }
        let unique: std::collections::HashSet<&&str> = icons.iter().collect();
        assert_eq!(unique.len(), modes.len(), "the icons differ: {icons:?}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with_plugin() -> (App, eframe::egui::Context, std::path::PathBuf) {
        let base = std::env::temp_dir().join(format!("lc-plugin-tab-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let p = base.join("plugins/my-tools");
        std::fs::create_dir_all(&p).unwrap();
        std::fs::write(p.join("plugin.json"), r#"{"id":"my-tools","name":"My tools","postprocessors":[{"id":"n","name":"Numbers","script":"post.rhai"}]}"#).unwrap();
        std::fs::write(p.join("post.rhai"), "fn post(lines, ctx) { lines }").unwrap();
        let ctx = eframe::egui::Context::default();
        let mut a = App::build(&ctx, None, false);
        a.plugins = base_ui::plugins_ui::PluginsUi::new("lightcreator", &base);
        (a, ctx, base)
    }

    #[test]
    fn a_plugin_with_a_postprocessor_has_a_tab_that_chooses_it_and_goes_when_the_plugin_does() {
        let (mut a, ctx, base) = with_plugin();
        assert_eq!(a.extra_tabs(), ["plugin:my-tools"]);
        assert_eq!(a.tab_label("plugin:my-tools"), "My tools");
        a.pick_side_tab("plugin:my-tools");
        assert_eq!((a.side_tab, a.shown_tab_id()), (SideTab::Plugin, "plugin:my-tools"));
        let mut out = ctx.run_ui(Default::default(), |ui| a.side_panel(ui));
        out.textures_delta.clear();
        assert_eq!(a.side_tab, SideTab::Plugin, "the tab is drawn");
        // The plugin is switched off: its tab is gone and the first tab is shown.
        a.plugins.registry.set_enabled("my-tools", false).unwrap();
        let mut out = ctx.run_ui(Default::default(), |ui| a.side_panel(ui));
        out.textures_delta.clear();
        assert_eq!(a.side_tab, SideTab::Properties);
        let _ = std::fs::remove_dir_all(base);
    }
}

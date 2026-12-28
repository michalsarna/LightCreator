//! The colours of the preview chosen by the user: of an operation or of a layer, instead of the automatic ones. They only change the
//! picture, so they are kept with the settings of the program (as the colour of the work area is), not in the project.
use crate::preview_ui::ColorBy;
use eframe::egui::{self, Color32};
use lc_core::gcode::{Job, OpInfo};
use lc_core::PALETTE;
use std::collections::BTreeMap;

/// The chosen colours, by the name of the operation or of the layer (see [`key`]).
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(transparent)]
pub struct PreviewColours(BTreeMap<String, [u8; 3]>);

/// What a colour is kept under: the layer, or the layer with the operation and its pass.
fn key(by: ColorBy, o: &OpInfo) -> String {
    match by {
        ColorBy::Operation => format!("{}/{:?}/{}", o.layer, o.kind, o.pass),
        ColorBy::Layer => o.layer.to_string(),
    }
}

impl PreviewColours {
    pub fn is_own(&self, by: ColorBy, o: &OpInfo) -> bool {
        self.0.contains_key(&key(by, o))
    }
    pub fn set(&mut self, by: ColorBy, o: &OpInfo, c: Option<[u8; 3]>) {
        match c {
            Some(c) => self.0.insert(key(by, o), c),
            None => self.0.remove(&key(by, o)),
        };
    }
    /// The colour of every operation of `job`: the chosen one, else the automatic one.
    pub fn of_job(&self, by: ColorBy, job: &Job, layers: &[lc_core::Layer]) -> Vec<Color32> {
        let n = job.ops.len();
        let auto = |i: usize, o: &OpInfo| match by {
            ColorBy::Operation => op_color(i, n),
            ColorBy::Layer => layer_ink(PALETTE[layers.get(o.layer).map_or(0, |l| l.color).min(lc_core::LAYER_COUNT - 1)]),
        };
        job.ops.iter().enumerate().map(|(i, o)| self.0.get(&key(by, o)).map_or_else(|| auto(i, o), |c| Color32::from_rgb(c[0], c[1], c[2]))).collect()
    }
}

/// The colour in the list of the operations, a button that opens the choice of another one; beside it, while a colour of one's own is
/// set, the way back to the automatic one. `Some(Some(colour))`: chosen, `Some(None)`: back to the automatic one.
pub fn swatch(ui: &mut egui::Ui, colour: Color32, own: bool) -> Option<Option<[u8; 3]>> {
    let mut picked = None;
    ui.scope(|ui| {
        ui.spacing_mut().interact_size = egui::vec2(18.0, 16.0);
        let mut c = [colour.r(), colour.g(), colour.b()];
        if ui.color_edit_button_srgb(&mut c).changed() {
            picked = Some(Some(c));
        }
    });
    if own && base_ui::widgets::icon_button(ui, "rotate-ccw", base_ui::i18n::tr("Back to the automatic colour"), true, 18.0) {
        picked = Some(None);
    }
    picked
}

/// Evenly spread, clearly different colours for the n-th of `n` operations, deep enough to stand out on a light work area (as the
/// pens of PenCreator do).
fn op_color(i: usize, n: usize) -> Color32 {
    let h = (i as f32 / n.max(1) as f32) * 0.85 + 0.02;
    let (s, v) = (0.85, 0.66 - 0.10 * ((i % 2) as f32));
    let k = |off: f32| {
        let t = (h * 6.0 + off).rem_euclid(6.0);
        let x = (t - 3.0).abs() - 1.0;
        v * (1.0 - s * x.clamp(0.0, 1.0))
    };
    Color32::from_rgb((k(0.0) * 255.0) as u8, (k(4.0) * 255.0) as u8, (k(2.0) * 255.0) as u8)
}

/// The colour of a layer in the preview: the colour of the layer, deepened so a light one (yellow, cyan) shows on a light work area.
fn layer_ink(p: [u8; 3]) -> Color32 {
    let k = |c: u8| (c as f32 * 0.7).round() as u8;
    Color32::from_rgb(k(p[0]), k(p[1]), k(p[2]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::{App, Screen};
    use egui_kittest::kittest::Queryable;

    fn app() -> App {
        let mut a = App::build(&egui::Context::default(), None, false);
        a.screen = Screen::Editor;
        for l in [0, 1] {
            a.doc.add(l, lc_core::Kind::Rect { w: 40.0, h: 30.0 }, lc_core::Xf::translate(20.0 + 60.0 * l as f64, 20.0));
        }
        a.show_preview = true;
        a.pv.box3d = Some(false);
        a
    }

    fn harness(a: App) -> egui_kittest::Harness<'static, App> {
        let mut h = egui_kittest::Harness::builder().allow_missing_glyphs().with_accessibility_check(false).with_size([1000.0, 560.0]).with_context_setup(|ctx| {
            base_ui::fonts::install(ctx);
            crate::icons::install(ctx);
        }).build_ui_state(|ui, a: &mut App| a.preview_work_panel(ui), a);
        h.run_steps(4);
        h
    }

    fn click(h: &mut egui_kittest::Harness<'_, App>, p: egui::Pos2) {
        h.hover_at(p);
        h.run_steps(1);
        for pressed in [true, false] {
            h.event(egui::Event::PointerButton { pos: p, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() });
            h.run_steps(1);
        }
        h.run_steps(3);
    }

    /// Whether a line of the picture has the colour.
    fn drawn(h: &egui_kittest::Harness<'_, App>, c: Color32) -> bool {
        fn has(s: &egui::Shape, c: Color32) -> bool {
            match s {
                egui::Shape::Vec(v) => v.iter().any(|s| has(s, c)),
                egui::Shape::Path(p) => p.stroke.color == egui::epaint::ColorMode::Solid(c),
                egui::Shape::LineSegment { stroke, .. } => stroke.color == c,
                egui::Shape::Mesh(m) => m.vertices.iter().any(|v| v.color == c),
                _ => false,
            }
        }
        h.output().shapes.iter().any(|s| has(&s.shape, c))
    }

    #[test]
    fn a_chosen_colour_is_of_one_operation_or_of_one_layer_and_can_be_taken_back() {
        let mut h = harness(app());
        let job = h.state().pv.job.as_ref().unwrap().1.clone();
        assert_eq!(job.ops.len(), 2);
        let layers = h.state().doc.layers.clone();
        let mut p = PreviewColours::default();
        let auto = p.of_job(ColorBy::Operation, &job, &layers);
        p.set(ColorBy::Operation, &job.ops[0], Some([255, 255, 255]));
        assert_eq!(p.of_job(ColorBy::Operation, &job, &layers), vec![Color32::WHITE, auto[1]]);
        assert_ne!(p.of_job(ColorBy::Layer, &job, &layers)[0], Color32::WHITE, "the colours by layer are chosen apart");
        let back: PreviewColours = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        assert_eq!(back, p);
        let c = Color32::from_rgb(1, 250, 3);
        assert!(!drawn(&h, c));
        h.state_mut().pv.colours.set(ColorBy::Operation, &job.ops[0], Some([1, 250, 3]));
        h.run_steps(2);
        assert!(drawn(&h, c), "the lines have the chosen colour");
        // The way back stands between the colour and the name.
        let row = h.get_by_label_contains("1. C00").rect();
        click(&mut h, egui::pos2(row.left() - 19.0, row.center().y));
        assert!(!drawn(&h, c) && h.state().pv.colours == PreviewColours::default(), "back to the automatic one");
    }

    /// The colour in the list opens the choice, a click in it changes the picture, and the project is not touched.
    #[test]
    fn a_click_on_the_colour_in_the_list_changes_it() {
        for solid in [false, true] {
            let mut a = app();
            a.pv.box3d = Some(solid);
            let revision = a.revision;
            let mut h = harness(a);
            let row = h.get_by_label_contains("1. C00").rect();
            click(&mut h, egui::pos2(row.left() - 14.0, row.center().y));
            if let Ok(p) = std::env::var("LC_COLOUR_SHOT") {
                h.render().unwrap().save(p).unwrap();
            }
            assert!(h.state().pv.colours == PreviewColours::default());
            // The square of the picker lies under the button.
            click(&mut h, egui::pos2(row.left() + 60.0, row.bottom() + 150.0));
            let a = h.state();
            let job = &a.pv.job.as_ref().unwrap().1;
            assert!(a.pv.colours.is_own(ColorBy::Operation, &job.ops[0]), "a colour was chosen (3D: {solid})");
            assert!(!a.pv.colours.is_own(ColorBy::Operation, &job.ops[1]));
            assert_eq!(a.revision, revision, "the project did not change");
            assert_eq!(a.pv.burn_look, !solid, "on the object in 3D the burn colours go off, or the choice would not be seen");
            assert!(a.settings_pairs().iter().any(|(k, v)| *k == "preview_colours" && v.contains("0/")), "kept with the settings");
        }
    }
}

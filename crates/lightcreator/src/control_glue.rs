//! The Control tab of the side panel, the same as in MillCreator and PenCreator (the panel is in baseCreator,
//! `base_ui::control_ui`), driven through what is special to a laser: the controllers (GRBL, Marlin…), the margins and
//! limits of a jog, and a job that counts from the machine's zero. So the positions are shown but the work zero is not moved
//! from here, there is no spindle and no probe, and nothing is sent that the controller of the device does not understand.
use base_ui::units_ui::UnitAfter;
use crate::app::App;
use crate::i18n::tr;
use crate::laser::Cmd;
use crate::theme;
use lc_core::control::{Axis, Control};
use base_ui::control_ui::{self, ControlCtx, ControlTarget, Quick};
use eframe::egui::{self, RichText};
use lc_core::controller::Action;
use lc_core::Controller;

/// What the last report of the controller said about where the head is.
#[derive(Clone, Debug, Default)]
pub struct Where {
    pub wpos: Option<[f64; 3]>,
    pub mpos: Option<[f64; 3]>,
    wco: Option<[f64; 3]>,
    pub pins: String,
    /// Is the laser on, when the controller says its power?
    pub laser_on: Option<bool>,
}

impl Where {
    /// A status report of a GRBL controller came in.
    pub fn take(&mut self, r: &lc_core::grbl_status::Report) {
        if let Some(w) = r.wco {
            self.wco = Some(w);
        }
        self.mpos = lc_core::grbl_status::machine_position(r, self.wco).or(self.mpos);
        self.wpos = lc_core::grbl_status::work_position(r, self.wco).or(self.wpos);
        self.pins = r.pins.clone().unwrap_or_default();
        self.laser_on = r.feed_spindle.map(|(_, s)| s > 0.0 && r.state == "Run");
    }

    pub fn forget(&mut self) {
        *self = Where::default();
    }
}

/// The laser as the Control tab sees it.
pub(crate) struct LaserTarget<'a> {
    pub(crate) app: &'a mut App,
}

impl ControlTarget for LaserTarget<'_> {
    fn connected(&self) -> bool {
        self.app.connected
    }
    fn state(&self) -> String {
        if self.app.connected {
            self.app.machine.0.clone()
        } else {
            String::new()
        }
    }
    fn fw_label(&self) -> Option<String> {
        None
    }
    fn alarm_code(&self) -> Option<u32> {
        None
    }
    fn is_alarm(&self) -> bool {
        self.app.connected && self.app.machine.0.starts_with("Alarm")
    }
    fn wpos(&self) -> [f64; 3] {
        self.app.pos.wpos.unwrap_or([f64::NAN; 3])
    }
    fn mpos(&self) -> [f64; 3] {
        // Without a full report only the simple status is known: the position it gives is the machine one.
        self.app.pos.mpos.unwrap_or([self.app.machine.1, self.app.machine.2, self.app.machine_z])
    }
    fn pins(&self) -> String {
        self.app.pos.pins.clone()
    }
    fn wcs(&self) -> u8 {
        1
    }
    fn busy(&self) -> bool {
        self.app.job_running()
    }
    fn keyboard_jog(&self) -> bool {
        self.app.keyboard_jog
    }
    fn set_keyboard_jog(&mut self, on: bool) {
        self.app.keyboard_jog = on;
    }
    // The work zero is not moved from here (`zeroing` is off in the panel): a job counts from the machine's zero.
    fn set_position(&mut self, _values: &[(Axis, f64)]) {}
    fn select_wcs(&mut self, _n: u8) {}
    fn jog(&mut self, dx: f64, dy: f64, dz: f64, feed: f64) {
        // The pad counts Y up towards the back; the laser's Y grows downwards on the screen. The limits, the margins and the
        // controller of the device decide what is sent.
        if dx != 0.0 || dy != 0.0 {
            if let Some(a) = self.app.jog_action_at(dx, -dy, feed) {
                self.app.run_action(a);
            }
        }
        if dz != 0.0 && self.app.doc.device.axes.has_z {
            if let Some(a) = self.app.jog_z_distance(dz, feed) {
                self.app.run_action(a);
            }
        }
    }
    fn cancel_jog(&mut self) {
        let a = self.app.doc.device.link_controller().cancel_jog();
        self.app.run_action(a);
    }
    fn unlock(&mut self) {
        let a = self.app.doc.device.link_controller().unlock();
        self.app.run_action(a);
    }
    fn lines(&mut self, ls: Vec<String>) {
        for l in ls {
            self.app.link.send(Cmd::Line(l));
        }
    }
    fn line(&mut self, l: String) {
        self.app.link.send(Cmd::Line(l));
    }
    fn run_macro(&mut self, _code: &str, _safe_z: f64, _job_box: Option<([f64; 3], [f64; 3])>) -> Result<usize, String> {
        Err("the macros of a laser are listed below".into())
    }
    fn probe_closed(&self) -> bool {
        false
    }
    fn last_probe(&self) -> Option<([f64; 3], bool)> {
        None
    }
    fn probe(&mut self, _c: &Control, _axis: Axis, _dir: i8, _tool_diameter: f64) -> Result<(), String> {
        Err("a laser has no probe".into())
    }
    fn spindle_s(&self, rpm: f64, _max_rpm: f64) -> f64 {
        rpm
    }
}

impl App {
    /// Home, Unlock, Pause and Resume, 2 × 2 with icons: in the Device tab under the connection and at the top of the Control tab.
    pub fn quick_row(&mut self, ui: &mut egui::Ui) {
        let ctrl = self.doc.device.link_controller();
        let moves = self.connected && !self.job_running();
        let held = control_ui::may_resume(&self.machine.0, self.job_running());
        let action = match control_ui::quick_buttons(ui, moves, self.connected, held) {
            Some(Quick::Home) => ctrl.home(),
            Some(Quick::Unlock) => ctrl.unlock(),
            Some(Quick::Pause) => ctrl.pause(),
            Some(Quick::Resume) => ctrl.resume(),
            None => Action::None,
        };
        self.run_action(action);
    }

    /// The step and the speed of a jog are the ones of the device (also edited in the Device tab): the panel starts from them,
    /// and what is changed in it goes back, so the two places cannot differ.
    fn sync_jog_settings(&mut self) {
        let fmt = |v: f64| format!("{v}");
        let parse = |t: &str| t.trim().replace(',', ".").parse::<f64>().ok().filter(|v| v.is_finite() && *v >= 0.1 && *v <= 200.0);
        let step = self.doc.device.jog_step;
        match (self.jog_seen_step, parse(&self.ctl.xy_text)) {
            // Changed in the panel since the last frame: the device follows.
            (Some(seen), Some(typed)) if (seen - step).abs() < 1e-9 && (typed - step).abs() > 1e-9 => self.doc.device.jog_step = typed,
            // The device's own step is shown (first frame, or it was changed in the Device tab).
            _ => {
                if parse(&self.ctl.xy_text).map_or(true, |t| (t - step).abs() > 1e-9) {
                    self.ctl.xy_text = fmt(step);
                }
            }
        }
        self.jog_seen_step = Some(self.doc.device.jog_step);
        if let Some(f) = self.ctl.feed_xy.take() {
            self.doc.device.jog_feed = f.clamp(10.0, 20000.0);
        }
    }

    /// The Control tab.
    pub fn control_panel(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical().id_salt("tab_control").auto_shrink([false, false]).show(ui, |ui| {
            self.quick_row(ui);
            ui.add_space(4.0);
            self.start_button(ui);
            ui.add_space(4.0);
            // STOP is live only while the machine works (a job, a frame, a jog, homing).
            if control_ui::stop_button(ui, self.machine_busy()) {
                self.abort_job();
            }
            ui.add_space(4.0);
            // Under START and STOP, like in the other programs: the two ways of tracing the work with the laser at the power of the
            // frame.
            self.outline_buttons(ui);
            ui.add_space(4.0);
            ui.separator();
            ui.add_space(4.0);
            self.sync_jog_settings();
            let dev = &self.doc.device;
            let mut control = Control::default();
            control.jog.xy_feed = dev.jog_feed;
            control.jog.z_feed = dev.jog_feed;
            let ctx = ControlCtx {
                control: &control,
                safe_z: 0.0,
                tool_diameter: 0.0,
                job_box: None,
                probe: false,
                travel: [dev.area.bed_w, dev.area.bed_h, (dev.axes.z_max - dev.axes.z_min).abs()],
                spindle: None,
                zeroing: false,
                z_axis: dev.axes.has_z,
                hold_to_move: dev.link_controller() == Controller::Grbl,
            };
            let mut st = std::mem::take(&mut self.ctl);
            let say = control_ui::panel(ui, &mut LaserTarget { app: self }, &mut st, &ctx);
            self.ctl = st;
            if let Some(s) = say {
                self.status = s;
            }
            self.control_options(ui);
            self.control_extras(ui);
        });
    }

    /// START, wide, and TEST beside it (blue): streams the job to the laser, or sends it in the check mode of GRBL.
    fn start_button(&mut self, ui: &mut egui::Ui) {
        let can = self.can_start();
        let tip = if can {
            tr("Stream the job to the connected laser")
        } else if self.job_running() {
            tr("A job is running.")
        } else {
            tr("Connect to the machine first (Device tab)")
        };
        let test_tip = base_ui::test_run::test_tip(self.connected, self.job_running(), self.has_check_mode());
        let (start, test) = base_ui::test_run::start_and_test(ui, (can, tip), (self.can_test(), test_tip));
        if start {
            self.send_job();
        }
        if test {
            self.test_job();
        }
    }

    /// Outline and Outline frame, in a row of two with icons: the outline that wraps all the shapes like a rubber band (always the
    /// left one), and the box round them (the old Frame button).
    fn outline_buttons(&mut self, ui: &mut egui::Ui) {
        let on = self.connected && !self.job_running();
        let half = ((ui.available_width() - ui.spacing().item_spacing.x) / 2.0).max(60.0);
        let tip_box = if self.connected { tr("Trace the bounding box") } else { tr("Connect to the machine first (Device tab)") };
        let tip_outline = if self.connected { tr("Trace the outline that wraps all the shapes, like a rubber band.") } else { tr("Connect to the machine first (Device tab)") };
        // Yellow: the head moves round the work.
        let ink = base_ui::theme::frame_ink();
        egui::Grid::new("outline_buttons").num_columns(2).show(ui, |ui| {
            let outline = egui::Button::image_and_text(crate::icons::slot(Some("lasso-select"), ink), RichText::new(tr("Outline")).size(15.0).color(ink)).fill(base_ui::theme::frame_fill()).min_size(egui::vec2(half, 32.0));
            if ui.add_enabled(on, outline).on_hover_text(tip_outline).on_disabled_hover_text(tip_outline).clicked() {
                self.frame_with(true);
            }
            let frame = egui::Button::image_and_text(crate::icons::slot(Some("square-dashed"), ink), RichText::new(tr("Outline frame")).size(15.0).color(ink)).fill(base_ui::theme::frame_fill()).min_size(egui::vec2(half, 32.0));
            if ui.add_enabled(on, frame).on_hover_text(tip_box).on_disabled_hover_text(tip_box).clicked() {
                self.frame_with(false);
            }
            ui.end_row();
        });
        // The options of the job, under the buttons that start things: this session only, they change the G-code.
        let running = self.job_running();
        ui.add_enabled_ui(!running, |ui| {
            ui.checkbox(&mut self.one_by_one, tr("One element at a time")).on_hover_text(tr("The layers keep their order; on each layer its elements (a group, or a shape that is in none) are burned one at a time, all the passes of one before the next, the nearest first. Off: layer after layer, pass after pass."));
            ui.checkbox(&mut self.selection_only, tr("Selection only")).on_hover_text(tr("Only the shapes that are selected on the work area when the G-code is saved or the job is started are burned."));
        });
    }

    /// What shows or hides something and stands in the bar over the work area: the toolpaths, the preview window, the camera and its
    /// overlay.
    pub fn view_buttons(&mut self, ui: &mut egui::Ui) {
        use base_ui::widgets::window_toggle;
        // Green while the toolpaths are shown, grey otherwise.
        let on = self.preview_on;
        let (fill, ink) = if on { (egui::Color32::from_rgb(0x2e, 0xa0, 0x4f), egui::Color32::WHITE) } else { (theme::panel_dark(), theme::text_dim()) };
        let btn = egui::Button::image_and_text(crate::icons::slot(Some("route"), ink), RichText::new(tr("Toolpaths")).color(ink)).fill(fill);
        if ui.add(btn).on_hover_text(tr("Show the toolpaths on the work area")).clicked() {
            self.preview_on = !self.preview_on;
        }
        base_ui::editor::dims_button(ui, &mut self.ed);
        if window_toggle(ui, &tr("Preview…"), &tr("Open the preview window"), self.show_preview, true) {
            self.toggle_preview_window(ui.ctx());
        }
        if self.doc.device.stream_url().is_some() && window_toggle(ui, &tr("Camera view"), &tr("Show the live camera picture of this machine"), self.show_stream, true) {
            self.toggle_camera_view(ui.ctx());
        }
        let (overlay_on, can_overlay) = self.overlay_state();
        if window_toggle(ui, &tr("Overlay"), &tr("Show or hide the camera overlay on the work area"), overlay_on, can_overlay) {
            self.toggle_overlay_button();
        }
    }

    /// What of the device belongs to framing and to where a job starts: they were in the Device tab. (The step and the speed
    /// of a jog are the panel's own Move and Speed.)
    fn control_options(&mut self, ui: &mut egui::Ui) {
        let running = self.job_running();
        ui.add_space(4.0);
        ui.separator();
        ui.add_space(4.0);
        ui.add_enabled_ui(!running, |ui| {
            egui::Grid::new("start_opts").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
                ui.label(tr("Start from"));
                let start = &mut self.doc.device.start_from;
                egui::ComboBox::from_id_salt("start_from").width(150.0).truncate().selected_text(tr(start.label())).show_ui(ui, |ui| {
                    for m in lc_core::StartFrom::ALL {
                        ui.selectable_value(start, m, tr(m.label()));
                    }
                })
                .response
                .on_hover_text(tr("Home: the design is burned where it lies on the work area, counted from the machine's zero. Current position: the top-left corner of the design is put where the laser head stands now (jobs, frames and the dry run), and the job ends there. Exported files always count from the machine's zero."));
                ui.end_row();
                ui.label(tr("Frame power"));
                ui.add(egui::DragValue::new(&mut self.doc.device.heads[0].frame_power).range(0.0..=10.0).unit(" %")).on_hover_text(tr("0 % keeps the laser off while framing; 1–2 % shows a dim dot on diode lasers"));
                ui.end_row();
            });
        });
        let mut live = self.doc.device.live_position;
        if ui.add_enabled(self.connected, egui::Checkbox::new(&mut live, tr("Live laser Position"))).on_hover_text(tr("Shows the position of the laser head as a dot on the work area. Switched on while the machine stands still, it homes first; during a job or a frame it only shows the position, refreshed every second. Needs a connected device.")).changed() {
            self.set_live_position(live);
        }
        self.sync_profile();
    }

    /// What a laser has beyond the shared panel: the focus beam, the homing of one axis, the macros of the device and the
    /// pointer of a red-dot laser.
    fn control_extras(&mut self, ui: &mut egui::Ui) {
        let running = self.job_running();
        ui.add_space(4.0);
        self.focus_button(ui, true);
        if self.connected && self.single_axis_homing {
            // Only when the firmware reported it was built with `$HX` / `$HY`.
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.add_enabled_ui(!running, |ui| {
                    for axis in ["X", "Y"] {
                        if ui.small_button(crate::i18n::trf("Home {}", &[&axis])).on_hover_text(crate::i18n::trf("Homes the {} axis only ($H{})", &[&axis, &axis])).clicked() {
                            self.run_action(Action::Lines(vec![format!("$H{axis}")]));
                        }
                    }
                });
            });
        }
        if !self.doc.device.macros.is_empty() {
            ui.add_space(4.0);
            ui.separator();
            ui.label(RichText::new(tr("Macros")).strong());
            ui.horizontal_wrapped(|ui| {
                for m in self.doc.device.macros.clone() {
                    if ui.add_enabled(self.connected && !running, egui::Button::new(&m.name)).on_hover_text(tr("Runs this macro on the machine")).clicked() {
                        self.request_macro(&m.name);
                    }
                }
            });
        }
        if self.doc.device.head(0).has_pointer_offset() {
            ui.add_space(4.0);
            ui.separator();
            ui.checkbox(&mut self.pointer_align, tr("Align to the pointer")).on_hover_text(tr("This session only: the frame and the dry run move back by the offset of the red pointer dot, so the dot lands where the beam would. Jobs and jogging are never moved."));
            if ui.add_enabled(self.connected && !running, egui::Button::new(tr("Dry run with the pointer"))).on_hover_text(tr("Runs the path of the job shifted by the pointer offset with the laser off, to see where it would go.")).clicked() {
                self.pointer_dry_run();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::SideTab;
    use egui_kittest::kittest::{NodeT, Queryable};
    use egui_kittest::Harness;

    fn harness(connected: bool, has_z: bool) -> Harness<'static, Option<App>> {
        let mut h = Harness::builder().with_accessibility_check(false).with_size([420.0, 900.0]).build_ui_state(
            |ui, state: &mut Option<App>| {
                let a = state.get_or_insert_with(|| App::build(ui.ctx(), None, false));
                egui::CentralPanel::default().show(ui, |ui| a.control_panel(ui));
            },
            None,
        );
        h.run_steps(2);
        let a = h.state_mut().as_mut().unwrap();
        a.connected = connected;
        a.doc.device.axes.has_z = has_z;
        h.run_steps(2);
        h
    }

    #[test]
    fn the_control_tab_is_listed_even_in_a_tab_order_saved_before_it_existed() {
        let tabs = base_ui::side_tabs::SideTabs::new(&SideTab::IDS, "properties,layers,device,console,clipart,description", false);
        assert!(tabs.order().contains(&"control"), "{:?}", tabs.order());
        assert_eq!(SideTab::from_id("control"), Some(SideTab::Control));
    }

    #[test]
    fn the_panel_shows_positions_but_no_zeroing_no_spindle_and_no_probe() {
        let h = harness(true, true);
        assert!(h.query_by_label("Home").is_some() && h.query_by_label("Unlock").is_some());
        assert!(h.query_by_label("Pause").is_some() && h.query_by_label("Resume").is_some());
        assert!(h.query_by_label("STOP").is_some());
        assert!(h.query_by_label("Position").is_some());
        for hidden in ["Zero all", "Zero X and Y", "Go to X0 Y0", "Coordinates", "Spindle", "Probe"] {
            assert!(h.query_by_label(hidden).is_none(), "{hidden} must not be there");
        }
        assert!(h.query_all_by_label("Z").count() > 0, "a machine with a Z axis has the Z rows");
    }

    #[test]
    fn resume_is_live_only_while_the_job_is_held() {
        let mut h = harness(true, true);
        for (state, held) in [("Run", false), ("Idle", false), ("Hold:0", true)] {
            let a = h.state_mut().as_mut().unwrap();
            a.progress = (10, 100);
            a.machine.0 = state.to_string();
            h.run_steps(2);
            assert_eq!(!h.get_by_label("Resume").accesskit_node().is_disabled(), held, "{state}");
            assert!(!h.get_by_label("Pause").accesskit_node().is_disabled());
        }
    }

    #[test]
    fn a_laser_without_a_z_axis_has_no_z_buttons() {
        let h = harness(true, false);
        assert_eq!(h.query_all_by_label("Z").count(), 0, "no Z rows: the position, the step, the speed");
    }

    #[test]
    fn the_step_and_the_speed_are_the_ones_of_the_device_in_both_places() {
        let mut h = harness(true, true);
        h.state_mut().as_mut().unwrap().doc.device.jog_step = 2.0;
        h.run_steps(3);
        assert_eq!(h.state().as_ref().unwrap().ctl.xy_text, "2", "the panel starts from the device's step");
        // Typed in the panel: the device follows.
        h.state_mut().as_mut().unwrap().ctl.xy_text = "5".into();
        h.run_steps(3);
        assert_eq!(h.state().as_ref().unwrap().doc.device.jog_step, 5.0);
        // Changed in the Device tab: the panel follows.
        h.state_mut().as_mut().unwrap().doc.device.jog_step = 0.5;
        h.run_steps(3);
        assert_eq!(h.state().as_ref().unwrap().ctl.xy_text, "0.5");
    }

    #[test]
    fn a_jog_from_the_panel_is_limited_like_every_other_jog() {
        let mut a = App::build(&egui::Context::default(), None, false);
        a.connected = true;
        a.machine = ("Idle".into(), 0.0, 0.0);
        // A move of ten metres is cut down to the work area, and the feed that is asked for is the one that is sent.
        let Some(lc_core::controller::Action::Lines(l)) = a.jog_action_at(10_000.0, 0.0, 1000.0) else { panic!("a move was expected") };
        let line = l.join(" ");
        assert!(line.contains("F1000"), "{line}");
        let x: f64 = line.split_whitespace().find_map(|w| w.strip_prefix('X')).and_then(|v| v.parse().ok()).expect("an X word");
        assert!(x.abs() <= a.doc.device.area.bed_w + 1e-6, "{line}");
    }

    #[test]
    fn an_older_grbl_is_jogged_unlocked_and_homed_the_way_it_understands() {
        use lc_core::controller::Action;
        let mut a = App::build(&egui::Context::default(), None, false);
        a.connected = true;
        a.machine = ("Idle".into(), 50.0, 50.0);
        let jog = |a: &mut App| match a.jog_action_at(5.0, 0.0, 1000.0) {
            Some(Action::Lines(l)) => l.join(" | "),
            _ => panic!("a move was expected"),
        };
        assert!(jog(&mut a).starts_with("$J=G91"), "1.1 and newer jog with $J=");
        a.doc.device.connection.grbl_version = lc_core::GrblVersion::Grbl09;
        let line = jog(&mut a);
        assert!(!line.contains("$J") && line.contains("G91 G21") && line.contains("G1 X5") && line.ends_with("G90"), "{line}");
        assert!(matches!(a.doc.device.link_controller().cancel_jog(), Action::None), "the move of a GRBL before 1.1 cannot be cancelled");
        assert_eq!(a.doc.device.link_controller(), lc_core::Controller::GrblOld);
        // Marlin has no GRBL version: it is not touched by the choice.
        a.doc.device.controller = lc_core::Controller::Marlin;
        assert_eq!(a.doc.device.link_controller(), lc_core::Controller::Marlin);
    }

    #[test]
    fn the_head_position_comes_from_the_report() {
        let mut p = Where::default();
        let r = lc_core::grbl_status::parse("<Idle|MPos:10.000,20.000,0.000|WCO:2.000,3.000,0.000|Pn:P>").expect("a report");
        p.take(&r);
        assert_eq!(p.mpos, Some([10.0, 20.0, 0.0]));
        assert_eq!(p.wpos, Some([8.0, 17.0, 0.0]));
        assert_eq!(p.pins, "P");
        p.forget();
        assert!(p.mpos.is_none());
    }

    #[test]
    fn stop_is_live_only_while_the_machine_works_and_the_options_of_the_device_are_here() {
        let mut h = harness(true, true);
        assert!(h.get_by_label("STOP").accesskit_node().is_disabled(), "nothing is running");
        h.state_mut().as_mut().unwrap().machine = ("Run".into(), 10.0, 10.0);
        h.run_steps(3);
        assert!(!h.get_by_label("STOP").accesskit_node().is_disabled(), "the machine is at work");
        // The options that were in the Device tab: where a job starts, the power of the frame, the live position.
        for w in ["Start from", "Frame power", "Live laser Position", "One element at a time", "Selection only"] {
            assert!(h.query_by_label(w).is_some(), "{w} is in the Control tab");
        }
        // The step and the speed are the panel's own, in the order Move, jog buttons, Speed.
        let y = |h: &Harness<'static, Option<App>>, l: &str| h.get_by_label(l).rect().top();
        assert!(y(&h, "Position") < y(&h, "Move") && y(&h, "Move") < y(&h, "Speed"));
    }

    #[test]
    fn the_bar_keeps_the_views_and_save_g_code_and_the_job_buttons_are_in_the_control_tab() {
        let mut h = Harness::builder().with_accessibility_check(false).with_size([1280.0, 1000.0]).build_ui_state(
            |ui, state: &mut Option<App>| {
                let a = state.get_or_insert_with(|| App::build(ui.ctx(), None, false));
                a.draw(ui);
            },
            None,
        );
        h.run_steps(2);
        {
            let a = h.state_mut().as_mut().unwrap();
            a.profiles = vec![lc_core::Device::default()];
            a.cfg = None;
            assert!(a.enter_editor(0));
            a.side_tab = SideTab::Properties;
        }
        h.run_steps(4);
        assert!(h.query_by_label("Save G-code").is_some());
        // The views are in the bar, whatever tab is shown; the buttons of the job are only in the Control tab.
        for view in ["Toolpaths", "Preview…", "Overlay"] {
            assert!(h.query_by_label(view).is_some(), "{view} stays in the bar");
        }
        for gone in ["Outline", "Outline frame", "Frame", "START", "Start", "TEST RUN"] {
            assert!(h.query_by_label(gone).is_none(), "{gone} is only in the Control tab");
        }
        h.state_mut().as_mut().unwrap().side_tab = SideTab::Control;
        h.run_steps(4);
        for view in ["Toolpaths", "Preview…", "Overlay"] {
            assert_eq!(h.query_all_by_label(view).count(), 1, "{view} is in the bar only");
        }
        let y = |h: &Harness<'static, Option<App>>, l: &str| h.get_by_label(l).rect().top();
        // TEST (blue) beside START, on its right.
        assert_eq!(y(&h, "START"), y(&h, "TEST RUN"));
        assert!(h.get_by_label("START").rect().right() < h.get_by_label("TEST RUN").rect().left());
        assert_eq!(y(&h, "Outline"), y(&h, "Outline frame"), "a row of two");
        assert!(h.get_by_label("Outline").rect().left() < h.get_by_label("Outline frame").rect().left(), "Outline is on the left");
        assert!(y(&h, "STOP") < y(&h, "Outline") && y(&h, "Outline frame") < y(&h, "Position"), "under START and STOP, like in the other programs");
    }

    #[test]
    fn a_layer_preset_is_put_on_the_active_layer_through_the_window_and_can_be_undone() {
        let mut h = Harness::builder().with_accessibility_check(false).with_size([1280.0, 1000.0]).build_ui_state(
            |ui, state: &mut Option<App>| {
                let a = state.get_or_insert_with(|| App::build(ui.ctx(), None, false));
                a.draw(ui);
            },
            None,
        );
        h.run_steps(2);
        {
            let a = h.state_mut().as_mut().unwrap();
            a.profiles = vec![lc_core::Device::default()];
            a.cfg = None;
            assert!(a.enter_editor(0));
            a.side_tab = SideTab::Layers;
            a.ed.active_layer = 1;
            // The list has no file, so the test does not touch the presets of whoever runs it.
            let mut lib = base_ui::layer_presets_ui::Library::from_path(None, &crate::layer_presets::valid);
            let mut cut = lc_core::Layer::new(5);
            (cut.speed, cut.power, cut.passes) = (123.0, 45.0, 3);
            assert!(lib.put("Plywood cut", cut));
            a.presets = Some(lib);
        }
        h.run_steps(4);
        h.get_by_label("Load preset").click();
        h.run_steps(4);
        let name = h.state().as_ref().unwrap().doc.layers[1].name.clone();
        let undo = h.state().as_ref().unwrap().undo.len();
        h.get_by_label("Plywood cut").click();
        h.run_steps(4);
        let a = h.state_mut().as_mut().unwrap();
        let l = &a.doc.layers[1];
        assert_eq!((l.speed, l.power, l.passes), (123.0, 45.0, 3), "the settings of the preset");
        assert_eq!(l.name, name, "the layer keeps its name");
        assert_eq!(a.undo.len(), undo + 1, "one step of undo");
        a.do_undo();
        assert_ne!(a.doc.layers[1].speed, 123.0, "undo brings the settings back");
    }

    #[test]
    fn the_undo_key_goes_to_the_photo_editor_while_it_is_open() {
        let mut h = Harness::builder().with_accessibility_check(false).with_size([1280.0, 1000.0]).build_ui_state(
            |ui, state: &mut Option<App>| {
                let a = state.get_or_insert_with(|| App::build(ui.ctx(), None, false));
                a.draw(ui);
            },
            None,
        );
        h.run_steps(2);
        {
            let a = h.state_mut().as_mut().unwrap();
            a.profiles = vec![lc_core::Device::default()];
            a.cfg = None;
            assert!(a.enter_editor(0));
            let im = lc_core::ImageData { name: "p".into(), px_w: 40, px_h: 40, gray: vec![255; 1600], w: 10.0, h: 10.0, invert: false };
            a.checkpoint();
            let id = a.doc.add(0, lc_core::Kind::Image(im), lc_core::Xf::IDENTITY);
            a.ed.sel = vec![id];
            base_ui::editor::photo_edit::open(a);
            let d = a.ed.photo_dlg.as_mut().unwrap();
            let b = base_ui::editor::photo_edit::Brush { size: 6.0, hardness: 1.0, opacity: 1.0 };
            d.canvas.begin(20.0, 20.0, base_ui::editor::photo_edit::Paint::Shade(0), b);
            d.canvas.end();
        }
        h.run_steps(3);
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
        h.run_steps(3);
        let a = h.state().as_ref().unwrap();
        let d = a.ed.photo_dlg.as_ref().expect("the editor stays open");
        assert!(!d.canvas.changed(), "the stroke was undone");
        assert_eq!(a.doc.scene.shapes.len(), 1, "the drawing keeps its picture");
    }

    #[test]
    fn the_negative_of_a_picture_is_set_in_properties_through_the_window() {
        let mut h = Harness::builder().with_accessibility_check(false).with_size([1280.0, 1000.0]).build_ui_state(
            |ui, state: &mut Option<App>| {
                let a = state.get_or_insert_with(|| App::build(ui.ctx(), None, false));
                a.draw(ui);
            },
            None,
        );
        h.run_steps(2);
        let id = {
            let a = h.state_mut().as_mut().unwrap();
            a.profiles = vec![lc_core::Device::default()];
            a.cfg = None;
            assert!(a.enter_editor(0));
            a.side_tab = SideTab::Properties;
            let im = lc_core::ImageData { name: "p".into(), px_w: 2, px_h: 2, gray: vec![0; 4], w: 10.0, h: 10.0, invert: false };
            let id = a.doc.add(0, lc_core::Kind::Image(im), lc_core::Xf::IDENTITY);
            a.ed.sel = vec![id];
            id
        };
        h.run_steps(4);
        // A picture that becomes selected shows the tab of its styles; the properties are a click away.
        assert_eq!(h.state().as_ref().unwrap().side_tab, SideTab::PictureStyles);
        h.state_mut().as_mut().unwrap().side_tab = SideTab::Properties;
        h.run_steps(4);
        assert_eq!(h.query_all_by_label("Negative image").count(), 1, "one option, the shared one");
        h.get_by_label("Negative image").click();
        h.run_steps(4);
        let a = h.state().as_ref().unwrap();
        assert!(matches!(a.doc.scene.shape(id).map(|s| &s.kind), Some(lc_core::Kind::Image(m)) if m.invert));
    }

    #[test]
    fn the_device_tab_no_longer_holds_those_options() {
        let mut h = Harness::builder().with_accessibility_check(false).with_size([420.0, 1400.0]).build_ui_state(
            |ui, state: &mut Option<App>| {
                let a = state.get_or_insert_with(|| App::build(ui.ctx(), None, false));
                egui::CentralPanel::default().show(ui, |ui| a.device_tab(ui));
            },
            None,
        );
        h.run_steps(3);
        for w in ["Start from", "Frame power", "Jog step", "Jog feed", "Live laser Position"] {
            assert!(h.query_by_label(w).is_none(), "{w} moved to the Control tab");
        }
    }
}

#[cfg(test)]
mod frame_tests {
    use crate::app::App;
    use lc_core::{Kind, Xf};

    /// What lies wholly beside the work area is not burned: neither frame goes round it, and it does not stop them (nor the export).
    #[test]
    fn the_frames_leave_out_what_lies_beside_the_work_area() {
        let mut a = App::build(&eframe::egui::Context::default(), None, false);
        a.connected = true;
        let (w, _) = a.doc.device.work_size();
        a.doc.add(0, Kind::Rect { w: 10.0, h: 10.0 }, Xf::translate(20.0, 20.0));
        a.doc.add(0, Kind::Rect { w: 10.0, h: 10.0 }, Xf::translate(80.0, 80.0));
        a.doc.add(0, Kind::Rect { w: 10.0, h: 10.0 }, Xf::translate(w + 50.0, 20.0));
        let off = a.doc.scene.shapes[2].id;
        a.touch();
        for all_selected in [false, true] {
            if all_selected {
                a.ed.sel = a.doc.scene.shapes.iter().map(|s| s.id).collect();
            }
            for outline in [false, true] {
                (a.frame_bounds, a.frame_path) = (None, None);
                a.frame_with(outline);
                assert!(a.check_dlg.is_none());
                let b = a.frame_bounds.expect("framed");
                assert!((b.min.x - 20.0).abs() < 1e-9 && (b.max.x - 90.0).abs() < 1e-9, "{b:?}");
                assert_eq!(a.frame_path.as_ref().map(|p| p.len()), outline.then_some(6));
            }
        }
        assert!(a.guard(crate::check_ui::Pending::ExportGcode, None), "the file does not hold it");
        // Only what lies beside is selected: nothing is framed, and the reason is told.
        a.ed.sel = vec![off];
        a.frame_bounds = None;
        a.frame();
        assert!(a.frame_bounds.is_none() && a.check_dlg.is_none());
        assert_eq!(base_ui::area_note::shown().map(|o| o.count), Some(1));
        base_ui::area_note::tell(0, 0, false);
    }

    #[test]
    fn the_frame_follows_the_outline_of_all_shapes_when_asked() {
        let mut a = App::build(&eframe::egui::Context::default(), None, false);
        a.connected = true;
        a.doc.add(0, Kind::Rect { w: 10.0, h: 10.0 }, Xf::translate(20.0, 20.0));
        a.doc.add(0, Kind::Rect { w: 10.0, h: 10.0 }, Xf::translate(80.0, 80.0));
        a.touch();
        a.frame();
        assert!(a.frame_bounds.is_some() && a.frame_path.is_none(), "the box, as before");
        a.frame_with(true);
        let path = a.frame_path.clone().expect("an outline");
        assert_eq!(path.len(), 6, "{path:?}: two squares on a diagonal wrap into a hexagon");
        // It lies inside the box that the other frame traces.
        let b = a.frame_bounds.unwrap();
        assert!(path.iter().all(|p| p.x >= b.min.x - 1e-9 && p.x <= b.max.x + 1e-9 && p.y >= b.min.y - 1e-9 && p.y <= b.max.y + 1e-9));
    }
}

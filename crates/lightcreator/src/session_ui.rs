//! Saving as the user sees it: a short "file saved" message, automatic saving, the question asked when the
//! program is closed with unsaved work, and the program options window that sets the auto-save interval.
use crate::app::App;
use crate::i18n::tr;
use base_ui::save_bg::{Kind, Saved};
use eframe::egui::{self, Color32, RichText};
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// How long the "file saved" message stays on screen.
const TOAST_SECS: u64 = 5;

/// The file for work that has not been saved under a name yet: the same one on every run, so the start screen can offer
/// to recover it after a crash (`lc_core::autosave`).
pub fn temp_autosave_path(base: &std::path::Path, slot: usize) -> PathBuf {
    lc_core::autosave::slot_path(base, "lightcreator", slot)
}

impl App {
    /// There is work that is neither saved by hand nor written by the auto-save.
    pub fn is_dirty(&self) -> bool {
        self.revision != self.saved_revision && (!self.doc.scene.shapes.is_empty() || self.path.is_some())
    }

    /// The document now matches the file on disk: forget the temporary copy.
    pub fn mark_saved(&mut self) {
        self.saved_revision = self.revision;
        self.autosaved_revision = self.revision;
        lc_core::autosave::clear_slot(&self.data_base, "lightcreator", self.slot);
        let slot = self.slot;
        self.recovery.retain(|f| f.slot != slot);
    }

    /// Show `text` for a few seconds.
    pub fn toast(&mut self, text: String) {
        self.toast = Some((text, Instant::now() + Duration::from_secs(TOAST_SECS)));
    }

    /// Save the shown project in the background (`base_ui::save_bg`): to its own file when it has one, otherwise (the automatic
    /// saving) to the temporary file. Returns where; `save_done` takes the result.
    pub fn save_behind(&mut self, by_hand: bool) -> PathBuf {
        self.overlay_sync_to_doc();
        let (target, kind) = match &self.path {
            Some(p) if by_hand => (p.clone(), Kind::ByHand),
            Some(p) => (p.clone(), Kind::Auto),
            None => (temp_autosave_path(&self.data_base, self.slot), Kind::Recovery),
        };
        if kind != Kind::Recovery {
            // Who saves it, and when: kept with the project for the next save too (an automatic one is joined with the edit before it).
            base_ui::authorship_ui::stamp(&mut self.doc.others.authorship, "LightCreator", crate::app::APP_VERSION, kind == Kind::Auto);
        }
        let (seal, doc) = (self.lock.sealer(), self.doc.clone());
        self.saver.start(self.slot, self.revision, &target, kind, move || seal(doc.to_json()));
        target
    }

    /// Write the document now, by the automatic saving, and wait for it. Returns where, when it went well.
    pub fn autosave_now(&mut self) -> Option<PathBuf> {
        let target = self.save_behind(false);
        self.settle_saves();
        self.last_autosave = Instant::now();
        (self.autosaved_revision == self.revision).then_some(target)
    }

    /// A saving in the background is done. Nothing is said when it went well; a failure is shown by the saver, and the project
    /// stays unsaved.
    fn save_done(&mut self, s: Saved) {
        let ok = s.result.is_ok();
        if s.slot != self.slot {
            let Some(w) = self.tabs_state.parked.iter_mut().flatten().find(|w| w.slot == s.slot) else { return };
            w.autosaved_clean = ok;
            w.clean |= ok && s.kind != Kind::Recovery;
            return;
        }
        if !ok || s.kind != Kind::Recovery && self.path.as_ref() != Some(&s.path) {
            return;
        }
        // What was changed while it was written is not in the file.
        self.autosaved_revision = s.rev;
        if s.kind != Kind::Recovery {
            self.saved_revision = s.rev;
        }
        if s.kind == Kind::ByHand {
            lc_core::autosave::clear_slot(&self.data_base, "lightcreator", s.slot);
            self.recovery.retain(|f| f.slot != s.slot);
        }
    }

    /// Wait for what is being saved, before anything that has to know whether the project is saved.
    pub fn settle_saves(&mut self) {
        for s in self.saver.finish() {
            self.save_done(s);
        }
    }

    /// Open the recovery file of `slot` (unlocked already when it is protected) as unsaved work in a tab.
    pub(crate) fn recover_one(&mut self, path: std::path::PathBuf, slot: usize) {
        let recent = self.recent.clone();
        // The own unsaved work: no question about the program that created the project.
        self.other_program.pass(&path);
        if self.screen == crate::app::Screen::Start {
            self.start_project(|app| app.open_path(path));
        } else {
            self.open_path(path);
        }
        if self.screen == crate::app::Screen::Editor {
            if self.slot != slot {
                lc_core::autosave::clear_slot(&self.data_base, "lightcreator", self.slot);
                self.slot = slot;
            }
            self.path = None;
            self.recent = recent;
            self.touch();
            self.autosave_now();
            if !self.lock.locked() {
                self.status = tr("Recovered the project that was not saved").to_string();
            }
        }
    }

    /// Close the program, after asking when there is unsaved work.
    pub fn request_close(&mut self, ctx: &egui::Context) {
        self.settle_saves();
        if self.any_dirty() && !self.allow_close {
            self.show_close_dlg = true;
        } else {
            self.allow_close = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    /// The saving in the background, the auto-save, and the program asked to close: `true` when it stays for the question about
    /// unsaved work. Nothing is shown here.
    pub(crate) fn save_tick(&mut self, ctx: &egui::Context) -> bool {
        for s in self.saver.poll(ctx) {
            self.save_done(s);
        }
        // The window's own close button or the system asks to close.
        let asked = ctx.input(|i| i.viewport().close_requested());
        if asked {
            self.settle_saves();
        }
        let ask = asked && self.any_dirty() && !self.allow_close;
        if ask {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.show_close_dlg = true;
        }
        // Auto-save: the shown tab (not while a mouse button is held: a copy of a big project would stop the object that is being
        // dragged), and the ones that are not shown.
        let shown_due = self.is_dirty() && self.revision != self.autosaved_revision && !self.saver.saving(self.slot) && !ctx.input(|i| i.pointer.any_down());
        if self.autosave_opts.on && (shown_due || self.parked_need_autosave()) {
            let every = self.autosave_opts.every();
            if self.last_autosave.elapsed() >= every {
                if shown_due {
                    self.save_behind(false);
                }
                self.autosave_parked();
                self.last_autosave = Instant::now();
            }
            ctx.request_repaint_after(Duration::from_secs(1));
        }
        ask
    }

    /// Called every frame: auto-save, the close question, the saved message and the options window.
    pub fn session_tick(&mut self, ctx: &egui::Context) {
        self.save_tick(ctx);
        self.saver.window(ctx);
        self.update_tick(ctx);
        self.api_tick(ctx);
        self.material_tick();
        self.toast_ui(ctx);
        self.close_dialog(ctx);
        self.confirm_dialog(ctx);
        self.options_window(ctx);
        // Objects beside the work area: told when the preview or the G-code opens, asked about before a job starts.
        if let Some(from) = base_ui::area_note::show(ctx, &mut self.ed.outside_quiet) {
            if self.can_start() {
                self.send_job_go(from);
            }
        }
        if self.show_project_info {
            let info = base_ui::authorship_ui::Info { path: self.path.as_deref(), authorship: &self.doc.others.authorship };
            base_ui::authorship_ui::window(ctx, &mut self.show_project_info, &info);
        }
    }

    fn toast_ui(&mut self, ctx: &egui::Context) {
        let Some((text, until)) = &self.toast else { return };
        let left = until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            self.toast = None;
            return;
        }
        ctx.request_repaint_after(left);
        egui::Area::new(egui::Id::unique("saved_toast")).order(egui::Order::Tooltip).anchor(egui::Align2::CENTER_BOTTOM, [0.0, -48.0]).show(ctx, |ui| {
            egui::Frame::popup(ui.style()).fill(crate::window_ui::SAVE_GREEN).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.add(crate::icons::slot(Some("check"), Color32::WHITE));
                    ui.label(RichText::new(text.as_str()).color(Color32::WHITE).strong());
                });
            });
        });
    }

    /// The questions about unsaved work: when the program is closed, tab by tab (`doc_tabs::quit_tick`), and when one tab is.
    fn close_dialog(&mut self, ctx: &egui::Context) {
        if self.ask_quit {
            match base_ui::doc_tabs::ask_quit(ctx, crate::window_ui::SAVE_GREEN) {
                Some(true) => {
                    self.ask_quit = false;
                    self.close_program = true;
                }
                Some(false) => {
                    self.ask_quit = false;
                    self.screen = crate::app::Screen::Start;
                }
                None => {}
            }
        }
        if self.close_program {
            self.close_program = false;
            self.allow_close = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        if self.show_close_dlg {
            match base_ui::doc_tabs::quit_tick(self, ctx, crate::window_ui::SAVE_GREEN) {
                base_ui::doc_tabs::Quit::Done => {
                    self.show_close_dlg = false;
                    self.allow_close = true;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                base_ui::doc_tabs::Quit::Stopped => self.show_close_dlg = false,
                base_ui::doc_tabs::Quit::Asking => {}
            }
        }
        self.close_tab_question(ctx);
    }

    fn options_window(&mut self, ctx: &egui::Context) {
        // Also while closed: the window forgets what it kept from when it opened.
        let mut open = self.show_options;
        // Cancel gives back the options as they were when the window opened.
        let now = (self.check_updates, self.autosave_opts, self.ed.grid_prefs.units, self.ed.grid_prefs.render_quality, self.ed.grid_prefs.setup_on_new, self.ed.grid_prefs.other_program_note);
        let end = base_ui::options_ui::window(ctx, "w_session_ui_1", [460.0, 520.0], &mut open, now, |ui| {
            use base_ui::widgets::{options_grid, options_line};
            options_grid(ui, "program_options_updates", |ui| {
                ui.label(tr("Updates"));
                ui.checkbox(&mut self.check_updates, tr("Look for a newer version when the program starts"));
                ui.end_row();
            });
            options_line(ui);
            options_grid(ui, "program_options_autosave", |ui| base_ui::autosave_ui::options_rows(ui, &mut self.autosave_opts));
            options_line(ui);
            options_grid(ui, "program_options", |ui| {
                base_ui::units_ui::display_units_row(ui, &mut self.ed.grid_prefs.units);
                base_ui::view3d::quality_row(ui, &mut self.ed.grid_prefs.render_quality);
                base_ui::project_setup::options_row(ui, &mut self.ed.grid_prefs.setup_on_new);
                base_ui::other_program::options_row(ui, &mut self.ed.grid_prefs.other_program_note);
            });
            options_line(ui);
            options_grid(ui, "program_options_web", |ui| {
                self.api_options_ui(ui);
                ui.end_row();
            });
            base_ui::authorship_ui::options_section(ui);
            // The typeface and size of the G-code tab, the same in every program.
            base_ui::gcode_text_ui::options_section(ui);
        });
        if let base_ui::options_ui::OptionsEnd::Cancelled((check_updates, autosave_opts, units, quality, setup_on_new, other_program_note)) = end {
            self.check_updates = check_updates;
            self.autosave_opts = autosave_opts;
            self.ed.grid_prefs.units = units;
            self.ed.grid_prefs.render_quality = quality;
            self.ed.grid_prefs.setup_on_new = setup_on_new;
            self.ed.grid_prefs.other_program_note = other_program_note;
        }
        self.show_options = open;
    }
}

/// What a Yes answer does.
pub enum ConfirmAct {
    EnableLaserMode,
    /// Write `$id=value` to the controller.
    WriteSetting(u32, String),
    /// Write the settings of a backup file.
    ImportSettings(Vec<(u32, String)>),
    /// `$RST=$`.
    ResetSettings,
    /// Run the macro of this name.
    RunMacro(String),
    /// Start counter number `i` of the profile again.
    ResetCounter(usize),
    RestoreBackup(std::path::PathBuf),
}

pub struct Confirm {
    pub title: String,
    pub text: String,
    pub act: ConfirmAct,
}

impl App {
    /// What a Yes answer does.
    pub fn do_confirmed(&mut self, ctx: &egui::Context, act: ConfirmAct) {
        match act {
            ConfirmAct::WriteSetting(id, v) => {
                self.link.send(crate::laser::Cmd::Line(lc_core::grbl_settings::write_line(id, &v)));
                self.fw.own_change = true;
                self.fw.reread_at = Some(std::time::Instant::now() + std::time::Duration::from_millis(600));
            }
            ConfirmAct::ImportSettings(settings) => self.fw_write_all(settings),
            ConfirmAct::ResetCounter(i) => {
                let active = self.active;
                if let Some(c) = &mut self.cfg {
                    c.draft.maintenance.reset(i);
                    // What is reset in the profile being edited is reset in the profile itself.
                    if let Some(live) = c.idx.and_then(|k| self.profiles.get_mut(k)) {
                        live.maintenance.reset(i);
                    }
                    if c.idx == Some(active) && self.screen == crate::app::Screen::Editor {
                        self.doc.device.maintenance.reset(i);
                    }
                } else {
                    // From the window of diagnostics: the device in use.
                    self.doc.device.maintenance.reset(i);
                    if let Some(p) = self.profiles.get_mut(active) {
                        p.maintenance = self.doc.device.maintenance.clone();
                    }
                }
                self.maintenance_notified.remove(&i);
            }
            ConfirmAct::RunMacro(name) => {
                self.macros_ok = true;
                self.run_macro(&name);
            }
            ConfirmAct::ResetSettings => {
                self.link.send(crate::laser::Cmd::Line("$RST=$".into()));
                self.fw.own_change = true;
                self.fw.values.clear();
                self.fw.typed.clear();
                self.fw.report.clear();
                self.fw.reread_at = Some(std::time::Instant::now() + std::time::Duration::from_millis(2500));
            }
            ConfirmAct::EnableLaserMode => {
                self.link.send(crate::laser::Cmd::Line("$32=1".into()));
                if let Some(w) = &mut self.fw_warn {
                    w.laser_mode_off = false;
                }
            }
            ConfirmAct::RestoreBackup(path) => self.restore_backup_from(ctx, &path),
        }
    }

    fn confirm_dialog(&mut self, ctx: &egui::Context) {
        let Some(c) = &self.confirm else { return };
        let mut open = true;
        let mut answer = None;
        crate::window_ui::popup(ctx, "confirm_dialog", &c.title, [420.0, 150.0], &mut open, |ui| {
            ui.label(RichText::new(c.text.as_str()).size(14.0));
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if ui.button(RichText::new(tr("Yes")).strong()).clicked() {
                    answer = Some(true);
                }
                if ui.button(tr("No")).clicked() {
                    answer = Some(false);
                }
            });
        });
        if !open {
            answer = Some(false);
        }
        let Some(yes) = answer else { return };
        let Some(c) = self.confirm.take() else { return };
        if !yes {
            return;
        }
        self.do_confirmed(ctx, c.act);
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use lc_core::{Kind, Xf};

    #[test]
    fn unsaved_work_goes_to_a_temp_file_and_closing_asks_first() {
        let ctx = egui::Context::default();
        let mut a = App::build(&ctx, None, false);
        a.data_base = std::env::temp_dir().join(format!("lc-session-test-{}", std::process::id()));
        a.screen = crate::app::Screen::Editor;
        // An empty new document is nothing to save.
        a.touch();
        assert!(!a.is_dirty());
        a.doc.add(0, Kind::Rect { w: 10.0, h: 10.0 }, Xf::IDENTITY);
        a.touch();
        assert!(a.is_dirty());
        // Auto-save of work without a name: temporary file, still counted as unsaved.
        let p = a.autosave_now().expect("written");
        assert_eq!(p, temp_autosave_path(&a.data_base, 0));
        assert!(p.is_file());
        assert!(a.is_dirty());
        // Closing asks instead of closing.
        a.request_close(&ctx);
        assert!(a.show_close_dlg && !a.allow_close);
        // A manual save forgets the temporary copy and the question.
        a.show_close_dlg = false;
        a.mark_saved();
        assert!(!a.is_dirty() && !p.exists());
        a.request_close(&ctx);
        assert!(!a.show_close_dlg && a.allow_close);
    }

    #[test]
    fn a_named_file_is_autosaved_in_place() {
        let ctx = egui::Context::default();
        let mut a = App::build(&ctx, None, false);
        let dir = std::env::temp_dir().join(format!("lc-autosave-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("work.cre");
        a.path = Some(file.clone());
        a.doc.add(0, Kind::Rect { w: 10.0, h: 10.0 }, Xf::IDENTITY);
        a.touch();
        assert!(a.is_dirty());
        assert_eq!(a.autosave_now(), Some(file.clone()));
        assert!(file.is_file());
        assert!(!a.is_dirty(), "the real file is up to date");
        a.toast("File saved: work.cre".into());
        assert!(a.toast.is_some());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// *Save* of a project that has a file goes on in the background: what is changed meanwhile stays unsaved, nothing is said when
    /// it went well, and a failure is shown and leaves the project unsaved.
    #[test]
    fn saving_to_the_file_of_the_project_goes_on_behind() {
        let dir = std::env::temp_dir().join(format!("lc-save-behind-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut a = App::build(&egui::Context::default(), None, false);
        a.data_base = dir.clone();
        a.path = Some(dir.join("a.cre"));
        a.doc.add(0, Kind::Rect { w: 10.0, h: 10.0 }, Xf::IDENTITY);
        a.touch();
        a.status.clear();
        a.save(false);
        assert!(a.is_dirty(), "not before it is written");
        a.doc.add(0, Kind::Rect { w: 20.0, h: 10.0 }, Xf::IDENTITY);
        a.touch();
        a.settle_saves();
        assert!(a.is_dirty(), "the second shape is not in the file");
        assert_eq!(lc_core::Document::from_json(&std::fs::read_to_string(dir.join("a.cre")).unwrap()).unwrap().scene.shapes.len(), 1);
        a.save(false);
        a.settle_saves();
        assert!(!a.is_dirty() && a.toast.is_none() && a.status.is_empty() && a.saver.failure().is_none());
        a.path = Some(dir.join("gone").join("a.cre"));
        a.touch();
        a.save(false);
        a.settle_saves();
        assert!(a.is_dirty() && a.saver.failure() == Some("a.cre"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_project_left_unsaved_is_offered_after_a_restart_and_recovered_without_a_name() {
        let ctx = egui::Context::default();
        let base = std::env::temp_dir().join(format!("lc-recover-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let mut a = App::build(&ctx, None, false);
        a.data_base = base.clone();
        a.screen = crate::app::Screen::Editor;
        a.doc.add(0, Kind::Rect { w: 10.0, h: 10.0 }, Xf::IDENTITY);
        a.doc.add(0, Kind::Rect { w: 20.0, h: 5.0 }, Xf::translate(30.0, 0.0));
        a.touch();
        a.autosave_now().expect("written");
        // The program starts again.
        let mut b = App::build(&ctx, None, false);
        b.data_base = base.clone();
        b.recovery = lc_core::autosave::find_all(&base, "lightcreator");
        assert_eq!(b.recovery.first().map(|f| f.shapes), Some(2));
        let recent = b.recent.clone();
        b.recovery_choice(base_ui::autosave_ui::Recovery::Recover);
        assert_eq!(b.doc.scene.shapes.len(), 2);
        assert!(b.path.is_none() && b.recent == recent && b.is_dirty(), "unsaved work, without a name");
        assert!(lc_core::autosave::find(&base, "lightcreator").is_some(), "kept until it is saved");
        // Saved: gone.
        b.mark_saved();
        assert!(lc_core::autosave::find(&base, "lightcreator").is_none());
        // Discard removes it.
        a.touch();
        a.autosave_now().expect("written");
        let mut c = App::build(&ctx, None, false);
        c.data_base = base.clone();
        c.recovery = lc_core::autosave::find_all(&base, "lightcreator");
        c.recovery_choice(base_ui::autosave_ui::Recovery::Discard);
        assert!(lc_core::autosave::find(&base, "lightcreator").is_none() && c.recovery.is_empty());
        let _ = std::fs::remove_dir_all(&base);
    }

    /// With the screen off, or the window minimised or covered, only `App::logic` is called: the work goes on there.
    #[test]
    fn the_work_goes_on_while_the_window_is_not_drawn() {
        let ctx = egui::Context::default();
        let mut a = App::build(&ctx, None, false);
        a.screen = crate::app::Screen::Editor;
        a.connected = true;
        a.progress = (1, 10);
        a.doc.add(0, lc_core::Kind::Ellipse { w: 5.0, h: 5.0 }, lc_core::Xf::translate(20.0, 20.0));
        a.touch();
        let out = base_ui::unseen::hidden_pass(&ctx, true, |c| a.unseen_tick(c));
        assert!(a.job_started.is_some(), "the machine is looked after");
        let cmds = &out.viewport_commands[&egui::ViewportId::ROOT];
        assert!(cmds.contains(&egui::ViewportCommand::CancelClose) && a.show_close_dlg, "unsaved work is not lost: {cmds:?}");
    }
}

impl App {
    /// The choice on the start screen: open the unsaved projects (each in a tab, as one without a name), or throw them away.
    pub fn recovery_choice(&mut self, choice: base_ui::autosave_ui::Recovery) {
        use base_ui::autosave_ui::Recovery;
        if self.recovery.is_empty() {
            return;
        }
        match choice {
            Recovery::Discard => {
                for f in std::mem::take(&mut self.recovery) {
                    lc_core::autosave::clear_slot(&self.data_base, "lightcreator", f.slot);
                }
            }
            Recovery::Recover => {
                let recent = self.recent.clone();
                let mut first = true;
                // The files still to be opened keep their slots reserved, so that no new tab takes one and clears it.
                while !self.recovery.is_empty() {
                    let f = self.recovery.remove(0);
                    let path = f.path.clone();
                    // A protected project waits for its password; it is recovered when it is given.
                    if let Some(text) = std::fs::read_to_string(&path).ok().filter(|t| lc_core::protect::is_sealed(t)) {
                        self.unlock.push(base_ui::protect_ui::Prompt::new(path, text, crate::app::RECOVER + f.slot as u32));
                        continue;
                    }
                    self.other_program.pass(&path);
                    if first {
                        self.start_project(|app| app.open_path(path));
                    } else {
                        self.open_path(path);
                    }
                    first = false;
                    // Still unsaved work: no name, not a recent file, and the recovery file is written again (opening a file
                    // forgets the temporary copy) and stays until the project is saved. The tab keeps its own file.
                    if self.screen == crate::app::Screen::Editor {
                        if self.slot != f.slot {
                            lc_core::autosave::clear_slot(&self.data_base, "lightcreator", self.slot);
                            self.slot = f.slot;
                        }
                        self.path = None;
                        self.recent = recent.clone();
                        self.touch();
                        self.autosave_now();
                        self.status = tr("Recovered the project that was not saved").to_string();
                    }
                }
            }
        }
    }
}

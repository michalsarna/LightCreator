//! Open drawings as tabs (the bar and the closing are in `base_ui::doc_tabs`): each tab holds a `Workspace`, the part of
//! the program that belongs to one drawing. The live fields of the program are the shown tab; the others are parked here
//! and exchanged with the live ones when a tab is picked.
use crate::app::App;
use base_ui::doc_tabs::{self, TabHost, MAX_TABS};
use base_ui::editor::DocView;
use eframe::egui;
use lc_core::Document;
use std::path::PathBuf;

/// What belongs to one drawing. `clean` and `autosaved_clean` stand for "the revision equals the saved one": the revisions
/// themselves are not kept, because the caches of the program (the preview, the materials) are keyed by the live revision,
/// which is a new number every time a tab is shown.
pub struct Workspace {
    /// Its password protection.
    pub lock: base_ui::protect_ui::DocLock,
    pub doc: Document,
    pub undo: Vec<Document>,
    pub redo: Vec<Document>,
    pub path: Option<PathBuf>,
    pub clean: bool,
    pub autosaved_clean: bool,
    pub view: DocView,
    /// The number of the recovery file of this tab.
    pub slot: usize,
}

impl Workspace {
    fn empty(doc: Document, slot: usize) -> Workspace {
        Workspace { lock: Default::default(), doc, undo: vec![], redo: vec![], path: None, clean: true, autosaved_clean: true, view: DocView::default(), slot }
    }

    /// Unsaved work, as `App::is_dirty` says it for the shown tab.
    pub fn dirty(&self) -> bool {
        !self.clean && (!self.doc.scene.shapes.is_empty() || self.path.is_some())
    }
}

/// The parked tabs: `parked[i]` is the tab `i`, `None` for the shown one.
#[derive(Default)]
pub struct Tabs {
    pub parked: Vec<Option<Workspace>>,
    pub active: usize,
    /// The shown tab is being closed by its cross: the question is on the screen.
    pub closing: bool,
}

impl App {
    /// The shown tab with the parked ones: a swap of every field that belongs to a drawing. The pattern has no `..`, so a
    /// field added to `Workspace` has to be handled here.
    fn swap_ws(&mut self, w: &mut Workspace) {
        // The overlay of the drawing that is put away goes into it; the one of the drawing that comes is shown by the next frame.
        self.overlay_sync_to_doc();
        self.overlay_reload = true;
        let Workspace { lock, doc, undo, redo, path, clean, autosaved_clean, view, slot } = w;
        std::mem::swap(&mut self.lock, lock);
        self.ed.locked = self.lock.locked();
        std::mem::swap(&mut self.doc, doc);
        std::mem::swap(&mut self.undo, undo);
        std::mem::swap(&mut self.redo, redo);
        std::mem::swap(&mut self.path, path);
        std::mem::swap(&mut self.slot, slot);
        self.ed.swap_doc_view(view);
        // The revisions: a new live number (so nothing cached for another tab is taken for this one), and the saved ones
        // either equal to it or not.
        let was_clean = self.revision == self.saved_revision;
        let was_autosaved_clean = self.revision == self.autosaved_revision;
        self.revision += 1;
        self.saved_revision = if *clean { self.revision } else { self.revision.wrapping_sub(1) };
        self.autosaved_revision = if *autosaved_clean { self.revision } else { self.revision.wrapping_sub(1) };
        *clean = was_clean;
        *autosaved_clean = was_autosaved_clean;
        // Whatever refers to the drawing that was shown.
        self.preview = None;
        self.frame_bounds = None;
        self.frame_path = None;
        self.layer_dlg = None;
        self.mat_edit = None;
        self.check_dlg = None;
        self.gcode_view = None;
        // The device is the profile, edited in the Device tab: every tab uses the profile as it is now.
        if let Some(p) = self.profiles.get(self.active) {
            self.doc.device = p.clone();
        }
    }

    pub fn tab_count(&self) -> usize {
        self.tabs_state.parked.len().max(1)
    }

    fn ensure_tabs(&mut self) {
        if self.tabs_state.parked.is_empty() {
            self.tabs_state.parked.push(None);
        }
    }

    /// The slots in use.
    fn used_slots(&self) -> Vec<usize> {
        let mut v: Vec<usize> = self.tabs_state.parked.iter().flatten().map(|w| w.slot).collect();
        v.push(self.slot);
        v.extend(self.recovery.iter().map(|f| f.slot));
        v
    }

    /// A new, empty tab, shown now. False (with a message) when ten tabs are open.
    pub fn new_tab(&mut self) -> bool {
        if !self.make_room() {
            return false;
        }
        self.new_doc();
        true
    }

    /// New from the start screen: a blank tab is used as it is, otherwise (the start screen was reached with drawings open,
    /// by Switch device) a tab is added, so nothing that is open is replaced.
    pub fn new_tab_from_start(&mut self) -> bool {
        self.settle_saves();
        if self.shown_tab_is_blank() {
            self.new_doc();
            true
        } else {
            self.new_tab()
        }
    }

    /// Park the shown tab and show a fresh one (not yet initialised: the caller fills it). False when there is no room.
    fn make_room(&mut self) -> bool {
        self.settle_saves();
        self.ensure_tabs();
        if self.tabs_state.parked.len() >= MAX_TABS {
            self.status = doc_tabs::limit_message();
            return false;
        }
        let slot = doc_tabs::free_slot(&self.used_slots());
        let mut w = Workspace::empty(Document { device: self.doc.device.clone(), ..Document::default() }, slot);
        self.swap_ws(&mut w);
        let at = self.tabs_state.active;
        self.tabs_state.parked[at] = Some(w);
        self.tabs_state.parked.push(None);
        self.tabs_state.active = self.tabs_state.parked.len() - 1;
        true
    }

    /// Is the shown tab one that a file can simply replace: no name, nothing in it.
    fn shown_tab_is_blank(&self) -> bool {
        self.path.is_none() && self.doc.scene.shapes.is_empty() && !self.is_dirty()
    }

    /// A project chosen again that is open already (in the shown tab, or in the one just shown), also after another device was
    /// chosen on the start screen: true when it is read again from its file into this tab, on the device chosen now; false when
    /// it has unsaved changes, which stay: it is shown as it is, on the device chosen now.
    /// `clean_before`: it had no unsaved changes before the device was put into it.
    fn open_again(&mut self, clean_before: bool) -> bool {
        if clean_before || !self.is_dirty() {
            return true;
        }
        if let Some(dev) = self.profiles.get(self.active).cloned() {
            self.doc.device = dev;
        }
        self.screen = crate::app::Screen::Editor;
        self.touch();
        self.ed.view.need_fit = true;
        false
    }

    /// Before a project file is put into the shown tab: a blank tab is used, otherwise a new one is made. False when the
    /// file is open in another tab already (that tab is shown) or there is no room.
    pub fn tab_for_file(&mut self, file: &std::path::Path) -> bool {
        self.settle_saves();
        self.ensure_tabs();
        let same = |p: &PathBuf| std::fs::canonicalize(p).ok() == std::fs::canonicalize(file).ok();
        if self.path.as_ref().is_some_and(same) {
            return self.open_again(self.clean_at_start);
        }
        let other = self.tabs_state.parked.iter().position(|w| w.as_ref().is_some_and(|w| w.path.as_ref().is_some_and(same)));
        if let Some(i) = other {
            self.switch_to(i);
            return self.open_again(false);
        }
        if self.shown_tab_is_blank() {
            return true;
        }
        self.make_room()
    }

    /// New sheets of a nesting: every list of shapes in a new tab with a copy of the shown document (its layers, material and
    /// device), unsaved; then the shown drawing again. The number of sheets opened (fewer when the tabs run out).
    pub fn open_sheets(&mut self, sheets: Vec<Vec<lc_core::Shape>>) -> usize {
        self.ensure_tabs();
        let back = self.tabs_state.active;
        let model = self.doc.clone();
        let (next_id, next_group) = self.doc.scene.counters();
        let mut n = 0;
        for shapes in sheets {
            if !self.make_room() {
                break;
            }
            self.doc = Document { scene: lc_core::Scene::from_parts(shapes, next_id, next_group), ..model.clone() };
            self.revision += 1;
            n += 1;
        }
        self.switch_to(back);
        n
    }

    pub fn switch_to(&mut self, i: usize) {
        self.settle_saves();
        self.cam_tab_shown = false;
        self.pv_tab_shown = false;
        self.ensure_tabs();
        if i == self.tabs_state.active || i >= self.tabs_state.parked.len() {
            return;
        }
        let Some(mut w) = self.tabs_state.parked[i].take() else { return };
        self.swap_ws(&mut w);
        let at = self.tabs_state.active;
        self.tabs_state.parked[at] = Some(w);
        self.tabs_state.active = i;
    }

    /// Close the shown tab (its work is saved or given up by now). The last tab turns into a new, empty drawing and the
    /// start screen is shown.
    pub fn close_shown_tab(&mut self) {
        self.settle_saves();
        self.ensure_tabs();
        lc_core::autosave::clear_slot(&self.data_base, "lightcreator", self.slot);
        let n = self.tabs_state.parked.len();
        if n <= 1 {
            // The last tab: what is in it is saved or given up by now. The drawing is cleared (so the exit saves nothing).
            // While the program is closing anyway it goes on; otherwise the person is asked whether to close the program or
            // to go back to the start screen.
            self.new_doc();
            if self.show_close_dlg {
                self.close_program = true;
            } else {
                self.ask_quit = true;
            }
            return;
        }
        let at = self.tabs_state.active;
        let next = if at + 1 < n { at + 1 } else { at - 1 };
        let Some(mut w) = self.tabs_state.parked[next].take() else { return };
        self.swap_ws(&mut w);
        // `w` now holds the closed tab.
        self.tabs_state.parked.remove(at);
        self.tabs_state.active = if next > at { next - 1 } else { next };
    }

    pub fn any_dirty(&self) -> bool {
        self.is_dirty() || self.tabs_state.parked.iter().flatten().any(|w| w.dirty())
    }

    /// Close the shown tab, asking first when it has unsaved work (the cross of the tab, and Ctrl+W).
    pub fn close_tab_request(&mut self) {
        self.settle_saves();
        if self.is_dirty() {
            self.tabs_state.closing = true;
        } else {
            self.close_shown_tab();
        }
    }

    /// Write the work of the tabs that are not shown (the shown one is written by `autosave_now`).
    pub fn autosave_parked(&mut self) {
        let base = self.data_base.clone();
        for w in self.tabs_state.parked.iter_mut().flatten() {
            if !w.dirty() || w.autosaved_clean {
                continue;
            }
            let (path, kind) = match &w.path {
                Some(p) => (p.clone(), base_ui::save_bg::Kind::Auto),
                None => (lc_core::autosave::slot_path(&base, "lightcreator", w.slot), base_ui::save_bg::Kind::Recovery),
            };
            if w.path.is_some() {
                // Written to its own file: a save of the project (joined with the edit before it).
                base_ui::authorship_ui::stamp(&mut w.doc.others.authorship, "LightCreator", crate::app::APP_VERSION, true);
            }
            // Not again while it is on its way; `save_done` says whether it went well.
            w.autosaved_clean = true;
            let (seal, doc) = (w.lock.sealer(), w.doc.clone());
            self.saver.start(w.slot, 0, &path, kind, move || seal(doc.to_json()));
        }
    }

    pub fn parked_need_autosave(&self) -> bool {
        self.tabs_state.parked.iter().flatten().any(|w| w.dirty() && !w.autosaved_clean)
    }

    /// The question for a tab closed by its cross (the closing of the program asks through `doc_tabs::quit_tick`).
    pub fn close_tab_question(&mut self, ctx: &egui::Context) {
        if !self.tabs_state.closing {
            return;
        }
        match doc_tabs::ask_save(ctx, &doc_tabs::title_of(self.path.as_deref()), crate::window_ui::SAVE_GREEN) {
            Some(doc_tabs::Answer::Save) => {
                self.save(false);
                self.settle_saves();
                if !self.is_dirty() {
                    self.tabs_state.closing = false;
                    self.close_shown_tab();
                } else {
                    self.tabs_state.closing = false;
                }
            }
            Some(doc_tabs::Answer::Discard) => {
                self.tabs_state.closing = false;
                self.close_shown_tab();
            }
            Some(doc_tabs::Answer::Cancel) => self.tabs_state.closing = false,
            None => {}
        }
    }
}

impl TabHost for App {
    fn tab_count(&self) -> usize {
        App::tab_count(self)
    }
    fn active_tab(&self) -> usize {
        self.tabs_state.active
    }
    fn tab_dirty(&self, i: usize) -> bool {
        if i == self.tabs_state.active || self.tabs_state.parked.len() <= 1 {
            self.is_dirty()
        } else {
            self.tabs_state.parked[i].as_ref().is_some_and(|w| w.dirty())
        }
    }
    fn tab_title(&self, i: usize) -> String {
        if i == self.tabs_state.active || self.tabs_state.parked.len() <= 1 {
            doc_tabs::title_of(self.path.as_deref())
        } else {
            doc_tabs::title_of(self.tabs_state.parked[i].as_ref().and_then(|w| w.path.as_deref()))
        }
    }
    fn switch_tab(&mut self, i: usize) {
        self.switch_to(i);
    }
    fn save_active(&mut self) {
        self.save(false);
        self.settle_saves();
    }
    fn discard_active(&mut self) {
        lc_core::autosave::clear_slot(&self.data_base, "lightcreator", self.slot);
    }
    fn close_active_tab(&mut self) {
        self.close_shown_tab();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::Screen;
    use base_ui::doc_tabs::{quit_answer, quit_prepare, Answer, Quit};
    use lc_core::{Kind, Xf};

    fn app() -> App {
        let ctx = egui::Context::default();
        let mut a = App::build(&ctx, None, false);
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        a.data_base = std::env::temp_dir().join(format!("lc-tabs-{}-{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::SeqCst)));
        let _ = std::fs::remove_dir_all(&a.data_base);
        a.screen = Screen::Editor;
        a
    }

    fn draw(a: &mut App, n: usize) {
        for _ in 0..n {
            a.doc.add(0, Kind::Rect { w: 10.0, h: 10.0 }, Xf::IDENTITY);
        }
        a.touch();
    }

    use base_ui::editor::EditorBackground;

    #[test]
    fn every_drawing_keeps_its_own_overlay_when_the_tabs_are_switched() {
        let ctx = egui::Context::default();
        let mut a = App::build(&ctx, None, false);
        a.set_background(&ctx, egui::ColorImage::from_rgb([6, 3], &[90u8; 6 * 3 * 3]), "first");
        a.new_tab();
        a.overlay_poll_camera(&ctx);
        assert!(a.ed.background.is_none(), "the new drawing has no overlay");
        a.set_background(&ctx, egui::ColorImage::from_rgb([10, 5], &[30u8; 10 * 5 * 3]), "second");
        a.switch_to(0);
        a.overlay_poll_camera(&ctx);
        assert_eq!(a.ed.background.as_ref().map(|o| (o.name.clone(), o.size)), Some(("first".to_string(), (6, 3))));
        a.switch_to(1);
        a.overlay_poll_camera(&ctx);
        assert_eq!(a.ed.background.as_ref().map(|o| (o.name.clone(), o.size)), Some(("second".to_string(), (10, 5))));
    }

    #[test]
    fn every_pane_has_tabs_a_tab_goes_to_another_pane_and_nothing_is_opened_twice() {
        use base_ui::work_panes::{Content, PaneEvent};
        let mut a = app();
        draw(&mut a, 1);
        let first = a.slot;
        assert!(a.new_tab());
        draw(&mut a, 2);
        let second = a.slot;
        assert_ne!(first, second);
        let ctx = egui::Context::default();
        let frame = |a: &mut App| {
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                egui::CentralPanel::no_frame().show(ui, |ui| a.central_panes(ui));
            });
            out.textures_delta.clear();
        };
        frame(&mut a);
        assert_eq!(a.panes.layout(), vec![vec![Content::Doc(first), Content::Doc(second)]], "one pane with a tab for every drawing");
        assert_eq!(a.panes.panes[0].shown(), Some(Content::Doc(second)), "the active drawing's tab is shown");
        assert!(a.panes.move_to(Content::Doc(first), 1, None));
        frame(&mut a);
        let saved = a.settings_pairs().into_iter().find(|(k, _)| *k == "panes").unwrap().1;
        assert_eq!(base_ui::work_panes::Panes::from_json(&saved).layout(), vec![vec![Content::Doc(second)], vec![Content::Doc(first)]]);
        a.pane_event(PaneEvent::Activate(first));
        assert_eq!(a.slot, first);
        frame(&mut a);
        assert_eq!(a.panes.panes[1].shown(), Some(Content::Doc(first)));
        // The preview is a tab, once.
        a.show_preview = true;
        frame(&mut a);
        a.show_preview = true;
        frame(&mut a);
        assert_eq!(a.panes.tabs().iter().filter(|c| **c == Content::Preview).count(), 1);
        assert!(a.tab_title_of(Content::Preview).contains(": "), "{}", a.tab_title_of(Content::Preview));
        a.pane_event(PaneEvent::Close(Content::Preview));
        frame(&mut a);
        assert!(!a.panes.has(Content::Preview));
        // Opened again it comes back to the pane it was closed in, also when that pane went away with it.
        a.show_preview = true;
        frame(&mut a);
        assert!(a.panes.move_to(Content::Preview, 2, None));
        a.pane_event(PaneEvent::Close(Content::Preview));
        frame(&mut a);
        assert_eq!(a.panes.layout().len(), 2);
        a.show_preview = true;
        frame(&mut a);
        assert_eq!(a.panes.layout()[2], [Content::Preview]);
        a.pane_event(PaneEvent::Close(Content::Preview));
        frame(&mut a);
        // The last tab of a pane closed closes the pane.
        a.close_shown_tab_for_test(second);
        frame(&mut a);
        assert_eq!(a.panes.layout().len(), 1, "the pane without tabs is gone");
    }

    #[test]
    fn the_g_code_text_of_a_project_is_one_tab_that_asks_before_it_is_closed_with_edits() {
        use base_ui::work_panes::{Content, PaneEvent};
        let mut a = app();
        draw(&mut a, 1);
        let slot = a.slot;
        a.preview_gcode();
        assert_eq!(a.gcode_texts.len(), 1);
        assert!(a.gcode_texts[0].name.ends_with(".gcode") && a.gcode_texts[0].text.contains("G21"), "{}", a.gcode_texts[0].name);
        a.preview_gcode();
        assert_eq!(a.gcode_texts.len(), 1, "a second press does not make a second tab");
        let ctx = egui::Context::default();
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            egui::CentralPanel::no_frame().show(ui, |ui| a.central_panes(ui));
        });
        out.textures_delta.clear();
        assert!(a.panes.has(Content::GcodeText(slot)));
        // "Preview G-code: <file>" in whatever language another test has set meanwhile (the language is one for the whole program).
        let title = a.tab_title_of(Content::GcodeText(slot));
        assert!(title.ends_with(&format!(": {}", a.gcode_texts[0].name)), "{title}");
        a.gcode_texts[0].text.push_str("; by hand\n");
        assert!(a.tab_dirty_of(Content::GcodeText(slot)));
        a.preview_gcode();
        assert!(a.gcode_texts[0].text.contains("; by hand"), "the edits are kept");
        a.pane_event(PaneEvent::Close(Content::GcodeText(slot)));
        assert_eq!(a.closing_text, Some(slot), "closing a text with edits asks first");
        a.closing_text = None;
        a.gcode_texts[0].replace("G21\n".to_string());
        a.pane_event(PaneEvent::Close(Content::GcodeText(slot)));
        assert!(a.gcode_texts.is_empty() && a.closing_text.is_none());
    }

    #[test]
    fn a_new_tab_is_a_new_drawing_and_each_tab_keeps_its_own() {
        let mut a = app();
        draw(&mut a, 2);
        assert!(a.new_tab());
        assert_eq!(a.tab_count(), 2);
        assert_eq!(a.doc.scene.shapes.len(), 0, "the new tab is empty");
        draw(&mut a, 3);
        assert!(a.new_tab());
        draw(&mut a, 1);
        a.switch_to(0);
        assert_eq!(a.doc.scene.shapes.len(), 2);
        a.switch_to(1);
        assert_eq!(a.doc.scene.shapes.len(), 3);
        a.switch_to(2);
        assert_eq!(a.doc.scene.shapes.len(), 1);
        assert_eq!(a.tabs_state.active, 2);
    }

    #[test]
    fn there_are_at_most_ten_tabs() {
        let mut a = app();
        for _ in 1..MAX_TABS {
            assert!(a.new_tab());
        }
        assert_eq!(a.tab_count(), MAX_TABS);
        assert!(!a.new_tab(), "the eleventh is refused");
        assert_eq!(a.tab_count(), MAX_TABS);
        assert!(a.status.contains("10"), "{}", a.status);
        let mut slots = a.used_slots();
        slots.sort();
        slots.dedup();
        assert_eq!(slots.len(), MAX_TABS, "every tab has a slot of its own");
    }

    #[test]
    fn what_is_cached_for_one_tab_is_not_taken_for_another() {
        let mut a = app();
        draw(&mut a, 1);
        a.new_tab();
        draw(&mut a, 4);
        let r1 = a.revision;
        a.preview = Some((r1, lc_core::gcode::generate(&a.doc)));
        a.switch_to(0);
        assert!(a.preview.is_none(), "the preview of the other tab is dropped");
        assert_ne!(a.revision, r1, "the revision is a new number in every tab shown");
    }

    #[test]
    fn unsaved_work_is_per_tab_and_closing_asks_about_each() {
        let mut a = app();
        draw(&mut a, 1);
        a.new_tab();
        a.new_tab();
        draw(&mut a, 2);
        a.switch_to(0);
        assert!(a.is_dirty() && a.any_dirty());
        assert!(a.tab_dirty(0) && !a.tab_dirty(1) && a.tab_dirty(2));
        // Closing the program asks; the first tab with unsaved work is the one shown.
        let ctx = egui::Context::default();
        a.request_close(&ctx);
        assert!(a.show_close_dlg && !a.allow_close);
        assert_eq!(quit_prepare(&mut a), Quit::Asking);
        assert_eq!(a.tabs_state.active, 0);
        // Discard it: it is closed and the next one with work (the third, now the second) is shown.
        assert_eq!(quit_answer(&mut a, Answer::Discard), Quit::Asking);
        assert_eq!(a.tab_count(), 2);
        assert!(a.is_dirty());
        assert_eq!(a.doc.scene.shapes.len(), 2);
        // Cancel: the program stays, and the tab keeps its work.
        assert_eq!(quit_answer(&mut a, Answer::Cancel), Quit::Stopped);
        assert_eq!(a.tab_count(), 2);
        assert!(a.any_dirty());
    }

    #[test]
    fn a_project_chosen_again_after_another_device_is_read_again_on_it_or_shown_with_its_changes() {
        use crate::menu::Act;
        let ctx = egui::Context::default();
        let mut a = app();
        let dir = std::env::temp_dir().join(format!("lc-open-again-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("heart.cre");
        let write = |shapes: usize| {
            let mut d = Document::default();
            for i in 0..shapes {
                d.add(0, Kind::Rect { w: 10.0, h: 10.0 }, Xf::translate(20.0 * i as f64, 0.0));
            }
            std::fs::write(&f, d.to_json()).unwrap();
        };
        write(1);
        if a.profiles.is_empty() {
            a.profiles.push(Default::default());
        }
        let mut other = a.profiles[0].clone();
        other.name = "Other laser".into();
        a.profiles.push(other);
        a.start_sel = 0;
        a.start_project(|app| app.open_path(f.clone()));
        assert_eq!(a.screen, Screen::Editor);
        a.mark_saved();
        // Machine › Change device…, another device, the same project from the list: it is read again, on that device.
        write(2);
        a.do_act(&ctx, Act::SwitchDevice);
        a.start_sel = a.profiles.len() - 1;
        a.start_project(|app| app.open_path(f.clone()));
        assert_eq!(a.screen, Screen::Editor, "the start screen does not stay");
        assert_eq!(a.doc.device.name, "Other laser");
        assert_eq!(a.doc.scene.shapes.len(), 2, "read again from its file");
        assert_eq!(a.tab_count(), 1);
        // With unsaved changes: they stay, and the project is shown on the device chosen now.
        a.doc.add(0, Kind::Rect { w: 5.0, h: 5.0 }, Xf::IDENTITY);
        a.touch();
        write(4);
        a.do_act(&ctx, Act::SwitchDevice);
        a.start_sel = 0;
        a.start_project(|app| app.open_path(f.clone()));
        assert_eq!(a.screen, Screen::Editor);
        assert_ne!(a.doc.device.name, "Other laser");
        assert_eq!(a.doc.scene.shapes.len(), 3, "the changes stay");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_file_that_is_open_is_shown_not_opened_again() {
        let mut a = app();
        let dir = std::env::temp_dir().join(format!("lc-tabs-files-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mk = |n: &str| {
            let f = dir.join(n);
            std::fs::write(&f, Document::default().to_json()).unwrap();
            f
        };
        let (f1, f2) = (mk("one.cre"), mk("two.cre"));
        assert!(a.open_path(f1.clone()));
        assert_eq!(a.tab_count(), 1, "a blank tab is used for the first file");
        assert!(a.open_path(f2.clone()));
        assert_eq!(a.tab_count(), 2);
        assert!(a.open_path(f1.clone()));
        assert_eq!(a.tab_count(), 2, "one.cre is open already");
        assert_eq!(a.tabs_state.active, 0);
        assert_eq!(a.path.as_deref(), Some(f1.as_path()));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn closing_the_last_tab_closes_the_program_and_leaves_nothing_to_recover() {
        let mut a = app();
        // Two tabs: closing the first leaves one, the program stays.
        a.new_tab();
        a.close_shown_tab();
        assert_eq!((a.tab_count(), a.close_program), (1, false));
        // The last tab holds work that was written to its recovery file; it is given up.
        draw(&mut a, 1);
        let slot = a.slot;
        a.autosave_now();
        assert_eq!(lc_core::autosave::find_all(&a.data_base, "lightcreator").len(), 1);
        a.discard_active();
        a.close_shown_tab();
        assert!(a.ask_quit && !a.close_program, "the last tab closed: the program asks whether to close");
        let ctx = egui::Context::default();
        // Escape (or "Back to the start screen") keeps the program open on the start screen.
        a.screen = crate::app::Screen::Editor;
        let mut raw = egui::RawInput::default();
        raw.events.push(egui::Event::Key { key: egui::Key::Escape, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() });
        let mut out = ctx.run_ui(raw, |ui| a.session_tick(ui.ctx()));
        out.textures_delta.clear();
        assert!(a.screen == crate::app::Screen::Start && !a.ask_quit && !a.close_program);
        // "Close the program" closes it.
        a.close_program = true;
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| a.session_tick(ui.ctx()));
        out.textures_delta.clear();
        let closing = out.viewport_output.values().any(|v| v.commands.iter().any(|c| matches!(c, egui::ViewportCommand::Close)));
        assert!(closing && a.allow_close);
        // What the program does on the way out writes nothing: the drawing is empty and clean.
        assert!(!a.any_dirty());
        assert!(!lc_core::autosave::slot_path(&a.data_base, "lightcreator", slot).exists(), "nothing the person gave up comes back");
    }

    /// The arrows move the selected shapes, but not while they move the machine (the Keyboard switch of the Control tab): the editor took
    /// the keys first, and jogging with the keyboard never moved anything.
    #[test]
    fn the_arrows_move_the_shapes_unless_they_jog_the_machine() {
        let mut a = app();
        draw(&mut a, 1);
        a.ed.sel = a.doc.scene.shapes.iter().map(|s| s.id).collect();
        let ctx = egui::Context::default();
        let press = |a: &mut App, key: egui::Key| {
            let ev = egui::Event::Key { key, physical_key: Some(key), pressed: true, repeat: false, modifiers: egui::Modifiers::NONE };
            let mut out = ctx.run_ui(egui::RawInput { events: vec![ev], ..Default::default() }, |ui| a.shortcuts_for_test(ui.ctx()));
            out.textures_delta.clear();
        };
        let left = |a: &App| a.doc.scene.bounds_of(&a.ed.sel).map(|r| r.min.x).unwrap();
        let x0 = left(&a);
        press(&mut a, egui::Key::ArrowRight);
        assert!((left(&a) - x0 - 1.0).abs() < 1e-9, "one millimetre to the right");
        a.keyboard_jog = true;
        press(&mut a, egui::Key::ArrowRight);
        assert!((left(&a) - x0 - 1.0).abs() < 1e-9, "the shapes stay: the arrow is the machine's");
    }

    #[test]
    fn ctrl_digits_show_the_tabs_and_ctrl_w_closes_the_shown_one() {
        let mut a = app();
        a.new_tab();
        a.new_tab();
        assert_eq!((a.tab_count(), a.tabs_state.active), (3, 2));
        let ctx = egui::Context::default();
        let press = |a: &mut App, key: egui::Key| {
            let ev = egui::Event::Key { key, physical_key: Some(key), pressed: true, repeat: false, modifiers: egui::Modifiers::COMMAND };
            let mut out = ctx.run_ui(egui::RawInput { events: vec![ev], ..Default::default() }, |ui| a.shortcuts_for_test(ui.ctx()));
            out.textures_delta.clear();
        };
        press(&mut a, egui::Key::Num1);
        assert_eq!(a.tabs_state.active, 0);
        press(&mut a, egui::Key::Num2);
        assert_eq!(a.tabs_state.active, 1);
        press(&mut a, egui::Key::W);
        assert_eq!(a.tab_count(), 2, "Ctrl+W closes the shown tab (it has no unsaved work)");
        draw(&mut a, 1);
        press(&mut a, egui::Key::W);
        assert!(a.tabs_state.closing && a.tab_count() == 2, "a tab with unsaved work is asked about first");
    }

    #[test]
    fn tabs_that_are_not_shown_are_autosaved_to_their_own_files() {
        let mut a = app();
        draw(&mut a, 1);
        a.new_tab();
        draw(&mut a, 2);
        let (s0, s1) = (a.tabs_state.parked[0].as_ref().unwrap().slot, a.slot);
        assert_ne!(s0, s1);
        assert!(a.parked_need_autosave());
        a.autosave_parked();
        assert!(!a.parked_need_autosave());
        a.settle_saves();
        assert!(lc_core::autosave::slot_path(&a.data_base, "lightcreator", s0).is_file(), "the parked tab has its file");
        assert!(!lc_core::autosave::slot_path(&a.data_base, "lightcreator", s1).exists(), "the shown one is written by autosave_now");
        // Every unsaved tab is found again after a crash; closing a tab removes its file.
        a.autosave_now();
        assert_eq!(lc_core::autosave::find_all(&a.data_base, "lightcreator").len(), 2);
        a.close_shown_tab();
        assert_eq!(lc_core::autosave::find_all(&a.data_base, "lightcreator").len(), 1);
    }

    #[test]
    fn every_unsaved_tab_is_recovered_in_a_tab_of_its_own() {
        let mut a = app();
        draw(&mut a, 1);
        a.new_tab();
        draw(&mut a, 2);
        a.autosave_parked();
        a.autosave_now();
        let base = a.data_base.clone();
        let mut b = App::build(&egui::Context::default(), None, false);
        b.data_base = base.clone();
        b.recovery = lc_core::autosave::find_all(&base, "lightcreator");
        assert_eq!(b.recovery.len(), 2);
        b.recovery_choice(base_ui::autosave_ui::Recovery::Recover);
        assert_eq!(b.screen, Screen::Editor);
        assert_eq!(b.tab_count(), 2);
        let mut shapes = vec![b.doc.scene.shapes.len()];
        b.switch_to(0);
        shapes.push(b.doc.scene.shapes.len());
        shapes.sort();
        assert_eq!(shapes, vec![1, 2]);
        assert!(b.any_dirty(), "still unsaved work");
        assert_eq!(lc_core::autosave::find_all(&base, "lightcreator").len(), 2, "the files stay until the work is saved");
        let _ = std::fs::remove_dir_all(&base);
    }
}

#[cfg(test)]
mod start_screen_tests {
    use super::*;
    use crate::app::Screen;
    use crate::menu::Act;
    use lc_core::{Kind, Xf};

    #[test]
    fn from_the_start_screen_new_and_open_never_replace_a_drawing_that_is_open() {
        let ctx = egui::Context::default();
        let mut a = App::build(&ctx, None, false);
        a.data_base = std::env::temp_dir().join(format!("lc-tabs-start-{}", std::process::id()));
        a.screen = Screen::Editor;
        a.doc.add(0, Kind::Rect { w: 10.0, h: 10.0 }, Xf::IDENTITY);
        a.touch();
        a.new_tab();
        a.doc.add(0, Kind::Rect { w: 10.0, h: 10.0 }, Xf::IDENTITY);
        a.doc.add(0, Kind::Rect { w: 10.0, h: 10.0 }, Xf::translate(20.0, 0.0));
        a.touch();
        // Switch device goes back to the start screen with both drawings open.
        a.do_act(&ctx, Act::SwitchDevice);
        assert_eq!(a.screen, Screen::Start);
        a.do_act(&ctx, Act::New);
        assert_eq!((a.screen, a.tab_count()), (Screen::Editor, 3), "New adds a tab");
        assert_eq!(a.doc.scene.shapes.len(), 0);
        a.switch_to(0);
        assert_eq!(a.doc.scene.shapes.len(), 1);
        a.switch_to(1);
        assert_eq!(a.doc.scene.shapes.len(), 2);
        // The same with Open.
        let dir = std::env::temp_dir().join(format!("lc-tabs-start-files-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("three.cre");
        std::fs::write(&f, lc_core::Document::default().to_json()).unwrap();
        a.close_shown_tab(); // the second drawing is given up
        a.switch_to(0);
        assert_eq!(a.doc.scene.shapes.len(), 1);
        a.do_act(&ctx, Act::SwitchDevice);
        assert_eq!(a.screen, Screen::Start);
        let before = a.tab_count();
        a.start_project(|app| app.open_path(f.clone()));
        assert_eq!(a.tab_count(), before + 1, "Open adds a tab too");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_product_preview_is_a_tab_of_the_active_drawing_and_where_the_objects_go_is_saved_with_it() {
        use base_ui::mockup_ui::{MOCKUP_SECTION, TAB};
        use base_ui::work_panes::PaneEvent;
        let ctx = egui::Context::default();
        let mut a = App::build(&ctx, None, false);
        a.data_base = std::env::temp_dir().join(format!("lc-mockup-{}", std::process::id()));
        a.screen = Screen::Editor;
        let id = a.doc.add(0, Kind::Rect { w: 10.0, h: 10.0 }, Xf::IDENTITY);
        a.touch();
        // A plugin with one square piece.
        let dir = a.data_base.join("plugins");
        std::fs::create_dir_all(dir.join("sq")).unwrap();
        std::fs::write(dir.join("sq/plugin.json"), r#"{"id":"sq","name":"Square","mockups":[{"id":"m","name":"Square","script":"m.rhai"}]}"#).unwrap();
        std::fs::write(dir.join("sq/m.rhai"), "fn mockup(p, ctx) { let a = polygon([[0, 0], [300, 0], [300, 300], [0, 300]]); a.fill = ctx.colour; #{ panels: [#{ id: \"front\", name: \"Front\", under: a, area: [[0, 0], [300, 0], [300, 300], [0, 300]] }] } }").unwrap();
        a.plugins.registry = lc_core::plugins::Registry::load(&dir);
        let frame = |a: &mut App| {
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                egui::CentralPanel::no_frame().show(ui, |ui| a.central_panes(ui));
            });
            out.textures_delta.clear();
        };
        a.do_act(&ctx, Act::ProductPreview);
        let rev = a.revision;
        frame(&mut a);
        frame(&mut a);
        assert!(a.panes.has(TAB));
        assert_eq!(a.panes.panes[0].shown(), Some(TAB), "the tab comes to the front");
        assert!(a.tab_title_of(TAB).contains(": "), "{}", a.tab_title_of(TAB));
        assert_eq!(a.revision, rev, "looking at the preview changes nothing in the drawing");
        assert!(!a.doc.others.sections.contains_key(MOCKUP_SECTION));
        // Where the object is (as the tab writes it) goes into the project file and comes back.
        let mut st = lc_core::mockup::MockupState::new("sq/m");
        st.objects.insert(format!("s{id}"), lc_core::mockup::Placed { panel: "front".into(), dx: 12.0, dy: -3.0, scale: 2.0, angle: 15.0, colour: Some("#ff0000".into()) });
        a.doc.others.sections.insert(MOCKUP_SECTION.into(), serde_json::to_value(&st).unwrap());
        let back = lc_core::Document::from_json(&a.doc.to_json()).unwrap();
        let read: lc_core::mockup::MockupState = serde_json::from_value(back.others.sections[MOCKUP_SECTION].clone()).unwrap();
        assert_eq!(read, st);
        // Moving an object is one step of Undo (as the tab does it: a checkpoint, then the new section), and Redo puts it back.
        let mut moved = st.clone();
        moved.objects.get_mut(&format!("s{id}")).unwrap().dx = 40.0;
        a.checkpoint();
        a.doc.others.sections.insert(MOCKUP_SECTION.into(), serde_json::to_value(&moved).unwrap());
        let placed = |a: &App| a.doc.others.sections.get(MOCKUP_SECTION).map(|v| serde_json::from_value::<lc_core::mockup::MockupState>(v.clone()).unwrap());
        a.do_undo();
        assert_eq!(placed(&a), Some(st.clone()), "undo takes the object back");
        frame(&mut a);
        assert_eq!(placed(&a), Some(st.clone()), "showing the tab again does not write it back");
        a.do_redo();
        assert_eq!(placed(&a), Some(moved));
        frame(&mut a);
        a.pane_event(PaneEvent::Close(TAB));
        frame(&mut a);
        assert!(!a.panes.has(TAB) && a.mockup.is_none());
        std::fs::remove_dir_all(&a.data_base).ok();
    }
}

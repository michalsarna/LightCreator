mod api_ui;
mod app;
mod control_devices_glue;
mod layer_presets;
mod panes_glue;
mod check_ui;
mod cam_test_ui;
mod clipart_ui;
mod canvas;
mod box_view;
mod cylinder_view;
mod control_glue;
mod device_ui;
mod firmware_ui;
mod focus_ui;
mod gcode_view_ui;
#[cfg(test)]
mod grbl_sim_tests;
#[cfg(test)]
mod perf_tests;
mod i18n;
mod guide;
mod help_ui;
mod icons;
mod laser;
mod materials_ui;
mod materials_win;
mod menu;
mod nodes;
#[cfg(target_os = "macos")]
mod native_menu;
mod overlay;
mod panels;
mod plugins_glue;
mod preview_colours;
mod preview_ui;
mod prefs;
mod print_ui;
mod ser2net_ui;
mod shape_ops;
mod stream_ui;
#[cfg(test)]
mod screenshots;
mod session_ui;
mod setup_glue;
mod workspaces;
mod update_ui;
mod backup_ui;
mod diagnostics_ui;
mod window_ui;
mod add_device_ui;

pub use base_ui::{camera, camera_stream, fonts, markdown_ui, theme, units_ui};

const ICON_256: &[u8] = include_bytes!("../../../assets/icons/icon-256.png");
const ICON_512: &[u8] = include_bytes!("../../../assets/icons/icon-512.png");

// Easter egg: around a holiday the program wears a festive icon (see `base_ui::seasonal`).
const FESTIVE: base_ui::seasonal::Variants = base_ui::seasonal::Variants {
    christmas: (include_bytes!("../../../assets/icons/seasonal/christmas-256.png"), include_bytes!("../../../assets/icons/seasonal/christmas-512.png")),
    new_years_eve: (include_bytes!("../../../assets/icons/seasonal/newyear-256.png"), include_bytes!("../../../assets/icons/seasonal/newyear-512.png")),
    halloween: (include_bytes!("../../../assets/icons/seasonal/halloween-256.png"), include_bytes!("../../../assets/icons/seasonal/halloween-512.png")),
    easter: (include_bytes!("../../../assets/icons/seasonal/easter-256.png"), include_bytes!("../../../assets/icons/seasonal/easter-512.png")),
    chinese_new_year: (include_bytes!("../../../assets/icons/seasonal/chinesenewyear-256.png"), include_bytes!("../../../assets/icons/seasonal/chinesenewyear-512.png")),
};

/// The 256 px and 512 px logo of the day; the tests (and so the screenshots) always get the normal one.
fn app_icon() -> base_ui::seasonal::Icon {
    let normal = (ICON_256, ICON_512);
    if cfg!(test) { normal } else { base_ui::seasonal::icon_today(&FESTIVE, normal) }
}

/// Decode the bundled PNG logo into a texture for the title bar, the start screen and the About window.
pub fn load_logo(ctx: &eframe::egui::Context) -> Option<eframe::egui::TextureHandle> {
    base_ui::start::load_logo(ctx, app_icon().0, "lightcreator-logo")
}

fn window_icon() -> Option<eframe::egui::IconData> {
    base_ui::start::window_icon(app_icon().1)
}

/// Where this program keeps its data: the settings in its own folder, the gallery shared with the other programs
/// (see `base_core::paths`).
pub fn data_paths() -> &'static lc_core::paths::DataPaths {
    static PATHS: std::sync::OnceLock<lc_core::paths::DataPaths> = std::sync::OnceLock::new();
    PATHS.get_or_init(|| {
        if cfg!(test) {
            // Tests never touch the real folders.
            return lc_core::paths::prepare_in(&std::env::temp_dir().join(format!("lc-test-data-{}", std::process::id())), "lightcreator");
        }
        lc_core::paths::prepare("lightcreator")
    })
}

fn main() -> eframe::Result {
    // `--thumbnail <project> <picture> [size]`: the thumbnailer of the file browsers of Linux, without opening a window.
    if let Some(code) = lc_core::thumbnail::cli(&std::env::args().collect::<Vec<_>>()) {
        std::process::exit(code);
    }
    // `--mcp`: the drawing tools for an AI assistant (Model Context Protocol on the standard input and output), no window and no machine.
    if let Some(code) = lc_core::mcp::cli(&std::env::args().collect::<Vec<_>>(), "LightCreator", app::APP_VERSION) {
        std::process::exit(code);
    }
    // Started again while it runs: the files go to the copy that runs, and this one ends.
    let Some(_only) = base_ui::one_copy::start("LightCreator", &data_paths().settings) else { return Ok(()) };
    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_title(format!("LightCreator {}", app::APP_VERSION))
        .with_app_id("lightcreator")
        .with_inner_size([1360.0, 860.0])
        .with_min_inner_size([900.0, 560.0])
        // The application draws its own flat, square frame (see window_ui.rs).
        .with_decorations(false);
    if let Some(icon) = window_icon() {
        viewport = viewport.with_icon(icon);
    }
    let opts = eframe::NativeOptions { viewport, persistence_path: Some(data_paths().settings.clone()), ..Default::default() };
    let creator: eframe::AppCreator = Box::new(|cc| {
        #[cfg(target_os = "macos")]
        native_menu::set_dock_icon(app_icon().1);
        base_ui::lost_release::install(&cc.egui_ctx);
        let mut app = app::App::new(cc);
        // The project files: the files the system hands over, and this program as theirs the first time a version runs.
        base_ui::open_files::set_context(&cc.egui_ctx);
        if let Some(me) = lc_core::programs::find("LightCreator") {
            base_ui::open_files::claim_once(&mut app.ed.grid_prefs.files_claimed, me, app::APP_VERSION);
        }
        if let Some(p) = std::env::args().nth(1) {
            app.open_path(p.into());
        }
        Ok(Box::new(app))
    });
    // macOS hands a project to open to the running program, not as an argument: the event loop is built here (as eframe builds
    // it), so that its delegate gets the method of the files before it runs (see `base_ui::open_files`).
    #[cfg(target_os = "macos")]
    {
        use winit::platform::run_on_demand::EventLoopExtRunOnDemand as _;
        let mut event_loop = winit::event_loop::EventLoop::<eframe::UserEvent>::with_user_event().build()?;
        base_ui::open_files::listen();
        let mut app = eframe::create_native("LightCreator", opts, creator, &event_loop);
        Ok(event_loop.run_app_on_demand(&mut app)?)
    }
    #[cfg(not(target_os = "macos"))]
    base_ui::window_start::run("LightCreator", opts, creator)
}

#[cfg(test)]
mod festive_icon_tests {
    use super::*;

    #[test]
    fn every_festive_icon_decodes_at_its_size() {
        let v = &FESTIVE;
        for (name, (small, big)) in [("christmas", v.christmas), ("new year", v.new_years_eve), ("halloween", v.halloween), ("easter", v.easter)] {
            let small = base_ui::start::window_icon(small).unwrap_or_else(|| panic!("{name} 256 does not decode"));
            let big = base_ui::start::window_icon(big).unwrap_or_else(|| panic!("{name} 512 does not decode"));
            assert_eq!((small.width, small.height), (256, 256), "{name}");
            assert_eq!((big.width, big.height), (512, 512), "{name}");
        }
        assert_eq!(app_icon(), (ICON_256, ICON_512), "tests always get the normal icon");
    }
}

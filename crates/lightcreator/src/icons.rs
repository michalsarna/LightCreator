//! Icons. The store of SVG icons, the tool and menu-title icons live in base-ui; this file gives every action of
//! LightCreator its icon.
use crate::menu::Act;

pub use base_ui::icons::*;

pub fn act_icon(a: Act) -> Option<&'static str> {
    if let Some(s) = a.std() {
        return Some(s.icon());
    }
    Some(match a {
        Act::New => "file-plus",
        Act::Open => "folder-open",
        Act::OpenRecent(_) => "file",
        Act::ClearRecent => "trash",
        Act::Save | Act::SaveAs => "save",
        Act::ProjectInfo => "info",
        Act::ImportSvg | Act::ImportAi | Act::ImportDxf | Act::ImportLightburn | Act::ImportUgsd | Act::ImportPlugin => "file-input",
        Act::ViewGcode => "eye",
        Act::Plugins => "package-open",
        Act::Materials => "package",
        Act::GenerateShape => "shapes",
        Act::ImportImage => "image",
        Act::OnlineClipart => "globe",
        Act::Tool(t) => base_ui::icons::tool_icon(t),
        Act::SplitView(base_ui::work_panes::Dir::Beside) => "panel-right",
        Act::SplitView(base_ui::work_panes::Dir::Stacked) => "panel-top",
        Act::SingleView => "square",
        Act::ExportSvg | Act::ExportCam => "file-output",
        Act::Print => "printer",
        Act::ExportGcode => "file-code",
        Act::Quit => "x",
        Act::ToCurves => "spline",
        Act::AutoJoin | Act::ClosePath => "route",
        Act::DogboneCorners => "square-round-corner",
        Act::CircleArray => "rotate-cw",
        Act::CopyAlongPath => "copy-plus",
        Act::TextOnPath => "type",
        Act::BendArc => "bend-arc",
        Act::TrimByShape => "squares-subtract",
        Act::RemoveDuplicates => "copy",
        Act::BreakApart => "ungroup",
        Act::SimplifyShapes => "spline",
        Act::SerialText => "type",
        Act::MakeCode => "grid-2x2",
        Act::NestShapes => "layers",
        Act::ToggleNestArea => "square-dashed",
        Act::NestIntoArea => "package-open",
        Act::MeasureShapes => "move",
        Act::ExportSelectionSvg | Act::ExportSelectionDxf | Act::ExportAs(_) => "file-output",
        Act::BoolUnion => "squares-unite",
        Act::BoolIntersect => "squares-intersect",
        Act::BoolSubtract => "squares-subtract",
        Act::BoolXor => "squares-exclude",
        Act::OffsetShape => "maximize",
        Act::RoundCorners => "square-round-corner",
        Act::QuickGuide => "book-open",
        Act::OpenGithub => "globe",
        Act::GridArray => "grid-3x3",
        Act::TogglePreview => "route",
        Act::PreviewWindow => "play",
        Act::TogglePreviewWindow => "play",
        Act::CameraView => "video",
        Act::ToggleOverlay | Act::CameraOverlay => "layers",
        Act::ToggleZones => "eye",
        Act::ProjectSetup => "sliders-horizontal",
        Act::ZoneSettings | Act::AddAsZones => "ban",
        Act::PreviewGcode => "file-code",
        Act::ProductPreview => "shirt",
        Act::LayerPresets => "layers",
        Act::ToggleCylinder => "eye",
        Act::TogglePreviewDims => "ruler",
        Act::DeviceSettings => "settings",
        Act::SwitchDevice => "refresh-cw",
        Act::Frame => "square-dashed",
        Act::StartJob => "play",
        Act::StartFrom => "play",
        Act::Calibration => "sliders-horizontal",
        Act::ShareSer2net => "wifi",
        Act::GridOptions => "sliders-horizontal",
        Act::ProgramOptions => "settings",
        Act::CheckUpdates => "refresh-cw",
        Act::DownloadBackup => "package",
        Act::ExportDiagnostics => "file-output",
        Act::Firmware => "settings",
        Act::Diagnostics => "zap",
        Act::ControlDevices | Act::ControlDeviceOfMachine => "settings",
        Act::CheckProgram => "check",
        Act::RestoreBackup => "package-open",
        Act::About => "info",
        Act::TraceImage => "portrait",
        Act::StyleTrace => "palette",
        Act::GeometricTrace => "triangle",
        Act::EditImage => "brush",
        Act::ToImage => "image-plus",
        Act::AdjustImage => "sliders-horizontal",
        // The standard commands were answered above.
        Act::Undo | Act::Redo | Act::Copy | Act::Paste | Act::Duplicate | Act::Delete | Act::SelectAll | Act::Align(_) | Act::CenterOnBed | Act::CenterEachOther | Act::FlipH | Act::FlipV | Act::RotCw | Act::RotCcw | Act::ToFront | Act::ToBack | Act::ToPath | Act::EditNodes | Act::Group | Act::Ungroup | Act::Lock | Act::Unlock | Act::ToggleGrid | Act::ToggleSnap | Act::ToggleSnapObjects | Act::FitBed | Act::FitAll | Act::ZoomIn | Act::ZoomOut | Act::ToggleAutoFit => return None,
        Act::SetLang(_) | Act::SetScheme(_) => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every icon the program asks for must exist in the assets folder (a missing one would draw nothing).
    #[test]
    fn all_requested_icons_exist() {
        let have: std::collections::HashSet<&str> = all_names().into_iter().collect();
        for (_, entries) in crate::menu::menus() {
            fn walk(es: &[base_ui::menu::Entry<Act>], have: &std::collections::HashSet<&str>) {
                for e in es {
                    match e {
                        base_ui::menu::Entry::Item(a, _, _) => {
                            if let Some(n) = act_icon(*a) {
                                assert!(have.contains(n), "act icon {n}");
                            }
                        }
                        base_ui::menu::Entry::Sub(t, c) => {
                            if let Some(n) = submenu_icon(t) {
                                assert!(have.contains(n), "submenu icon {n}");
                            }
                            walk(c, have);
                        }
                        base_ui::menu::Entry::Sep | base_ui::menu::Entry::Recent => {}
                    }
                }
            }
            walk(&entries, &have);
        }
        for t in ["File", "Edit", "Insert", "Arrange", "View", "Laser", "Settings", "Help"] {
            assert!(have.contains(menu_title_icon(t).unwrap()), "{t}");
        }
        for n in ["check", "lock", "lock-open", "chevron-up", "chevron-down", "star", "rotate-cw", "rotate-ccw", "scan", "expand", "zoom-in", "zoom-out", "shapes", "squares-unite", "flip-horizontal", "flip-vertical"] {
            assert!(have.contains(n), "{n}");
        }
    }
}

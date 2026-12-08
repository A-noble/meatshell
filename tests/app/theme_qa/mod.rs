//! Scratch QA harness: renders the real AppWindow for every skin in both
//! display modes into `target/theme-qa/`, so the frames can be inspected for
//! surfaces that do not answer to `Theme.dark`.
use super::*;

use std::rc::Rc;

use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::{ComponentHandle, ModelRc, VecModel};

struct Backend(Rc<MinimalSoftwareWindow>);

impl slint::platform::Platform for Backend {
    fn create_window_adapter(
        &self,
    ) -> Result<Rc<dyn slint::platform::WindowAdapter>, slint::PlatformError> {
        Ok(self.0.clone())
    }
}

const W: u32 = 1280;
const H: u32 = 760;

fn terminal_state() -> TerminalState {
    TerminalState {
        id: "t1".into(),
        status: "connected".into(),
        spans: ModelRc::from(Rc::new(VecModel::default())),
        cursor_row: 0,
        cursor_col: 0,
        rows_used: 5,
        scroll_max: 20,
        scroll_offset: 0,
        is_alt_screen: false,
        mouse_tracked: false,
        hint_items: ModelRc::from(Rc::new(VecModel::default())),
        hint_row: -1,
        hint_col: 0,
        auth_prompt: false,
        find_matches: ModelRc::from(Rc::new(VecModel::default())),
        find_current: Default::default(),
        selection: ModelRc::from(Rc::new(VecModel::default())),
        sftp_path: "".into(),
        sftp_entries: ModelRc::from(Rc::new(VecModel::default())),
        sftp_all_entries: ModelRc::from(Rc::new(VecModel::<SftpEntry>::default())),
        sftp_filter: "".into(),
        sftp_status: "".into(),
        sftp_loading: false,
        sftp_tree_nodes: ModelRc::from(Rc::new(VecModel::default())),
        sftp_selected_count: 0,
        sftp_sort_key: "".into(),
        sftp_sort_dir: 0,
        sftp_available: false,
        sftp_bookmarks: ModelRc::from(Rc::new(VecModel::default())),
        sftp_recent: ModelRc::from(Rc::new(VecModel::default())),
        sftp_bookmarked: false,
        sftp_dual: false,
        sftp_local_path: "".into(),
        sftp_local_entries: ModelRc::from(Rc::new(VecModel::default())),
        sftp_local_status: "".into(),
        sftp_local_loading: false,
        sftp_local_selected_count: 0,
        sftp_local_pane_width: 0.0,
        sftp_local_quick_places: ModelRc::from(Rc::new(VecModel::default())),
        sftp_local_drive_places: ModelRc::from(Rc::new(VecModel::default())),
        sftp_local_bookmarks: ModelRc::from(Rc::new(VecModel::default())),
        sftp_local_recent: ModelRc::from(Rc::new(VecModel::default())),
        sftp_local_bookmarked: false,
        sftp_local_show_hidden: false,
        sftp_local_sort_key: "".into(),
        sftp_local_sort_dir: 0,
        sftp_local_filter: "".into(),
        sftp_local_all_entries: ModelRc::from(Rc::new(VecModel::<SftpEntry>::default())),
        sftp_suggest: Default::default(),
        sftp_local_suggest: Default::default(),
        font_size: 0,
        tunnels: ModelRc::from(Rc::new(VecModel::default())),
        sftp_collapsed: true,
        sftp_panel_height: 0.0,
        sftp_panel_width: 0.0,
        sftp_saved_height: 0.0,
    }
}

fn tab(id: &str, title: &str, kind: &str, connected: bool) -> TabInfo {
    TabInfo {
        id: id.into(),
        title: title.into(),
        title_len: title.chars().count() as i32,
        kind: kind.into(),
        connected,
        local: false,
    }
}

fn palette(p: &color_theme::Palette) -> ThemePalette {
    let c = |v: color_theme::Rgb| slint::Color::from_rgb_u8(v.0, v.1, v.2);
    ThemePalette {
        bg_root: c(p.bg_root),
        bg_panel: c(p.bg_panel),
        bg_panel_alt: c(p.bg_panel_alt),
        bg_elevated: c(p.bg_elevated),
        bg_hover: c(p.bg_hover),
        bg_active: c(p.bg_active),
        tab_active_bg: c(p.tab_active_bg),
        tab_active_border: c(p.tab_active_border),
        border_subtle: c(p.border_subtle),
        border_strong: c(p.border_strong),
        text_primary: c(p.text_primary),
        text_secondary: c(p.text_secondary),
        text_muted: c(p.text_muted),
        accent: c(p.accent),
        accent_hover: c(p.accent_hover),
        accent_pressed: c(p.accent_pressed),
        term_bg: c(p.term_bg),
    }
}

/// The same push `apply_color_theme` does, without a config store.
fn apply(ui: &AppWindow, id: &str, dark: bool) {
    let custom = color_theme::Rgb(0x4a, 0x90, 0xe2);
    let (d, l) = color_theme::palettes(id, custom);
    ui.set_theme_palette_dark(palette(&d));
    ui.set_theme_palette_light(palette(&l));
    ui.set_color_theme(id.into());
    ui.set_skin(color_theme::skin_for(id));
    ui.set_dark_mode(dark);
}

fn frame(window: &MinimalSoftwareWindow, name: &str) {
    // Let the modal fade and colour transitions settle.
    for _ in 0..6 {
        std::thread::sleep(std::time::Duration::from_millis(50));
        slint::platform::update_timers_and_animations();
    }
    let mut pixels = vec![slint::Rgb8Pixel::default(); (W * H) as usize];
    window.request_redraw();
    window.draw_if_needed(|r| {
        r.render(&mut pixels, W as usize);
    });
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/theme-qa");
    std::fs::create_dir_all(&dir).unwrap();
    let bytes: Vec<u8> = pixels.iter().flat_map(|p| [p.r, p.g, p.b]).collect();
    image::save_buffer(dir.join(name), &bytes, W, H, image::ColorType::Rgb8).unwrap();
}

fn pane(active: &str) -> PaneInfo {
    PaneInfo {
        id: 0,
        x: 0.0,
        y: 0.0,
        w: W as f32,
        h: H as f32,
        active_id: active.into(),
        focused: true,
        reserve_right: 0.0,
        tabs: ModelRc::from(Rc::new(VecModel::from(vec![
            tab("welcome", "New tab", "welcome", false),
            tab("t1", "prod-web-01", "terminal", true),
        ]))),
    }
}

#[test]
fn theme_qa_frames() {
    std::thread::spawn(|| {
        let window = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        slint::platform::set_platform(Box::new(Backend(window.clone()))).unwrap();
        let ui = AppWindow::new().unwrap();

        ui.set_terminals(ModelRc::from(Rc::new(VecModel::from(vec![terminal_state()]))));
        ui.set_tabs(ModelRc::from(Rc::new(VecModel::from(vec![
            tab("welcome", "New tab", "welcome", false),
            tab("t1", "prod-web-01", "terminal", true),
        ]))));
        let panes = Rc::new(VecModel::from(vec![pane("t1")]));
        ui.set_panes(ModelRc::from(panes.clone()));
        ui.set_active_tab_id("t1".into());
        ui.set_dock_central_x(0.0);
        ui.set_dock_central_y(0.0);
        ui.set_dock_central_w(W as f32);
        ui.set_dock_central_h(H as f32);
        ui.show().unwrap();
        window.set_size(slint::PhysicalSize::new(W, H));

        let skins = [
            ("default", "default"),
            ("signal", "signal-room"),
            ("aurora", "aurora-ink"),
            ("chrome", "liquid-chrome"),
        ];
        for (skin, id) in skins {
            for dark in [true, false] {
                let mode = if dark { "dark" } else { "light" };
                apply(&ui, id, dark);
                ui.set_interface_open(false);
                ui.set_dialog_open(false);
                panes.set_row_data(0, pane("t1"));
                frame(&window, &format!("{skin}-{mode}-1-terminal.png"));
                panes.set_row_data(0, pane("welcome"));
                frame(&window, &format!("{skin}-{mode}-2-welcome.png"));
                panes.set_row_data(0, pane("t1"));
                for page in ["wallpaper", "font", "sidebar", "term-colors", "connection"] {
                    ui.set_interface_start_page(page.into());
                    ui.set_interface_open(true);
                    frame(&window, &format!("{skin}-{mode}-3-settings-{page}.png"));
                }
                ui.set_interface_open(false);
                ui.set_dialog_open(true);
                frame(&window, &format!("{skin}-{mode}-4-session-dialog.png"));
                ui.set_dialog_open(false);
            }
        }
    })
    .join()
    .unwrap();
}

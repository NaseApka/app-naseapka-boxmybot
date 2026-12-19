//! Tray icon (SPEC.md §Běh na pozadí s ikonou) with the `tray`
//! feature. States and menu items are plain code tested without a
//! display; `system` talks to the system and lives in the core process.

use crate::i18n::{tr, tr_args};

/// Icon state shown in the tray. The app adds its own states and their
/// icons in `assets/media/tray/<state>.png`; the skeleton ships `normal` and `error`.
/// `Attention`: a request waits for the user (spec ui/R6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TrayState {
    #[default]
    Normal,
    Attention,
    /// The user stopped all work (`ui/R14`).
    Stopped,
    Error,
}

/// What the icon and its menu show besides the state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MenuInfo {
    /// The menu offers Pokračovat instead of Zastavit práci.
    pub stopped: bool,
    /// Open connections of agents (`ui/R13`).
    pub connected: usize,
    /// Linux runs or starts, so it can be stopped.
    pub linux: bool,
}

static INFO: std::sync::Mutex<MenuInfo> = std::sync::Mutex::new(MenuInfo {
    stopped: false,
    connected: 0,
    linux: false,
});

/// Returns whether it changed; then call `system::refresh`.
pub fn set_menu_info(info: MenuInfo) -> bool {
    let mut old = INFO.lock().unwrap_or_else(|e| e.into_inner());
    std::mem::replace(&mut *old, info) != info
}

fn info() -> MenuInfo {
    *INFO.lock().unwrap_or_else(|e| e.into_inner())
}

fn work_stopped() -> bool {
    info().stopped
}

/// "Připojení agenti: 2", when there is any.
fn connected_text(info: MenuInfo) -> Option<String> {
    (info.connected > 0).then(|| tr_args("activity-connected", &[("count", info.connected.into())]))
}

/// The tooltip of the icon: the state and the connected agents.
pub fn tooltip(state: TrayState, info: MenuInfo) -> String {
    let mut text = state.tooltip();
    if let Some(connected) = connected_text(info) {
        text.push('\n');
        text.push_str(&connected);
    }
    text
}

/// A line of the icon menu, top to bottom.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuLine {
    /// Only tells something, cannot be clicked.
    Text(String),
    Command(MenuCommand),
}

pub fn menu(info: MenuInfo) -> Vec<MenuLine> {
    let commands = MenuCommand::ALL
        .into_iter()
        .filter(|c| info.linux || *c != MenuCommand::StopLinux)
        .map(MenuLine::Command);
    connected_text(info)
        .map(MenuLine::Text)
        .into_iter()
        .chain(commands)
        .collect()
}

/// Draws the connected agents indicator at the bottom left.
#[cfg(feature = "tray")]
fn draw_connected(rgba: &mut [u8], width: u32, height: u32) {
    let size = width.min(height) as f32;
    let radius = size * 0.17;
    let (cx, cy) = (radius + size * 0.06, height as f32 - radius - size * 0.06);
    #[cfg(target_os = "macos")]
    let (dot, border) = ([0, 0, 0, 255], [0, 0, 0, 0]);
    #[cfg(not(target_os = "macos"))]
    let (dot, border) = ([0x2e, 0xcc, 0x71, 0xff], [0xff, 0xff, 0xff, 0xff]);
    for (i, pixel) in rgba.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let (x, y) = (i as u32 % width, i as u32 / width);
        let distance = (x as f32 + 0.5 - cx).hypot(y as f32 + 0.5 - cy);
        if distance <= radius {
            *pixel = dot;
        } else if distance <= radius + size * 0.06 {
            // Sets it apart from the picture under it.
            *pixel = border;
        }
    }
}

impl TrayState {
    /// Tooltip text next to the app name.
    pub fn tooltip(self) -> String {
        match self {
            TrayState::Normal => crate::DISPLAY_NAME.to_owned(),
            TrayState::Stopped => tr_args("tray-stopped", &[("app", crate::DISPLAY_NAME.into())]),
            TrayState::Attention => {
                tr_args("tray-attention", &[("app", crate::DISPLAY_NAME.into())])
            }
            TrayState::Error => tr_args("tray-error", &[("app", crate::DISPLAY_NAME.into())]),
        }
    }
}

/// Items of the icon menu, top to bottom. The app adds its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuCommand {
    Open,
    /// Zastavit práci, or Pokračovat after it (`ui/R14`).
    StopWork,
    /// Vypnout Linux (`sandbox/R11`).
    StopLinux,
    Quit,
}

impl MenuCommand {
    pub const ALL: [MenuCommand; 4] = [
        MenuCommand::Open,
        MenuCommand::StopWork,
        MenuCommand::StopLinux,
        MenuCommand::Quit,
    ];

    pub fn id(self) -> &'static str {
        match self {
            MenuCommand::Open => "open",
            MenuCommand::StopWork => "stop-work",
            MenuCommand::StopLinux => "stop-linux",
            MenuCommand::Quit => "quit",
        }
    }

    pub fn label(self) -> String {
        match self {
            MenuCommand::Open => tr("tray-open"),
            MenuCommand::StopWork if work_stopped() => tr("tray-resume"),
            MenuCommand::StopWork => tr("tray-stop-work"),
            MenuCommand::StopLinux => tr("tray-stop-linux"),
            MenuCommand::Quit => tr("tray-quit"),
        }
    }

    /// Colored mark next to the label: the native menu has no red text, so
    /// Zastavit práci gets a red square and Pokračovat a green triangle.
    #[cfg(feature = "tray")]
    pub fn icon_png(self) -> Option<&'static [u8]> {
        match self {
            MenuCommand::StopWork if work_stopped() => {
                Some(include_bytes!("../assets/media/tray/menu-resume.png"))
            }
            MenuCommand::StopWork => Some(include_bytes!("../assets/media/tray/menu-stop.png")),
            _ => None,
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|command| command.id() == id)
    }
}

#[cfg(all(feature = "tray", target_os = "macos"))]
fn icon_bytes(state: TrayState) -> &'static [u8] {
    match state {
        TrayState::Normal => include_bytes!("../assets/media/tray/macos/normal.png"),
        TrayState::Attention => include_bytes!("../assets/media/tray/macos/attention.png"),
        TrayState::Stopped => include_bytes!("../assets/media/tray/macos/stopped.png"),
        TrayState::Error => include_bytes!("../assets/media/tray/macos/error.png"),
    }
}

#[cfg(all(feature = "tray", not(target_os = "macos")))]
fn icon_bytes(state: TrayState) -> &'static [u8] {
    match state {
        TrayState::Normal => include_bytes!("../assets/media/tray/normal.png"),
        TrayState::Attention => include_bytes!("../assets/media/tray/attention.png"),
        TrayState::Stopped => include_bytes!("../assets/media/tray/stopped.png"),
        TrayState::Error => include_bytes!("../assets/media/tray/error.png"),
    }
}

/// The icon of the state as RGBA pixels, width and height.
#[cfg(feature = "tray")]
pub fn rgba(state: TrayState) -> Result<(Vec<u8>, u32, u32), String> {
    let (mut rgba, width, height) = decode(icon_bytes(state))?;
    if info().connected > 0 {
        draw_connected(&mut rgba, width, height);
    }
    Ok((rgba, width, height))
}

/// A PNG as RGBA pixels, width and height.
#[cfg(feature = "tray")]
pub fn decode(bytes: &[u8]) -> Result<(Vec<u8>, u32, u32), String> {
    let mut reader = png::Decoder::new(std::io::Cursor::new(bytes))
        .read_info()
        .map_err(|e| e.to_string())?;
    let size = reader.output_buffer_size().ok_or("icon is too large")?;
    let mut buf = vec![0; size];
    let info = reader.next_frame(&mut buf).map_err(|e| e.to_string())?;
    if info.color_type != png::ColorType::Rgba || info.bit_depth != png::BitDepth::Eight {
        return Err("icon must be an 8-bit RGBA PNG".into());
    }
    buf.truncate(info.buffer_size());
    Ok((buf, info.width, info.height))
}

/// RGBA to ARGB in network byte order, as StatusNotifierItem wants it.
pub fn rgba_to_argb(rgba: &[u8]) -> Vec<u8> {
    rgba.as_chunks::<4>()
        .0
        .iter()
        .flat_map(|&[r, g, b, a]| [a, r, g, b])
        .collect()
}

#[cfg(all(core_process, windows))]
pub mod sender {
    //! Who the notifications on Windows come from: without the registration
    //! they need somebody else's identity, e.g. Windows PowerShell.

    use std::io::{self, ErrorKind};
    use std::sync::OnceLock;

    use tauri_winrt_notification::Toast;
    use winreg::RegKey;
    use winreg::enums::HKEY_CURRENT_USER;

    use crate::i18n::tr_args;
    use crate::paths::{self, Kind};

    const IDS_KEY: &str = r"Software\Classes\AppUserModelId";
    const ICON_FILE: &str = "notification-icon.png";

    fn own_id() -> String {
        format!("cz.naseapka.{}", crate::APP_NAME)
    }

    /// Registers the app once per process; PowerShell when that fails.
    pub fn id() -> &'static str {
        static ID: OnceLock<String> = OnceLock::new();
        ID.get_or_init(|| match register() {
            Ok(()) => own_id(),
            Err(e) => {
                crate::events::warning("notifications", "register-sender-failed")
                    .detail(e)
                    .send();
                Toast::POWERSHELL_APP_ID.to_owned()
            }
        })
    }

    fn register() -> Result<(), String> {
        let icon = paths::ensure(Kind::LocalData)
            .map_err(|e| e.to_string())?
            .join(ICON_FILE);
        std::fs::write(&icon, include_bytes!("../assets/media/app.png"))
            .map_err(|e| e.to_string())?;
        let write = || -> io::Result<()> {
            let (key, _) = RegKey::predef(HKEY_CURRENT_USER)
                .create_subkey(format!(r"{IDS_KEY}\{}", own_id()))?;
            key.set_value("DisplayName", &crate::DISPLAY_NAME)?;
            key.set_value("IconUri", &icon.as_os_str())
        };
        write().map_err(|e| e.to_string())
    }

    /// Removes the registration; a missing one is not an error.
    pub fn unregister() -> Result<(), String> {
        let key = format!(r"{IDS_KEY}\{}", own_id());
        match RegKey::predef(HKEY_CURRENT_USER).delete_subkey_all(key) {
            Err(e) if e.kind() != ErrorKind::NotFound => Err(tr_args(
                "notifications-cleanup-failed",
                &[("reason", e.to_string().into())],
            )),
            _ => Ok(()),
        }
    }
}

#[cfg(all(core_process, any(windows, target_os = "macos")))]
pub mod system {
    //! Windows and macOS side: tray icon, menu and notifications.

    use std::cell::RefCell;
    use std::sync::Arc;

    use tray_icon::menu::{IconMenuItem, Menu, MenuEvent};
    use tray_icon::{
        Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
    };

    use super::{MenuCommand, MenuLine, TrayState};

    // TrayIcon is not Send: it lives on the thread of the core's event loop.
    thread_local! {
        static ICON: RefCell<Option<TrayIcon>> = const { RefCell::new(None) };
    }

    fn menu_icon(command: MenuCommand) -> Option<tray_icon::menu::Icon> {
        let (rgba, width, height) = super::decode(command.icon_png()?).ok()?;
        tray_icon::menu::Icon::from_rgba(rgba, width, height).ok()
    }

    fn icon(state: TrayState) -> Result<Icon, String> {
        let (rgba, width, height) = super::rgba(state)?;
        // macOS: drawn in double resolution, 36 px are 18 points (Retina).
        let scale = if cfg!(target_os = "macos") { 2.0 } else { 1.0 };
        Icon::from_rgba_with_scale(rgba, width, height, scale).map_err(|e| e.to_string())
    }

    fn menu() -> Result<Menu, String> {
        let menu = Menu::new();
        for line in super::menu(super::info()) {
            let item = match line {
                MenuLine::Text(text) => IconMenuItem::with_id("text", text, false, None, None),
                MenuLine::Command(command) => IconMenuItem::with_id(
                    command.id(),
                    command.label(),
                    true,
                    menu_icon(command),
                    None,
                ),
            };
            menu.append(&item).map_err(|e| e.to_string())?;
        }
        Ok(menu)
    }

    /// Creates the icon and menu. Call from the event loop thread.
    pub fn start(
        state: TrayState,
        on_command: impl Fn(MenuCommand) + Send + Sync + 'static,
    ) -> Result<(), String> {
        let on_command = Arc::new(on_command);
        #[cfg(target_os = "macos")]
        {
            let reopened = on_command.clone();
            crate::macos::on_reopen(move || reopened(MenuCommand::Open));
            if let Err(e) = crate::macos::start_notifications() {
                crate::events::error("notifications", "start-failed")
                    .detail(e)
                    .send();
            }
        }

        let builder = TrayIconBuilder::new()
            .with_menu(Box::new(menu()?))
            // On macOS a click opens the menu.
            .with_menu_on_left_click(cfg!(target_os = "macos"))
            .with_tooltip(super::tooltip(state, super::info()));
        #[cfg(target_os = "macos")]
        let builder = builder.with_icon_templated(icon(state)?);
        #[cfg(not(target_os = "macos"))]
        let builder = builder.with_icon(icon(state)?);
        let tray = builder.build().map_err(|e| e.to_string())?;
        ICON.with_borrow_mut(|slot| *slot = Some(tray));

        let on_click = on_command.clone();
        TrayIconEvent::set_event_handler(Some(move |event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
                && cfg!(windows)
            {
                on_click(MenuCommand::Open);
            }
        }));
        MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| {
            if let Some(command) = MenuCommand::from_id(event.id.as_ref()) {
                on_command(command);
            }
        })));
        Ok(())
    }

    /// Changes icon and tooltip by app state. Call from the event loop
    /// thread; other threads use `background::system::CoreHandle`.
    pub fn set_state(state: TrayState) -> Result<(), String> {
        let icon = icon(state)?;
        ICON.with_borrow(|slot| {
            let tray = slot.as_ref().ok_or("the icon is not running")?;
            #[cfg(target_os = "macos")]
            tray.set_icon_templated(Some(icon))
                .map_err(|e| e.to_string())?;
            #[cfg(not(target_os = "macos"))]
            tray.set_icon(Some(icon)).map_err(|e| e.to_string())?;
            tray.set_tooltip(Some(super::tooltip(state, super::info())))
                .map_err(|e| e.to_string())
        })
    }

    /// Shows the menu and tooltip in the current language.
    pub fn refresh(state: TrayState) -> Result<(), String> {
        let menu = menu()?;
        ICON.with_borrow(|slot| {
            if let Some(tray) = slot {
                tray.set_menu(Some(Box::new(menu)));
            }
        });
        set_state(state)
    }

    #[cfg(target_os = "macos")]
    pub use crate::macos::notify;

    /// System notification; `on_click` runs when the user clicks it.
    #[cfg(windows)]
    pub fn notify(
        title: &str,
        text: &str,
        on_click: impl Fn() + Send + 'static,
    ) -> Result<(), String> {
        use tauri_winrt_notification::Toast;
        Toast::new(super::sender::id())
            .title(title)
            .text1(text)
            .on_activated(move |_| {
                on_click();
                Ok(())
            })
            .show()
            .map_err(|e| e.to_string())
    }
}

#[cfg(all(core_process, target_os = "linux"))]
pub mod system {
    //! Linux side: StatusNotifierItem icon and freedesktop notifications over
    //! D-Bus. A desktop without the icon (GNOME without an extension) is not
    //! an error: the core runs on and the app opens from the app list.

    use std::cell::RefCell;
    use std::sync::Arc;

    use ksni::blocking::{Handle, TrayMethods};

    use super::{MenuCommand, MenuLine, TrayState};

    type OnCommand = Arc<dyn Fn(MenuCommand) + Send + Sync>;

    struct Tray {
        state: TrayState,
        on_command: OnCommand,
    }

    impl ksni::Tray for Tray {
        fn id(&self) -> String {
            crate::APP_NAME.to_owned()
        }

        fn title(&self) -> String {
            crate::APP_NAME.to_owned()
        }

        fn icon_pixmap(&self) -> Vec<ksni::Icon> {
            match super::rgba(self.state) {
                Ok((rgba, width, height)) => vec![ksni::Icon {
                    width: width as i32,
                    height: height as i32,
                    data: super::rgba_to_argb(&rgba),
                }],
                Err(e) => {
                    crate::events::error("tray", "load-icon-failed")
                        .detail(e)
                        .send();
                    vec![]
                }
            }
        }

        fn tool_tip(&self) -> ksni::ToolTip {
            ksni::ToolTip {
                title: self.state.tooltip(),
                description: super::connected_text(super::info()).unwrap_or_default(),
                ..Default::default()
            }
        }

        fn activate(&mut self, _x: i32, _y: i32) {
            (self.on_command)(MenuCommand::Open);
        }

        // Labels are read every time the menu opens: always the current language.
        fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
            super::menu(super::info())
                .into_iter()
                .map(|line| match line {
                    MenuLine::Text(text) => ksni::menu::StandardItem {
                        label: text.replace('_', "__"),
                        enabled: false,
                        ..Default::default()
                    }
                    .into(),
                    MenuLine::Command(command) => ksni::menu::StandardItem {
                        label: command.label().replace('_', "__"),
                        icon_data: command.icon_png().map(<[u8]>::to_vec).unwrap_or_default(),
                        activate: Box::new(move |tray: &mut Self| (tray.on_command)(command)),
                        ..Default::default()
                    }
                    .into(),
                })
                .collect()
        }

        // The panel may come back later (a restarted desktop shell).
        fn watcher_offline(&self, _reason: ksni::OfflineReason) -> bool {
            true
        }
    }

    thread_local! {
        static ICON: RefCell<Option<Handle<Tray>>> = const { RefCell::new(None) };
    }

    /// Registers the icon on the session bus. It shows up whenever a panel
    /// that shows icons runs; fails only without the session bus.
    pub fn start(
        state: TrayState,
        on_command: impl Fn(MenuCommand) + Send + Sync + 'static,
    ) -> Result<(), String> {
        let tray = Tray {
            state,
            on_command: Arc::new(on_command),
        };
        let handle = tray
            .assume_sni_available(true)
            .spawn()
            .map_err(|e| e.to_string())?;
        ICON.with_borrow_mut(|slot| *slot = Some(handle));
        Ok(())
    }

    /// Changes icon and tooltip by app state. Call from the core loop thread.
    pub fn set_state(state: TrayState) -> Result<(), String> {
        ICON.with_borrow(|slot| {
            let handle = slot.as_ref().ok_or("the icon is not running")?;
            handle
                .update(|tray| tray.state = state)
                .ok_or_else(|| "the icon service has ended".to_owned())
        })
    }

    /// Shows the menu and tooltip in the current language.
    pub fn refresh(state: TrayState) -> Result<(), String> {
        set_state(state)
    }

    /// Desktop notification; `on_click` runs when the user clicks it.
    pub fn notify(
        title: &str,
        text: &str,
        on_click: impl Fn() + Send + 'static,
    ) -> Result<(), String> {
        let shown = notify_rust::Notification::new()
            .appname(crate::APP_NAME)
            .summary(title)
            .body(text)
            .action("default", &crate::i18n::tr("tray-open"))
            .show()
            .map_err(|e| e.to_string())?;
        // Blocks until the notification is clicked or closed.
        std::thread::spawn(move || {
            shown.wait_for_action(|action| {
                if action == "default" {
                    on_click();
                }
            });
        });
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_ids_are_unique_and_resolve_back() {
        for command in MenuCommand::ALL {
            assert_eq!(MenuCommand::from_id(command.id()), Some(command));
        }
        assert_eq!(MenuCommand::from_id("nope"), None);
    }

    /// U-35, spec ui.md §Ikona.
    #[test]
    fn menu_shows_connected_agents_and_linux_only_when_it_runs() {
        let quiet = MenuInfo::default();
        assert_eq!(tooltip(TrayState::Normal, quiet), crate::DISPLAY_NAME);
        assert!(!menu(quiet).contains(&MenuLine::Command(MenuCommand::StopLinux)));
        assert!(matches!(
            menu(quiet)[0],
            MenuLine::Command(MenuCommand::Open)
        ));
        let busy = MenuInfo {
            connected: 3,
            linux: true,
            ..quiet
        };
        assert!(matches!(&menu(busy)[0], MenuLine::Text(t) if t.contains('3')));
        assert!(menu(busy).contains(&MenuLine::Command(MenuCommand::StopLinux)));
        assert!(tooltip(TrayState::Error, busy).contains('3'));
    }

    #[cfg(feature = "tray")]
    #[test]
    fn connected_mark_is_at_the_bottom_left() {
        let mut rgba = vec![0; 32 * 32 * 4];
        draw_connected(&mut rgba, 32, 32);
        let alpha = |x: usize, y: usize| rgba[(y * 32 + x) * 4 + 3];
        assert_eq!(alpha(7, 24), 0xff);
        for (x, y) in [(7, 4), (24, 4), (24, 24)] {
            assert_eq!(alpha(x, y), 0, "{x} {y}");
        }
    }

    #[test]
    fn error_tooltip_differs() {
        assert_ne!(TrayState::Normal.tooltip(), TrayState::Error.tooltip());
    }

    #[test]
    fn argb_moves_alpha_first() {
        assert_eq!(
            rgba_to_argb(&[1, 2, 3, 4, 5, 6, 7, 8]),
            [4, 1, 2, 3, 8, 5, 6, 7]
        );
    }

    #[test]
    fn shipped_icons_are_png() {
        for bytes in [
            include_bytes!("../assets/media/tray/normal.png").as_slice(),
            include_bytes!("../assets/media/tray/error.png").as_slice(),
            include_bytes!("../assets/media/tray/attention.png").as_slice(),
            include_bytes!("../assets/media/tray/stopped.png").as_slice(),
            include_bytes!("../assets/media/tray/menu-stop.png").as_slice(),
            include_bytes!("../assets/media/tray/menu-resume.png").as_slice(),
            include_bytes!("../assets/media/tray/macos/normal.png").as_slice(),
            include_bytes!("../assets/media/tray/macos/attention.png").as_slice(),
            include_bytes!("../assets/media/tray/macos/stopped.png").as_slice(),
            include_bytes!("../assets/media/tray/macos/error.png").as_slice(),
        ] {
            assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n");
        }
    }
}

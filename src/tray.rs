//! Tray icon (SPEC.md §Běh na pozadí s ikonou), Windows only with the `tray`
//! feature. States and menu items are plain code tested without a display;
//! `system` talks to Windows and lives in the core process.

use crate::i18n::{tr, tr_args};

/// Icon state shown in the tray. The app adds its own states and their
/// icons in `assets/tray/<state>.png`; the skeleton ships `normal` and `error`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TrayState {
    #[default]
    Normal,
    Error,
}

impl TrayState {
    /// Tooltip text next to the app name.
    pub fn tooltip(self) -> String {
        match self {
            TrayState::Normal => crate::DISPLAY_NAME.to_owned(),
            TrayState::Error => tr_args("tray-error", &[("app", crate::DISPLAY_NAME.into())]),
        }
    }
}

/// Items of the icon menu, top to bottom. The app adds its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuCommand {
    Open,
    Quit,
}

impl MenuCommand {
    pub const ALL: [MenuCommand; 2] = [MenuCommand::Open, MenuCommand::Quit];

    pub fn id(self) -> &'static str {
        match self {
            MenuCommand::Open => "open",
            MenuCommand::Quit => "quit",
        }
    }

    pub fn label(self) -> String {
        match self {
            MenuCommand::Open => tr("tray-open"),
            MenuCommand::Quit => tr("tray-quit"),
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|command| command.id() == id)
    }
}

#[cfg(all(windows, feature = "tray"))]
pub mod system {
    //! Windows side: tray icon, menu and toast notifications.

    use std::cell::RefCell;
    use std::sync::Arc;

    use tray_icon::menu::{Menu, MenuEvent, MenuItem};
    use tray_icon::{
        Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
    };

    use super::{MenuCommand, TrayState};

    // TrayIcon is not Send: it lives on the thread of the core's event loop.
    thread_local! {
        static ICON: RefCell<Option<TrayIcon>> = const { RefCell::new(None) };
        static ITEMS: RefCell<Vec<MenuItem>> = const { RefCell::new(Vec::new()) };
    }

    fn icon_bytes(state: TrayState) -> &'static [u8] {
        match state {
            TrayState::Normal => include_bytes!("../assets/tray/normal.png"),
            TrayState::Error => include_bytes!("../assets/tray/error.png"),
        }
    }

    fn icon(state: TrayState) -> Result<Icon, String> {
        let mut reader = png::Decoder::new(std::io::Cursor::new(icon_bytes(state)))
            .read_info()
            .map_err(|e| e.to_string())?;
        let size = reader.output_buffer_size().ok_or("icon is too large")?;
        let mut buf = vec![0; size];
        let info = reader.next_frame(&mut buf).map_err(|e| e.to_string())?;
        if info.color_type != png::ColorType::Rgba || info.bit_depth != png::BitDepth::Eight {
            return Err("icon must be an 8-bit RGBA PNG".into());
        }
        buf.truncate(info.buffer_size());
        Icon::from_rgba(buf, info.width, info.height).map_err(|e| e.to_string())
    }

    /// Creates the icon and menu. Call from the event loop thread.
    pub fn start(
        state: TrayState,
        on_command: impl Fn(MenuCommand) + Send + Sync + 'static,
    ) -> Result<(), String> {
        let menu = Menu::new();
        let items = MenuCommand::ALL
            .map(|command| MenuItem::with_id(command.id(), command.label(), true, None));
        for item in &items {
            menu.append(item).map_err(|e| e.to_string())?;
        }
        let tray = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(false)
            .with_tooltip(state.tooltip())
            .with_icon(icon(state)?)
            .build()
            .map_err(|e| e.to_string())?;
        ICON.with_borrow_mut(|slot| *slot = Some(tray));
        ITEMS.with_borrow_mut(|slot| *slot = items.into());

        let on_command = Arc::new(on_command);
        let on_click = on_command.clone();
        TrayIconEvent::set_event_handler(Some(move |event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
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
            tray.set_icon(Some(icon)).map_err(|e| e.to_string())?;
            tray.set_tooltip(Some(state.tooltip()))
                .map_err(|e| e.to_string())
        })
    }

    /// Shows the menu and tooltip in the current language.
    pub fn refresh(state: TrayState) -> Result<(), String> {
        ITEMS.with_borrow(|items| {
            for (item, command) in items.iter().zip(MenuCommand::ALL) {
                item.set_text(command.label());
            }
        });
        set_state(state)
    }

    /// System notification; `on_click` runs when the user clicks it.
    pub fn notify(
        title: &str,
        text: &str,
        on_click: impl Fn() + Send + 'static,
    ) -> Result<(), String> {
        use tauri_winrt_notification::Toast;
        Toast::new(Toast::POWERSHELL_APP_ID)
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

    #[test]
    fn error_tooltip_differs() {
        assert_ne!(TrayState::Normal.tooltip(), TrayState::Error.tooltip());
    }

    #[test]
    fn shipped_icons_are_png() {
        for bytes in [
            include_bytes!("../assets/tray/normal.png").as_slice(),
            include_bytes!("../assets/tray/error.png").as_slice(),
        ] {
            assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n");
        }
    }
}

//! Common look of the controls for the light and the dark theme (SPEC.md
//! §Vzhled ovládacích prvků). Change sizes and colours here, not per widget.

use eframe::egui;

/// Inner margin of buttons.
pub const BUTTON_PADDING: egui::Vec2 = egui::vec2(10.0, 5.0);
/// Lowest height of a control.
pub const CONTROL_HEIGHT: f32 = 24.0;

/// Space between irreversible actions and the others in a dialog.
pub const DANGER_GAP: f32 = 16.0;

/// Warning colour of the theme: error messages and irreversible actions.
pub fn danger(theme: egui::Theme) -> egui::Color32 {
    match theme {
        egui::Theme::Light => egui::Color32::from_rgb(0xb7, 0x1c, 0x1c),
        egui::Theme::Dark => egui::Color32::from_rgb(0xff, 0xa8, 0xa8),
    }
}

/// Button of an irreversible action: red text and frame on the usual fill.
/// Never the default for Enter.
pub fn danger_button<'a>(ui: &egui::Ui, text: &str) -> egui::Button<'a> {
    let color = ui.visuals().error_fg_color;
    egui::Button::new(egui::RichText::new(text).color(color))
        .stroke(egui::Stroke::new(1.5_f32, color))
}

/// Fill of the red Zastavit práci button (spec ui.md §Dialogy a vzhled),
/// the only own colour of a button; the text on it is white.
pub fn stop_fill(visuals: &egui::Visuals) -> egui::Color32 {
    if visuals.dark_mode {
        egui::Color32::from_rgb(0xd3, 0x2f, 0x2f)
    } else {
        egui::Color32::from_rgb(0xc6, 0x28, 0x28)
    }
}

/// Sets the style of both themes; the current one follows the settings.
pub fn apply(ctx: &egui::Context) {
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        ctx.style_mut_of(theme, |style| adjust(style, theme));
    }
}

fn adjust(style: &mut egui::Style, theme: egui::Theme) {
    style.spacing.button_padding = BUTTON_PADDING;
    style.spacing.interact_size.y = CONTROL_HEIGHT;
    style.visuals.error_fg_color = danger(theme);
    // The defaults of egui are hard to read (contrast under 3 : 1).
    style.visuals.weak_text_color = Some(match theme {
        egui::Theme::Light => egui::Color32::from_gray(0x5f),
        egui::Theme::Dark => egui::Color32::from_gray(0xb0),
    });
    if theme == egui::Theme::Light {
        style.visuals.hyperlink_color = egui::Color32::from_rgb(0x0b, 0x57, 0xa4);
        style.visuals.warn_fg_color = egui::Color32::from_rgb(0x8f, 0x47, 0x00);
    }
    // A solid scroll bar tells that the content goes on (U-13); egui's
    // floating one appears only under the mouse.
    style.spacing.scroll = egui::style::ScrollStyle::solid();
    let widgets = &mut style.visuals.widgets;
    // A visible frame tells what can be clicked.
    let frame = match theme {
        egui::Theme::Light => egui::Color32::from_gray(150),
        egui::Theme::Dark => egui::Color32::from_gray(110),
    };
    let fill = match theme {
        egui::Theme::Light => egui::Color32::from_gray(225),
        egui::Theme::Dark => egui::Color32::from_gray(70),
    };
    widgets.inactive.bg_stroke = egui::Stroke::new(1.0_f32, frame);
    widgets.inactive.weak_bg_fill = fill;
    widgets.inactive.bg_fill = fill;
    widgets.hovered.bg_stroke = egui::Stroke::new(1.5_f32, style.visuals.selection.stroke.color);
    widgets.active.bg_stroke = egui::Stroke::new(1.5_f32, style.visuals.selection.stroke.color);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_themes_get_framed_controls() {
        let ctx = egui::Context::default();
        apply(&ctx);
        for theme in [egui::Theme::Light, egui::Theme::Dark] {
            let style = ctx.style_of(theme);
            assert_eq!(style.spacing.button_padding, BUTTON_PADDING);
            assert!(style.spacing.interact_size.y >= CONTROL_HEIGHT);
            assert!(!style.spacing.scroll.floating, "{theme:?}");
            let inactive = style.visuals.widgets.inactive;
            assert!(inactive.bg_stroke.width >= 1.0, "{theme:?}");
            assert_ne!(inactive.weak_bg_fill, style.visuals.panel_fill, "{theme:?}");
        }
    }

    fn luminance(c: egui::Color32) -> f64 {
        let channel = |v: u8| {
            let v = f64::from(v) / 255.0;
            if v <= 0.040_45 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * channel(c.r()) + 0.7152 * channel(c.g()) + 0.0722 * channel(c.b())
    }

    fn contrast(a: egui::Color32, b: egui::Color32) -> f64 {
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn texts_are_readable_on_the_window_and_dialogs() {
        let ctx = egui::Context::default();
        apply(&ctx);
        for theme in [egui::Theme::Light, egui::Theme::Dark] {
            let visuals = &ctx.style_of(theme).visuals;
            for (name, color) in [
                ("text", visuals.text_color()),
                ("weak", visuals.weak_text_color()),
                ("link", visuals.hyperlink_color),
                ("warning", visuals.warn_fg_color),
                ("error", visuals.error_fg_color),
            ] {
                for background in [visuals.panel_fill, visuals.window_fill] {
                    let ratio = contrast(color, background);
                    assert!(ratio >= 4.5, "{theme:?} {name}: {ratio}");
                }
            }
        }
    }

    #[test]
    fn danger_is_the_warning_colour_and_readable_on_a_button() {
        let ctx = egui::Context::default();
        apply(&ctx);
        for theme in [egui::Theme::Light, egui::Theme::Dark] {
            let style = ctx.style_of(theme);
            assert_eq!(style.visuals.error_fg_color, danger(theme));
            let ratio = contrast(danger(theme), style.visuals.widgets.inactive.weak_bg_fill);
            assert!(ratio >= 4.5, "{theme:?}: {ratio}");
            // Only Zastavit práci is filled red (spec ui.md kritérium 14).
            assert_ne!(
                style.visuals.widgets.inactive.weak_bg_fill,
                stop_fill(&style.visuals)
            );
        }
    }
}

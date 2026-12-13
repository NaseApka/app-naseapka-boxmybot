//! Common look of the controls for the light and the dark theme (SPEC.md
//! §Vzhled ovládacích prvků). Change sizes and colours here, not per widget.

use eframe::egui;

/// Inner margin of buttons.
pub const BUTTON_PADDING: egui::Vec2 = egui::vec2(10.0, 5.0);
/// Lowest height of a control.
pub const CONTROL_HEIGHT: f32 = 24.0;

/// Sets the style of both themes; the current one follows the settings.
pub fn apply(ctx: &egui::Context) {
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        ctx.style_mut_of(theme, |style| adjust(style, theme));
    }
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

fn adjust(style: &mut egui::Style, theme: egui::Theme) {
    style.spacing.button_padding = BUTTON_PADDING;
    style.spacing.interact_size.y = CONTROL_HEIGHT;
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
            let inactive = style.visuals.widgets.inactive;
            assert!(inactive.bg_stroke.width >= 1.0, "{theme:?}");
            assert_ne!(inactive.weak_bg_fill, style.visuals.panel_fill, "{theme:?}");
        }
    }
}

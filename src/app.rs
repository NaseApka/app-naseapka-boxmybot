//! The window (eframe/egui). Default content is a placeholder for the app
//! to replace; keep logic in plain modules, not here.

use eframe::egui;

use crate::changelog::{self, Entry};

pub struct App {
    name: String,
    about_open: bool,
    changelog: Vec<Entry>,
}

impl App {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self {
            name: String::new(),
            about_open: false,
            changelog: changelog::entries(),
        }
    }

    fn about_window(&mut self, ctx: &egui::Context) {
        let mut open = self.about_open;
        egui::Window::new("O aplikaci")
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .show(ctx, |ui| {
                ui.heading(crate::APP_NAME);
                ui.label(format!("Verze {}", crate::VERSION));
                ui.hyperlink_to("Vytvořila NašeApka", "https://naseapka.cz");
                ui.separator();
                ui.strong("Co je nového");
                if self.changelog.is_empty() {
                    ui.label("Zatím žádné změny");
                }
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for entry in &self.changelog {
                        ui.label(format!("{}: {}", entry.kind.label(), entry.title));
                        ui.label(entry.text.as_str());
                        ui.add_space(6.0);
                    }
                });
            });
        self.about_open = open;
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("menu").show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui.button("O aplikaci").clicked() {
                    self.about_open = true;
                }
            });
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading(crate::APP_NAME);
            ui.horizontal(|ui| {
                ui.label("Jméno:");
                ui.text_edit_singleline(&mut self.name);
            });
            ui.label(crate::greeting(&self.name));
        });
        self.about_window(ctx);
    }
}

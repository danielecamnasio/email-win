#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
use eframe::egui::{self, Color32, RichText, Vec2};

#[derive(Default)]
struct Installer { page: usize, dark: bool, desktop: bool }

impl eframe::App for Installer {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        ctx.set_visuals(if self.dark { egui::Visuals::dark() } else { egui::Visuals::light() });
        let bg = if self.dark { Color32::from_rgb(22,22,25) } else { Color32::from_rgb(245,245,249) };
        let surface = if self.dark { Color32::from_rgb(38,38,43) } else { Color32::WHITE };
        egui::CentralPanel::default().frame(egui::Frame::new().fill(bg).inner_margin(28)).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("E-mail").strong().size(17.0));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { ui.toggle_value(&mut self.dark, "Tema scuro"); });
            });
            ui.add_space(28.0);
            ui.label(RichText::new(["Installa E-mail", "Personalizza", "Pronto per installare"][self.page]).size(34.0).strong());
            ui.label("SamMail · Anteprima installer");
            ui.add_space(24.0);
            egui::Frame::new().fill(surface).corner_radius(24).inner_margin(24).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                match self.page {
                    0 => { ui.label(RichText::new("Benvenuto").size(23.0).strong()); ui.label("Configura E-mail sul tuo PC Windows."); }
                    1 => { ui.checkbox(&mut self.desktop, "Crea un collegamento sul desktop"); ui.label("Installazione per utente corrente (prevista)."); }
                    _ => { ui.label("Questa è un'anteprima grafica. Nessun file verrà installato."); }
                }
            });
            ui.add_space(20.0);
            ui.add(egui::ProgressBar::new((self.page+1) as f32 / 3.0).fill(Color32::from_rgb(45,105,235)));
            ui.add_space(20.0);
            ui.horizontal(|ui| {
                if ui.add_enabled(self.page > 0, egui::Button::new("Indietro").corner_radius(20)).clicked() { self.page -= 1; }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let label = if self.page == 2 { "Chiudi anteprima" } else { "Continua" };
                    if ui.add(egui::Button::new(RichText::new(label).color(Color32::WHITE)).fill(Color32::from_rgb(45,105,235)).corner_radius(22).min_size(Vec2::new(150.0,44.0))).clicked() {
                        if self.page == 2 { ctx.send_viewport_cmd(egui::ViewportCommand::Close); } else { self.page += 1; }
                    }
                });
            });
        });
    }
}
fn main() -> eframe::Result<()> {
    eframe::run_native("Installa E-mail", eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([620.0,450.0]).with_resizable(false),
        ..Default::default()
    }, Box::new(|_| Ok(Box::new(Installer::default()))))
}

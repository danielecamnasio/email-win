#![cfg_attr(target_os="windows", windows_subsystem="windows")]
use eframe::egui::{self, Color32, RichText, Vec2};
const MAIL: [(&str,&str,&str);5] = [
 ("Samsung","Benvenuto in E-mail","Scopri la tua nuova casella di posta."),
 ("Andrea","Riunione di lunedì","Ti confermo la riunione di lunedì mattina."),
 ("Notizie","Le novità della settimana","Ecco una selezione delle ultime novità."),
 ("Marco","Documenti","Ti invio i documenti richiesti."),
 ("Calendario","Promemoria","Ricorda il prossimo appuntamento.")
];
struct App { dark:bool, folder:usize, selected:usize, search:String, compose:bool, to:String, subject:String, body:String, read:[bool;5] }
impl Default for App { fn default()->Self { Self {dark:false,folder:0,selected:0,search:String::new(),compose:false,to:String::new(),subject:String::new(),body:String::new(),read:[false;5]} } }
impl eframe::App for App {
 fn update(&mut self,ctx:&egui::Context,_:&mut eframe::Frame) {
 let bg=if self.dark {Color32::from_rgb(20,20,23)} else {Color32::from_rgb(245,245,249)};
 let surface=if self.dark {Color32::from_rgb(34,34,39)} else {Color32::WHITE};
 let blue=Color32::from_rgb(45,105,235);
 let mut v=if self.dark {egui::Visuals::dark()} else {egui::Visuals::light()};
 v.panel_fill=bg; v.selection.bg_fill=blue; v.widgets.inactive.corner_radius=12.into(); ctx.set_visuals(v);
 egui::SidePanel::left("folders").default_width(225.0).width_range(160.0..=360.0).resizable(true).frame(egui::Frame::new().fill(bg).inner_margin(16)).show(ctx,|ui|{
 ui.add_space(16.0); ui.heading(RichText::new("E-mail").size(34.0).strong()); ui.label("SamMail"); ui.add_space(24.0);
 if ui.add(egui::Button::new(RichText::new("+  Scrivi").color(Color32::WHITE)).fill(blue).corner_radius(22).min_size(Vec2::new(ui.available_width(),46.0))).clicked(){self.compose=true;}
 ui.add_space(22.0); ui.label(RichText::new("Account").weak());
 ui.label("Account dimostrativo"); ui.add_space(14.0);
 for (i,f) in ["Posta in arrivo","Preferiti","Inviati","Bozze","Spam","Cestino"].iter().enumerate(){
 if ui.add(egui::Button::new(*f).selected(self.folder==i).min_size(Vec2::new(ui.available_width(),38.0))).clicked(){self.folder=i;}
 }
 ui.separator(); ui.toggle_value(&mut self.dark,"Tema scuro");
 });
 egui::SidePanel::left("messages").default_width(340.0).width_range(220.0..=550.0).resizable(true).frame(egui::Frame::new().fill(bg).inner_margin(12)).show(ctx,|ui|{
 ui.add_space(20.0); ui.heading(RichText::new(["Posta in arrivo","Preferiti","Inviati","Bozze","Spam","Cestino"][self.folder]).size(25.0));
 ui.add_space(12.0); ui.add(egui::TextEdit::singleline(&mut self.search).hint_text("Cerca e-mail").desired_width(ui.available_width())); ui.add_space(16.0);
 egui::ScrollArea::vertical().show(ui,|ui|{
 if self.folder!=0 {ui.label("Nessun messaggio dimostrativo");return;}
 for (i,(sender,subject,body)) in MAIL.iter().enumerate(){
 if !format!("{sender} {subject} {body}").to_lowercase().contains(&self.search.to_lowercase()){continue;}
 let fill=if self.selected==i {if self.dark {Color32::from_rgb(39,55,80)} else {Color32::from_rgb(224,235,255)}} else {surface};
 let response=egui::Frame::new().fill(fill).corner_radius(18).inner_margin(14).show(ui,|ui|{
 ui.set_min_width(ui.available_width());
 ui.label(RichText::new(*sender).size(16.0).strong());
 ui.label(RichText::new(*subject).size(15.0).strong());
 ui.label(RichText::new(*body).weak());
 if !self.read[i] {ui.label(RichText::new("Non letto").color(blue).size(11.0));}
 }).response.interact(egui::Sense::click());
 if response.clicked(){self.selected=i;self.read[i]=true;} ui.add_space(5.0);
 }
 });
 });
 egui::CentralPanel::default().frame(egui::Frame::new().fill(bg).inner_margin(18)).show(ctx,|ui|{
 ui.add_space(20.0);
 egui::Frame::new().fill(surface).corner_radius(24).inner_margin(24).show(ui,|ui|{
 ui.set_min_height((ui.available_height()-25.0).max(100.0));
 if self.folder!=0 {ui.heading("Nessun messaggio selezionato");return;}
 let (sender,subject,body)=MAIL[self.selected];
 ui.heading(RichText::new(subject).size(28.0));ui.add_space(20.0);
 ui.label(RichText::new(sender).strong().size(17.0));ui.label("A: me · Oggi");ui.separator();ui.add_space(22.0);ui.label(RichText::new(body).size(17.0));
 ui.add_space(30.0);if ui.button("Rispondi").clicked(){self.to=sender.into();self.subject=format!("Re: {subject}");self.compose=true;}
 });
 });
 if self.compose {let mut open=true;egui::Window::new("Nuovo messaggio").open(&mut open).default_width(500.0).show(ctx,|ui|{
 ui.label("A");ui.text_edit_singleline(&mut self.to);ui.label("Oggetto");ui.text_edit_singleline(&mut self.subject);ui.add(egui::TextEdit::multiline(&mut self.body).desired_rows(12).desired_width(f32::INFINITY));ui.label("Anteprima grafica: invio non disponibile.");
 });self.compose=open;}
 }
}
fn main()->eframe::Result<()> {eframe::run_native("E-mail — Anteprima One UI",eframe::NativeOptions{viewport:egui::ViewportBuilder::default().with_inner_size([1180.0,760.0]).with_min_inner_size([900.0,540.0]),..Default::default()},Box::new(|_|Ok(Box::new(App::default()))))}

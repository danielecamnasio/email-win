#![cfg_attr(target_os="windows", windows_subsystem="windows")]
use eframe::egui::{self, Color32, RichText, Vec2};
// Original vector icons inspired by rounded One UI geometry.
fn icon(ui: &mut egui::Ui, kind: usize) {
 let (r,_) = ui.allocate_exact_size(Vec2::splat(22.0),egui::Sense::hover());
 let p=ui.painter(); let s=egui::Stroke::new(1.7,ui.visuals().text_color());
 let pt=|x:f32,y:f32| r.min+Vec2::new(x,y);
 match kind {
 0 => {p.rect_stroke(egui::Rect::from_min_max(pt(2.,5.),pt(20.,18.)),4,s,egui::StrokeKind::Inside);p.line_segment([pt(3.,6.),pt(11.,12.)],s);p.line_segment([pt(11.,12.),pt(19.,6.)],s);}
 1 => {let pts=(0..10).map(|i|{let a=i as f32*std::f32::consts::PI/5.-std::f32::consts::FRAC_PI_2;let d=if i%2==0{9.}else{4.};pt(11.+a.cos()*d,11.+a.sin()*d)}).collect();p.add(egui::Shape::closed_line(pts,s));}
 2 => {p.add(egui::Shape::closed_line(vec![pt(2.,4.),pt(20.,2.),pt(15.,20.),pt(10.,12.)],s));p.line_segment([pt(10.,12.),pt(20.,2.)],s);}
 3 => {p.rect_stroke(egui::Rect::from_min_max(pt(4.,2.),pt(18.,20.)),3,s,egui::StrokeKind::Inside);for y in [8.,12.,16.]{p.line_segment([pt(7.,y),pt(15.,y)],s);}}
 4 => {p.circle_stroke(pt(11.,11.),9.,s);p.line_segment([pt(11.,5.),pt(11.,12.)],s);p.circle_filled(pt(11.,16.),1.,s.color);}
 _ => {p.rect_stroke(egui::Rect::from_min_max(pt(5.,6.),pt(17.,20.)),3,s,egui::StrokeKind::Inside);p.line_segment([pt(2.,5.),pt(20.,5.)],s);p.line_segment([pt(8.,2.),pt(14.,2.)],s);}
 }
}
const MAIL: [(&str,&str,&str);5] = [
 ("Samsung","Benvenuto in E-mail","Scopri la tua nuova casella di posta."),
 ("Andrea","Riunione di lunedì","Ti confermo la riunione di lunedì mattina."),
 ("Notizie","Le novità della settimana","Ecco una selezione delle ultime novità."),
 ("Marco","Documenti","Ti invio i documenti richiesti."),
 ("Calendario","Promemoria","Ricorda il prossimo appuntamento.")
];
struct App { dark:bool, folder:usize, selected:usize, search:String, compose:bool, to:String, subject:String, body:String, read:[bool;5], settings:bool, starred:[bool;5], deleted:[bool;5], spam:[bool;5] }
impl Default for App { fn default()->Self { Self {dark:false,folder:0,selected:0,search:String::new(),compose:false,to:String::new(),subject:String::new(),body:String::new(),read:[false;5],settings:false,starred:[false;5],deleted:[false;5],spam:[false;5]} } }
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
 ui.horizontal(|ui| { icon(ui,i); if ui.add(egui::Button::new(*f).selected(self.folder==i).min_size(Vec2::new(ui.available_width(),38.0))).clicked(){self.folder=i;} });
 }
 ui.separator(); if ui.button("⚙  Impostazioni").clicked(){self.settings=true;} ui.toggle_value(&mut self.dark,"Tema scuro");
 });
 egui::SidePanel::left("messages").default_width(340.0).width_range(220.0..=550.0).resizable(true).frame(egui::Frame::new().fill(bg).inner_margin(12)).show(ctx,|ui|{
 ui.add_space(20.0); ui.heading(RichText::new(["Posta in arrivo","Preferiti","Inviati","Bozze","Spam","Cestino"][self.folder]).size(25.0));
 ui.add_space(12.0); ui.add(egui::TextEdit::singleline(&mut self.search).hint_text("Cerca e-mail").desired_width(ui.available_width())); ui.add_space(16.0);
 egui::ScrollArea::vertical().show(ui,|ui|{
 if matches!(self.folder,2|3) {ui.label("Nessun messaggio dimostrativo");return;}
 for (i,(sender,subject,body)) in MAIL.iter().enumerate(){
 if !match self.folder {0=>!self.deleted[i]&&!self.spam[i],1=>self.starred[i]&&!self.deleted[i]&&!self.spam[i],4=>self.spam[i]&&!self.deleted[i],5=>self.deleted[i],_=>false}{continue;}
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
 if !match self.folder {0=>!self.deleted[self.selected]&&!self.spam[self.selected],1=>self.starred[self.selected]&&!self.deleted[self.selected]&&!self.spam[self.selected],4=>self.spam[self.selected]&&!self.deleted[self.selected],5=>self.deleted[self.selected],_=>false} {ui.heading("Nessun messaggio selezionato");return;}
 let (sender,subject,body)=MAIL[self.selected];
 ui.horizontal_wrapped(|ui| { if ui.button(if self.starred[self.selected] {"★"} else {"☆"}).on_hover_text("Preferiti").clicked(){self.starred[self.selected]=!self.starred[self.selected];} if ui.button(if self.deleted[self.selected] {"Ripristina"} else {"Cestino"}).clicked(){self.deleted[self.selected]=!self.deleted[self.selected];} if ui.button(if self.spam[self.selected] {"Non spam"} else {"Spam"}).clicked(){self.spam[self.selected]=!self.spam[self.selected];} }); ui.heading(RichText::new(subject).size(28.0));ui.add_space(20.0);
 ui.label(RichText::new(sender).strong().size(17.0));ui.label("A: me · Oggi");ui.separator();ui.add_space(22.0);ui.label(RichText::new(body).size(17.0));
 ui.add_space(30.0);if ui.button("Rispondi").clicked(){self.to=sender.into();self.subject=format!("Re: {subject}");self.compose=true;}
 });
 });
 if self.settings {let mut open=true;egui::Window::new("Impostazioni").open(&mut open).show(ctx,|ui|{ui.heading("Aspetto");ui.toggle_value(&mut self.dark,"Tema scuro");ui.label("Le colonne si ridimensionano trascinando i separatori.");});self.settings=open;}
 if self.compose {let mut open=true;egui::Window::new("Nuovo messaggio").open(&mut open).default_width(500.0).show(ctx,|ui|{
 ui.label("A");ui.text_edit_singleline(&mut self.to);ui.label("Oggetto");ui.text_edit_singleline(&mut self.subject);ui.add(egui::TextEdit::multiline(&mut self.body).desired_rows(12).desired_width(f32::INFINITY));ui.label("Anteprima grafica: invio non disponibile.");
 });self.compose=open;}
 }
}
fn main()->eframe::Result<()> {eframe::run_native("E-mail — Anteprima One UI",eframe::NativeOptions{viewport:egui::ViewportBuilder::default().with_inner_size([1180.0,760.0]).with_min_inner_size([900.0,540.0]),..Default::default()},Box::new(|_|Ok(Box::new(App::default()))))}

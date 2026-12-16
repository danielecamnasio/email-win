//! Menus: drop-downs, right-click menus, the menus in them and drop-down lists, their items from the side the
//! interface's text starts on. egui puts every item at the left, whatever the language, so in
//! Arabic and Hebrew a menu's items were at its left and only its submenus' names at its right.
//! Every menu is opened through here; `tests::every_menu_is_mirrored` says where one isn't.

use egui::{InnerResponse, Popup, Response, Ui, WidgetText};

/// A column as wide as its widest item, each against the side the text starts on.
fn items() -> egui::Layout {
    egui::Layout::top_down_justified(if crate::i18n::current().rtl() { egui::Align::Max } else { egui::Align::Min })
}

/// One UI spacing shared by every popup, nested menu and combo box.
fn menu_style(style: &mut egui::Style) {
    egui::containers::menu::menu_style(style);
    style.spacing.menu_margin = egui::Margin::same(10);
    style.spacing.item_spacing = egui::vec2(8.0, 4.0);
    style.spacing.button_padding = egui::vec2(12.0, 5.0);
    style.spacing.interact_size.y = 32.0;
    style.spacing.icon_spacing = 8.0;
    style.visuals.menu_corner_radius = egui::CornerRadius::same(16);
    for w in [&mut style.visuals.widgets.inactive, &mut style.visuals.widgets.hovered, &mut style.visuals.widgets.active, &mut style.visuals.widgets.open] {
        w.corner_radius = egui::CornerRadius::same(12);
        w.expansion = 0.0;
    }
    style.visuals.widgets.open.weak_bg_fill = style.visuals.widgets.hovered.weak_bg_fill;
    style.visuals.widgets.open.bg_fill = style.visuals.widgets.hovered.bg_fill;
}

/// The menu `button` drops down ([`Popup::menu`]).
pub fn drop_down(button: &Response) -> Popup<'static> {
    Popup::menu(button).layout(items()).style(menu_style)
}

/// What a right click on `on` opens ([`Response::context_menu`]).
pub fn right_click(on: &Response, add: impl FnOnce(&mut Ui)) -> Option<InnerResponse<()>> {
    Popup::context_menu(on).layout(items()).style(menu_style).show(|ui| {
        // Compact context menu: never occupy the full height of the workspace.
        let max_height = (ui.ctx().content_rect().height() * 0.55).clamp(80.0, 420.0);
        egui::ScrollArea::vertical()
            .max_height(max_height)
            .auto_shrink([true, true])
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
            .show(ui, |ui| ui.with_layout(items(), add));
    })
}

/// Whether what `on` draws is lit: under the pointer, or what the right-click menu open is for
/// (the pointer is over the menu then, and nothing said whose it was).
pub fn lit(on: &Response) -> bool {
    on.hovered() || Popup::is_id_open(&on.ctx, Popup::default_response_id(on))
}

/// A menu within a menu ([`Ui::menu_button`]).
pub fn submenu<R>(ui: &mut Ui, label: impl Into<WidgetText>, add: impl FnOnce(&mut Ui) -> R) -> InnerResponse<Option<R>> {
    ui.scope(|ui| {
        menu_style(ui.style_mut());
        ui.menu_button(label.into(), |ui| {
            menu_style(ui.style_mut());
            ui.with_layout(items(), add).inner
        })
    }).inner
}

/// A drop-down list's choices, laid out as a menu's items are.
pub trait Choices {
    /// `ComboBox::show_ui`, the choices from the side the text starts on.
    fn show_choices<R>(self, ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> InnerResponse<Option<R>>;
}

impl Choices for egui::ComboBox<'_> {
    fn show_choices<R>(self, ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> InnerResponse<Option<R>> {
        self.show_ui(ui, |ui| {
            menu_style(ui.style_mut());
            ui.with_layout(items(), add).inner
        })
    }
}

#[cfg(test)]
mod tests {
    /// No menu or list is opened with egui's own calls, which leave its items at the left in Arabic and
    /// Hebrew.
    #[test]
    fn every_menu_is_mirrored() {
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let (mut dirs, mut wrong) = (vec![src], Vec::new());
        while let Some(dir) = dirs.pop() {
            for e in std::fs::read_dir(&dir).unwrap().flatten() {
                let path = e.path();
                if path.is_dir() {
                    dirs.push(path);
                } else if path.extension().is_some_and(|x| x == "rs") && !path.ends_with("look/menus.rs") && !path.ends_with("backstage/tests.rs") {
                    let text = std::fs::read_to_string(&path).unwrap();
                    for (n, line) in text.lines().enumerate() {
                        if ["Popup::menu(", "Popup::context_menu(", ".context_menu(", ".menu_button(", ".show_ui("].iter().any(|c| line.contains(c)) {
                            wrong.push(format!("{}:{}", path.display(), n + 1));
                        }
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "open these through crate::menus: {wrong:#?}");
    }
}

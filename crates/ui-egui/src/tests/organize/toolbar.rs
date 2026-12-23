//! Regression coverage for the fixed mail ribbon.
use super::*;

#[test]
fn fixed_toolbar_ignores_saved_customizations_and_right_click() {
    let (mut a, _) = app("fixed-toolbar");
    let ctx = egui::Context::default();
    let size = egui::vec2(1280.0, 800.0);
    for _ in 0..3 {
        frame(&ctx, &mut a, vec![]);
    }
    let buttons = |a: &mut MailApp| {
        let ribbon = a.ui.ribbon_rect.expect("visible ribbon");
        drawn_text(&ctx, a, size).into_iter()
            .filter(|d| ribbon.contains(d.rect.center()))
            .map(|d| d.text.clone()).collect::<Vec<_>>()
    };
    let original = buttons(&mut a);
    assert!(!original.is_empty());
    a.session.prefs.toolbars.insert("mail".into(), vec!["mail.delete".into()]);
    for _ in 0..3 { let _ = buttons(&mut a); }
    assert_eq!(buttons(&mut a), original);
    let at = a.ui.ribbon_rect.unwrap().center();
    click_at(&ctx, &mut a, at, egui::PointerButton::Secondary, Modifiers::NONE);
    frame(&ctx, &mut a, vec![]);
    assert!(!drawn_strings(&ctx, &mut a, size).iter().any(|t| t.contains("Customize toolbar")));
    assert!(a.ui.dialog.is_none());
}

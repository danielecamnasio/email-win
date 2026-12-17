# SamMail v0.2 — One UI roadmap

Baseline: tested Windows portable v0.1.1, beta build 9. Development branch: `beta` (merged from `ui`). Existing `ui-preview` remains a visual reference only; the app being restyled is `crates/ui-egui`.

## Milestones

- [x] Merge the tested beta into `ui` without rewriting branch history.
- [x] First design pass: palette, shared radius, typography, spacing, pill buttons.
- [x] First main window pass: separated rounded mail surfaces, larger title and compose action, search spacing.
- [x] First folder pane pass: row density, rounded hover and selection.
- [x] First message list pass: heading scale, row spacing and separators.
- [x] First reading and composition pass: subject and sender spacing, form spacing and control geometry.
- [x] First settings pass: card margins and navigation spacing.
- [x] First icon pass: rounded vector shapes and consistent stroke weight.
- [x] Merge the current One UI work into beta; continue development there.
- [ ] Verify Windows compilation and the mail regression suite on `beta`.
- [ ] Test screenshots and interaction of the actual client in light and dark modes, at narrow and wide window sizes and high DPI; verify resizable columns, keyboard focus and selection.
- [ ] Refine main toolbar to fully replace the Outlook-inspired appearance while preserving commands and shortcuts.
- [ ] Finalize the settings/account screens and provider logo treatment; keep existing account behavior intact.
- [ ] Review remaining dialog, compose, attachment and icon details against the One UI visual target.
- [ ] Approve final Windows build and promote v0.2 only after review.

The first pass is not the final restyle. The version remains 0.1.1 until a verified v0.2 is ready. The UI work has been merged into beta; main is unchanged.
- [x] Open settings and account management in a centered modal over the mail workspace (visual verification pending).

//! Settings › Instructions for OpenCode: persistent free-text instructions the model keeps in
//! mind across every session (the Claude "Instructions for Claude" analogue). Saved in
//! rune.settings as customInstructions; appended transparently to every ordinary prompt as a
//! clearly delimited block. Never overrides system safety, project rules (AGENTS.md), honesty,
//! or file-edit permissions. Empty = no custom instructions.

use opencode_ui::palette::{Pal, kit};
use opencode_ui::popup::PopupHost;
use rune::{El, Tx, col, text};
use rune_kit::TextInput;

use super::{header, page_with};
use crate::change_settings;
use crate::host::SettingsHost;

const TITLE: &str = "Instructions for OpenCode";
const DESCRIPTION: &str = "Instructions OpenCode keeps in mind across every chat. Appended transparently to your prompts; can't override system safety, project rules (AGENTS.md), honesty, or edit permissions. Leave empty to disable.";
const PLACEHOLDER: &str = "เช่น ตอบเป็นภาษาไทยเสมอ / ใช้คำศัพท์ใน GLOSSARY.md / อย่าแก้ไฟล์ใน prod ...";

/// Instructions page.
pub fn view<H: SettingsHost + PopupHost + 'static>(s: &H, p: &Pal) -> El {
    let field = TextInput::new(s.settings_pages().custom_instructions_scratch())
        .placeholder(PLACEHOLDER)
        .label(TITLE)
        .large()
        .width(None)
        .height(120.0)
        .on_edit::<H>(|h: &mut H| h.settings_pages_mut().custom_instructions_scratch_mut())
        .on_change::<H>(|h: &mut H, _tx: &mut Tx| {
            let v = h
                .settings_pages()
                .custom_instructions_scratch()
                .text
                .clone();
            change_settings(h, |x| x.custom_instructions = v);
        })
        .build(kit(p));
    let count = s.settings().custom_instructions.chars().count();
    let body = col().w_full().gap(12.0).child(field).child(
        text(format!("{count} ตัวอักษร"))
            .font(super::BODY)
            .color(p.muted),
    );
    page_with(
        p,
        "settings-instructions-page",
        header(p, TITLE, DESCRIPTION),
        body,
        true,
    )
}

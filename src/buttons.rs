use serenity::all::ButtonStyle;
use serenity::all::CreateButton;

// Button Creation
pub fn create_complete_button() -> CreateButton {
    CreateButton::new("task_complete")
        .label("✓ Complete")
        .style(ButtonStyle::Success)
}

pub fn create_repost_button() -> CreateButton {
    CreateButton::new("task_repost")
        .label("↻ Repost")
        .style(ButtonStyle::Secondary)
}

pub fn create_reopen_button() -> CreateButton {
    CreateButton::new("task_reopen")
        .label("↶ Reopen")
        .style(ButtonStyle::Secondary)
}

pub fn create_delete_button() -> CreateButton {
    CreateButton::new("task_delete")
        .label("× Delete")
        .style(ButtonStyle::Danger)
}

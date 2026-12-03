use egui::{Context, Id};

use super::{Button, Dialog, Variant};

/// Modal confirmation for an action that needs an explicit decision.
pub struct AlertDialog<'a> {
    dialog: Dialog<'a>,
    confirm: &'a str,
    cancel: &'a str,
    destructive: bool,
}

impl<'a> AlertDialog<'a> {
    pub fn new(id: Id, title: &'a str, description: &'a str) -> Self {
        Self {
            dialog: Dialog::new(id, title).description(description),
            confirm: "Continue",
            cancel: "Cancel",
            destructive: false,
        }
    }

    pub fn confirm_label(mut self, label: &'a str) -> Self {
        self.confirm = label;
        self
    }

    pub fn cancel_label(mut self, label: &'a str) -> Self {
        self.cancel = label;
        self
    }

    pub fn destructive(mut self, destructive: bool) -> Self {
        self.destructive = destructive;
        self
    }

    pub fn return_focus_to(mut self, trigger: Id) -> Self {
        self.dialog = self.dialog.return_focus_to(trigger);
        self
    }

    /// Returns true in the pass when the user confirms. Escape cancels.
    /// The cancel button gets initial focus and backdrop clicks leave the dialog open.
    pub fn show(self, ctx: &Context, open: &mut bool) -> bool {
        let mut confirmed = false;
        self.dialog.show_alert(ctx, open, |ui, opening| {
            let variant = if self.destructive {
                Variant::Destructive
            } else {
                Variant::Default
            };
            let confirm = ui.add(Button::new(self.confirm).variant(variant));
            let cancel = ui.add(Button::new(self.cancel).variant(Variant::Outline));
            if opening {
                cancel.request_focus();
            }
            if confirm.clicked() || cancel.clicked() {
                confirmed = confirm.clicked();
                ui.close();
            }
        });
        confirmed
    }
}

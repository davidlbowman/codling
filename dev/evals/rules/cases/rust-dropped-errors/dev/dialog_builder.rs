#[derive(Default, Clone)]
pub struct Dialog {
    title: String,
    buttons: Vec<&'static str>,
    ignore_errors: bool,
}

impl Dialog {
    pub fn title(mut self, title: &str) -> Self {
        self.title = title.to_owned();
        self
    }

    pub fn ok(&mut self) -> &mut Self {
        self.buttons.push("OK");
        self
    }

    pub fn cancel(&mut self) -> &mut Self {
        self.buttons.push("Cancel");
        self
    }

    pub fn ignore_errors(&mut self, yes: bool) -> &mut Self {
        self.ignore_errors = yes;
        self
    }
}

pub fn confirm_delete(name: &str) -> Dialog {
    let mut dialog = Dialog::default().title(&format!("Delete {name}?"));
    dialog.ok();
    dialog.cancel().ignore_errors(true);
    dialog
}

pub fn help_text() -> &'static str {
    "Scripts may write `let _ = save();` or `save().ok();` to go on after an error."
}

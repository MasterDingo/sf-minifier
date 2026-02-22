use std::{collections::HashMap, path::PathBuf};

use egui::Ui;

use crate::gui::widgets::{DialogCallback, FileButton, FilePath, LabeledGroup};

pub struct FilePathWidget {
    open_button: FileButton,
    save_button: FileButton,
    path: FilePath,
    label: String,
}

impl FilePathWidget {
    pub fn new(
        label: impl ToString,
        _button_label: impl ToString,
        filters: impl Into<HashMap<String, Vec<String>>>,
    ) -> FilePathWidget {
        let path = FilePath::default();
        let label = label.to_string();
        let filters = filters.into();
        Self {
            open_button: FileButton::new(path.clone(), "Open", filters.clone(), false),
            save_button: FileButton::new(path.clone(), "Save", filters, true),
            path,
            label,
        }
    }

    pub fn draw(
        &mut self,
        ui: &mut Ui,
        open_callback: DialogCallback<PathBuf>,
        save_callback: DialogCallback<PathBuf>,
    ) {
        ui.add(LabeledGroup::new(self.label.clone(), |ui| {
            ui.horizontal(|ui| {
                self.open_button.draw(ui, open_callback);
                self.save_button.draw(ui, save_callback);
                ui.label(self.path.try_to_string_lossy());
            });
        }));
    }
}

use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{Arc, Mutex},
    thread,
};

use eframe::egui::Ui;
use rfd::FileDialog;

pub type FilePathType = Arc<Mutex<PathBuf>>;
pub type DialogCallback<T> = Option<Arc<Mutex<Box<dyn FnMut(&T) + Send + Sync>>>>;

#[derive(Default)]
pub struct FilePath(FilePathType);

impl From<FilePathType> for FilePath {
    fn from(path: FilePathType) -> Self {
        Self(path)
    }
}

impl Clone for FilePath {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl FilePath {
    pub fn try_to_path_buf(&self) -> PathBuf {
        (*self.0.lock().unwrap()).clone()
    }

    pub fn try_to_string_lossy(&mut self) -> String {
        self.try_to_path_buf().to_string_lossy().into()
    }

    pub fn write(&mut self, value: PathBuf) {
        *self.0.lock().unwrap() = value;
    }
}

#[derive(Default)]
pub struct FileButton {
    path: FilePath,
    label: String,
    is_save_dialog: bool,
    dialog: Arc<Mutex<FileDialog>>,
}

impl FileButton {
    pub fn new(
        path: FilePath,
        label: impl ToString,
        filters: impl Into<HashMap<String, Vec<String>>>,
        is_save_dialog: bool,
    ) -> Self {
        let label_string = label.to_string();
        let mut dialog = FileDialog::new().set_title(label_string.clone());
        for (name, extensions) in filters.into() {
            dialog = dialog.add_filter(name, &extensions);
        }
        Self {
            path,
            label: label_string,
            is_save_dialog,
            dialog: Arc::new(Mutex::new(dialog)),
        }
    }

    pub fn draw(&mut self, ui: &mut Ui, callback: DialogCallback<PathBuf>) {
        if ui.button(&self.label).clicked() {
            let mut picked_path_clone = self.path.clone();

            let cb = callback.map(|cb| Arc::clone(&cb));
            let dialog = self.dialog.clone();
            let is_save_dialog = self.is_save_dialog;
            thread::spawn(move || {
                let dialog = dialog.lock().unwrap().clone();
                if let Some(file) = &(if is_save_dialog {
                    dialog.save_file()
                } else {
                    dialog.pick_file()
                }) {
                    picked_path_clone.write(file.clone());
                    if let Some(cb) = cb {
                        cb.lock().unwrap()(file)
                    }
                }
            });
        }
    }
}

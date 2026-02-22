use eframe::egui::{Align, Layout, Ui};
use rustysynth::MidiFile;
use std::{
    fs::File,
    sync::{Arc, Mutex},
};

use crate::{
    gui::midi_buttons::MidiButtons,
    storage::{DataStorage, StorageEvent, Subscription},
};

use super::widgets::{FilePathWidget, LabeledGroup};

pub struct MidiPanel {
    file_path: FilePathWidget,
    data_storage: Arc<DataStorage>,
    storage_events: Subscription,

    buttons: MidiButtons,
}

impl Default for MidiPanel {
    fn default() -> Self {
        let data_storage = Arc::new(DataStorage::default());
        let storage_events = data_storage.subscribe();
        Self {
            file_path: Self::create_file_widget(),
            data_storage,
            storage_events,
            buttons: MidiButtons::new(),
        }
    }
}

impl MidiPanel {
    fn create_file_widget() -> FilePathWidget {
        FilePathWidget::new(
            "MIDI File",
            "Open",
            [(
                "MIDI files (*.mid, *.midi, *.smf)".to_owned(),
                vec!["mid".to_owned(), "midi".to_owned(), "smf".to_owned()],
            )],
        )
    }

    pub fn new(data_storage: &Arc<DataStorage>) -> Self {
        let storage_events = data_storage.subscribe();

        Self {
            data_storage: data_storage.clone(),
            storage_events,
            ..Default::default()
        }
    }

    fn set_midi_file(&mut self) {
        self.buttons
            .set_midi_file(&self.data_storage.get_midi_file());
    }

    fn set_sound_font(&mut self) {
        self.buttons
            .set_sound_font(&self.data_storage.get_sound_font());
    }

    pub fn draw(&mut self, ui: &mut Ui) {
        ui.add(LabeledGroup::new("MIDI", |ui| {
            ui.with_layout(Layout::top_down_justified(Align::Min), |ui| {
                let storage = self.data_storage.clone();
                self.file_path.draw(
                    ui,
                    Some(Arc::new(Mutex::new(Box::new(move |path| {
                        if let Ok(mut file) = File::open(path)
                            && let Ok(midi_file) = MidiFile::new(&mut file)
                        {
                            let midi = Some(Arc::new(midi_file));
                            storage.set_midi_file(midi.clone());
                        }
                    })))),
                    Some(Arc::new(Mutex::new(Box::new(move |_path| {
                        //
                    })))),
                );
                self.buttons.draw(ui);
            });
        }));

        if let Ok(event) = self.storage_events.get_event() {
            match event {
                StorageEvent::MidiLoaded => {
                    self.set_midi_file();
                }
                StorageEvent::SoundFontLoaded => {
                    self.set_sound_font();
                }
                _ => {}
            }
        }
    }
}

use std::sync::{Arc, Mutex};

use eframe::egui::Ui;
use rustysynth::{MidiFile, SoundFont};

use crate::midi::midi_player::MidiPlayer;

#[derive(Default)]
pub struct MidiButtons {
    player: Arc<Mutex<MidiPlayer>>,
}

impl MidiButtons {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_sound_font(&mut self, sound_font: &Option<Arc<SoundFont>>) {
        self.player.lock().unwrap().set_sound_font(sound_font);
    }

    pub fn set_midi_file(&mut self, midi_file: &Option<Arc<MidiFile>>) {
        self.player.lock().unwrap().set_midi_file(midi_file);
    }

    pub fn draw(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            if ui.button("Play").clicked() {
                self.player.lock().unwrap().play();
            }

            if ui.button("Stop").clicked() {
                self.player.lock().unwrap().stop();
            }
        });
    }
}

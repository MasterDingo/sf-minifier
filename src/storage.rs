use bus::{Bus, BusReader};

use std::{
    fs::File,
    io::{Cursor, Write},
    path::PathBuf,
    sync::{Arc, RwLock, mpsc::TryRecvError},
};

use rustysynth::{MidiFile, SoundFont};

use crate::util::SoundFontWriter;

#[derive(Clone, Debug)]
pub enum StorageEvent {
    MidiLoaded,
    SoundFontLoaded,
    SoundFontSaved,
    SoundFontSaveFailed,
}

pub struct DataStorage {
    midi_file: RwLock<Option<Arc<MidiFile>>>,
    sound_font: RwLock<Option<Arc<SoundFont>>>,

    bus: RwLock<Bus<StorageEvent>>,
}

pub struct Subscription {
    rx: BusReader<StorageEvent>,
}

impl Subscription {
    pub fn get_event(&mut self) -> Result<StorageEvent, TryRecvError> {
        self.rx.try_recv()
    }
}

impl Default for DataStorage {
    fn default() -> Self {
        Self {
            midi_file: Default::default(),
            sound_font: Default::default(),
            bus: RwLock::new(Bus::new(10)),
        }
    }
}

impl DataStorage {
    pub fn subscribe(&self) -> Subscription {
        Subscription {
            rx: self.bus.write().unwrap().add_rx(),
        }
    }

    pub fn set_midi_file(&self, file: Option<Arc<MidiFile>>) {
        *self.midi_file.write().unwrap() = file.as_ref().map(|midi| midi.clone());
        self.bus
            .write()
            .unwrap()
            .broadcast(StorageEvent::MidiLoaded);
    }

    pub fn get_midi_file(&self) -> Option<Arc<MidiFile>> {
        self.midi_file.read().unwrap().clone()
    }

    pub fn set_sound_font(&self, sound_font: Option<Arc<SoundFont>>) {
        *self.sound_font.write().unwrap() = sound_font.as_ref().map(|sf| sf.clone());
        self.bus
            .write()
            .unwrap()
            .broadcast(StorageEvent::SoundFontLoaded);
    }

    pub fn save_sound_font(&self, path: &PathBuf) {
        let mut cursor = Cursor::new(Vec::new());
        if SoundFontWriter::write_soundfont(
            &mut cursor,
            self.sound_font.read().unwrap().as_ref().unwrap(),
            false,
        )
        .is_ok()
        {
            let mut file = File::create(path).unwrap();
            if file.write_all(cursor.into_inner().as_slice()).is_ok() {
                self.bus
                    .write()
                    .unwrap()
                    .broadcast(StorageEvent::SoundFontSaved);
                return;
            }
        }

        self.bus
            .write()
            .unwrap()
            .broadcast(StorageEvent::SoundFontSaveFailed);
    }

    pub fn get_sound_font(&self) -> Option<Arc<SoundFont>> {
        // Берем лок, клонируем Arc, отпускаем лок
        self.sound_font.read().unwrap().clone()
    }
}

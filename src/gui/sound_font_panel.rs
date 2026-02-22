use std::{
    cell::RefCell,
    collections::HashSet,
    fs::File,
    rc::Rc,
    sync::{Arc, Mutex},
};

use eframe::egui::{ScrollArea, Ui};
use egui::{Align, Direction, Layout, Separator};
use egui_tabs::{TabColor, Tabs};
use rustysynth::SoundFont;

use crate::{
    gui::{
        sound_font_preset::SfPreset,
        widgets::{FileButton, FilePath, FilePathWidget, LabeledGroup},
    },
    storage::{DataStorage, StorageEvent, Subscription},
};

pub struct SoundFontPanel {
    file_path_widget: FilePathWidget,
    data_storage: Arc<DataStorage>,
    storage_events: Subscription,
    voices: Arc<Mutex<Vec<SfPreset>>>,
    banks: Vec<i32>,
    selected_bank: i32,
}

impl Default for SoundFontPanel {
    fn default() -> Self {
        let data_storage = Arc::new(DataStorage::default());
        let storage_events = data_storage.subscribe();
        Self {
            file_path_widget: Self::create_file_widget(),
            data_storage,
            storage_events,
            voices: Default::default(),
            banks: Vec::new(),
            selected_bank: 0,
        }
    }
}

#[allow(dead_code)]
impl SoundFontPanel {
    fn create_file_button(path: FilePath) -> FileButton {
        FileButton::new(
            path,
            "Open SF2",
            [(
                "Sound font files (*.sf2)".to_owned(),
                vec!["sf2".to_owned()],
            )],
            false,
        )
    }

    fn create_file_widget() -> FilePathWidget {
        FilePathWidget::new(
            "SF2 File",
            "Open",
            [(
                "Sound font files (*.sf2)".to_owned(),
                vec!["sf2".to_owned()],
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

    pub fn from_voices(voices: impl IntoIterator<Item = impl ToString>) -> Self {
        Self {
            voices: Arc::new(Mutex::new(
                voices
                    .into_iter()
                    .map(|v| SfPreset::new(v.to_string(), false))
                    .collect(),
            )),
            banks: Vec::new(),
            selected_bank: 0,
            ..Default::default()
        }
    }

    pub fn from_sound_font(sf: Option<Arc<SoundFont>>) -> Self {
        let mut instance = Self::default();
        instance.set_sound_font();

        instance.data_storage.set_sound_font(sf);

        instance
    }

    pub fn add_voice(&mut self, voice: SfPreset) {
        self.voices.lock().unwrap().push(voice);
    }

    pub fn set_sound_font(&mut self) {
        let mut bank_set = HashSet::<i32>::new();
        if let Some(sf) = self.data_storage.get_sound_font() {
            let mut voices: Vec<_> = sf
                .get_presets()
                .iter()
                .map(|p| {
                    bank_set.insert(p.get_bank_number());
                    SfPreset::from_preset(p)
                })
                .collect();
            voices.sort_by(|a, b| a.cmp(b));
            *self.voices.lock().unwrap() = voices;

            let mut banks: Vec<i32> = bank_set.iter().copied().collect();
            banks.sort();

            self.banks = banks;
        } else {
            *self.voices.lock().unwrap() = Vec::new();
            self.banks = Vec::new();
        }
        self.selected_bank = 0;
    }

    pub fn draw(&mut self, ui: &mut Ui) {
        ui.add(LabeledGroup::new("Sound Font", |ui| {
            ui.with_layout(Layout::top_down_justified(Align::Min), |ui| {
                let storage_open = self.data_storage.clone();
                let storage_save = self.data_storage.clone();
                self.file_path_widget.draw(
                    ui,
                    Some(Arc::new(Mutex::new(Box::new(move |path| {
                        if let Ok(mut sf_file) = File::open(path)
                            && let Ok(sound_font) = SoundFont::new(&mut sf_file)
                        {
                            let sf = Some(Arc::new(sound_font));
                            storage_open.set_sound_font(sf.clone());
                        }
                    })))),
                    Some(Arc::new(Mutex::new(Box::new(move |path| {
                        storage_save.save_sound_font(path);
                    })))),
                );
            });
        }));

        if let Ok(event) = self.storage_events.get_event()
            && let StorageEvent::SoundFontLoaded = event
        {
            self.set_sound_font();
        }
        // Content
        if !self.banks.is_empty() {
            // Bank selector and preset list
            self.show_soundfont(ui)
        } else {
            // Empty placeholder goes here
            self.show_placeholder(ui)
        }
    }

    fn show_placeholder(&mut self, ui: &mut Ui) {
        ui.with_layout(Layout::centered_and_justified(Direction::TopDown), |ui| {
            // Show text
            ui.label("Open SF2 file to see instruments.");
        });
    }

    fn show_soundfont(&mut self, ui: &mut Ui) {
        // Bank selector and preset list
        self.selected_bank = self.show_banks(ui);
        self.show_presets(ui);
    }

    fn show_banks(&mut self, ui: &mut Ui) -> i32 {
        let selected: Rc<RefCell<i32>> = Rc::new(RefCell::new(self.selected_bank));
        let selected_setter = selected.clone();
        Tabs::new(self.banks.len() as i32)
            .layout(Layout::top_down_justified(Align::Center))
            .hover_bg(TabColor::Nothing)
            .hover_fg(TabColor::Nothing)
            .clip(true)
            .selected(self.selected_bank)
            .show(ui, |ui, state| {
                let bank = self.banks[state.index() as usize];
                let label_text = if bank == 128 {
                    "Drums"
                } else {
                    &(bank + 1).to_string()
                };
                // One bank tab
                if ui
                    .selectable_label(state.is_selected(), label_text)
                    .clicked()
                {
                    *selected_setter.borrow_mut() = state.index()
                }
                ui.add(Separator::default().horizontal().spacing(0.0));
            });

        *selected.borrow()
    }

    fn show_presets(&mut self, ui: &mut Ui) {
        ScrollArea::vertical()
            .id_salt("instruments")
            .auto_shrink([false; 2])
            .show(ui, |ui| {
                ui.vertical(|ui| {
                    // Show list items
                    for voice in self
                        .voices
                        .lock()
                        .unwrap()
                        .iter_mut()
                        .filter(|v| v.bank == self.banks[self.selected_bank as usize])
                    {
                        voice.show(ui);
                        ui.separator();
                    }
                });
            });
    }
}

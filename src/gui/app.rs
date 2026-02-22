use std::sync::{Arc, Mutex};

use eframe::{
    App, CreationContext, Frame,
    egui::{CentralPanel, Context, Layout, TopBottomPanel, Vec2},
};

use egui::Align;

use crate::{gui::midi_panel::MidiPanel, storage::DataStorage};

use crate::gui::sound_font_panel::SoundFontPanel;

#[derive(Default)]
pub struct SfMinimizerApp {
    sf_panel: Arc<Mutex<SoundFontPanel>>,
    midi_panel: Arc<Mutex<MidiPanel>>,
}

impl SfMinimizerApp {
    pub fn new(_cc: &CreationContext) -> Self {
        let data = Arc::new(DataStorage::default());
        let sf_panel = Arc::new(Mutex::new(SoundFontPanel::new(&data)));
        let midi_panel = Arc::new(Mutex::new(MidiPanel::new(&data)));

        Self {
            sf_panel,
            midi_panel,
        }
    }
}

impl App for SfMinimizerApp {
    fn update(&mut self, ctx: &Context, _frame: &mut Frame) {
        TopBottomPanel::top("sound font panel").show(ctx, |ui| {
            ui.ctx().style_mut(|style| {
                style.interaction.selectable_labels = false;
            });
            ui.menu_button("File", |ui| {
                if ui.button("Exit").clicked() {
                    ui.close();
                }
            })
        });
        CentralPanel::default().show(ctx, |ui| {
            ui.ctx().style_mut(|style| {
                style.interaction.selectable_labels = false;
            });
            ui.vertical(|ui| {
                if let Ok(mut panel) = self.sf_panel.try_lock() {
                    ui.allocate_ui_with_layout(
                        Vec2::new(ui.available_width(), ui.available_height() * 0.5),
                        Layout::top_down(Align::Min),
                        |ui| {
                            panel.draw(ui);
                        },
                    );
                }

                if let Ok(mut panel) = self.midi_panel.try_lock() {
                    ui.allocate_ui_with_layout(
                        Vec2::new(ui.available_width(), ui.available_height()),
                        Layout::top_down(Align::Min),
                        |ui| {
                            panel.draw(ui);
                        },
                    );
                }
            });
        });
    }
}

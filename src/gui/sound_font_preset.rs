use std::cmp::Ordering;

use eframe::egui::{Color32, Id, Pos2, Rect, RichText, Sense, TextStyle, Ui, Vec2};
use egui_phosphor::regular;
use rustysynth::Preset;

const NORMAL_COLOR: Color32 = Color32::LIGHT_GRAY;
const NORMAL_HOVER_COLOR: Color32 = Color32::YELLOW;
const PINNED_COLOR: Color32 = Color32::DARK_GRAY;
const PINNED_HOVER_COLOR: Color32 = Color32::DARK_BLUE;

const COLORS: [[Color32; 3]; 2] = [
    [PINNED_COLOR, NORMAL_COLOR, PINNED_COLOR],
    [PINNED_HOVER_COLOR, NORMAL_HOVER_COLOR, PINNED_HOVER_COLOR],
];

const INDICATOR_COLORS: [[Color32; 3]; 2] = [
    [NORMAL_COLOR, PINNED_COLOR, NORMAL_COLOR],
    [NORMAL_HOVER_COLOR, PINNED_HOVER_COLOR, NORMAL_HOVER_COLOR],
];

#[derive(Clone, Copy, PartialEq, Default)]
pub enum VoiceState {
    Used = 0,
    #[default]
    Delete,
    Keep,
}

impl From<&mut SfPreset> for VoiceState {
    fn from(voice: &mut SfPreset) -> Self {
        if voice.is_used {
            VoiceState::Used
        } else if voice.to_delete {
            VoiceState::Delete
        } else {
            VoiceState::Keep
        }
    }
}

#[derive(Clone)]
pub struct SfPreset {
    pub bank: i32,
    pub patch: i32,
    pub name: String,
    pub is_used: bool,
    pub to_delete: bool,
    pub is_hovered: bool,
}

impl SfPreset {
    pub fn new(name: impl ToString, is_used: bool) -> Self {
        Self {
            name: name.to_string(),
            is_used,
            to_delete: !is_used,
            is_hovered: false,
            bank: -1,
            patch: -1,
        }
    }

    pub fn from_preset(preset: &Preset) -> Self {
        Self {
            name: preset.get_name().to_string(),
            bank: preset.get_bank_number(),
            patch: preset.get_patch_number(),
            is_used: false,
            to_delete: false,
            is_hovered: false,
        }
    }

    pub fn get_color(&mut self) -> Color32 {
        COLORS[self.is_hovered as usize][VoiceState::from(self) as usize]
    }

    pub fn get_indicator_color(&mut self) -> Color32 {
        INDICATOR_COLORS[self.is_hovered as usize][VoiceState::from(self) as usize]
    }

    pub fn show(&mut self, ui: &mut Ui) {
        let voice_id = Id::new(self.bank * 1000000 + self.patch);
        let line_resp = ui.horizontal(|ui| {
            let font_id = ui.style().text_styles[&TextStyle::Body].clone();
            let galley =
                ui.painter()
                    .layout_no_wrap("888".to_owned(), font_id.clone(), Color32::BLACK);
            let label_galley =
                ui.painter()
                    .layout_no_wrap(self.patch.to_string(), font_id, Color32::BLACK);

            if let Some(is_hovered) = ui.ctx().data(|d| d.get_temp(voice_id))
                && is_hovered
            {
                let spacing = ui.style().spacing.item_spacing;
                let position = ui.next_widget_position();
                ui.painter().rect_filled(
                    Rect::from_min_size(
                        Pos2::new(
                            position.x,
                            position.y - spacing.y * 2.0 - galley.rect.height() * 0.5 - 1.0,
                        ),
                        Vec2::new(
                            ui.available_width(),
                            galley.rect.height() * 2.0, // + spacing.y,
                        ),
                    ),
                    3,
                    Color32::BLUE,
                );
            }

            ui.allocate_space(Vec2::new(4.0, 0.0));
            let char = match VoiceState::from(&mut *self) {
                VoiceState::Used => regular::LINK,
                VoiceState::Delete | VoiceState::Keep => regular::TRASH,
            };

            let text = RichText::new(char).color(self.get_indicator_color());
            ui.label(text);

            ui.allocate_space(Vec2::new(
                galley.rect.width() - label_galley.rect.width(),
                galley.rect.height(),
            ));
            let text = RichText::new((self.patch + 1).to_string()).color(self.get_color());
            ui.label(text);

            ui.allocate_space(Vec2::new(8.0, 0.0));

            let text = RichText::new(&self.name).color(self.get_color());
            ui.label(text);
            ui.allocate_space(Vec2::new(0.0_f32.max(ui.available_width() - 8.0), 0.0));
        });

        let response = ui.interact(
            line_resp.response.rect,
            Id::new(&mut self.name),
            Sense::click_and_drag(),
        );

        let hovered = response.hovered() || response.dragged();
        ui.ctx().data_mut(|d| d.insert_temp(voice_id, hovered));

        if !self.is_used && response.clicked() {
            self.to_delete = !self.to_delete;
        }
    }

    pub fn cmp(&self, other: &Self) -> Ordering {
        self.bank
            .cmp(&other.bank)
            .then(self.patch.cmp(&other.patch))
    }
}

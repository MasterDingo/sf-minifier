use egui::{Color32, Label, Pos2, Rect, Response, RichText, TextStyle, Ui, Vec2, Widget};

pub struct LabeledGroup<F: FnOnce(&mut Ui)> {
    text: String,
    add_contents: F,
}

impl<F: FnOnce(&mut Ui)> LabeledGroup<F> {
    pub fn new(text: impl ToString, add_contents: F) -> Self {
        Self {
            text: text.to_string(),
            add_contents,
        }
    }
}

impl<F: FnOnce(&mut Ui)> Widget for LabeledGroup<F> {
    fn ui(self, ui: &mut egui::Ui) -> Response {
        let label_text = format!(" {} ", self.text);
        let font_id = TextStyle::Body.resolve(ui.style());
        let galley = ui
            .painter()
            .layout_no_wrap(label_text.clone(), font_id, Color32::BLACK);
        let vert_spacing = galley.size().y * 0.5 - ui.style().spacing.window_margin.top as f32;
        ui.allocate_space(Vec2::new(0.0, vert_spacing));
        let start_coord = ui.next_widget_position();

        let response = ui.group(|ui| {
            ui.allocate_space(Vec2::new(0.0, vert_spacing));

            (self.add_contents)(ui)
        });

        let _label_rect = Rect::from_two_pos(
            Pos2::new(start_coord.x + 20.0, start_coord.y - galley.size().y),
            Pos2::new(
                start_coord.x + galley.size().x + 20.0,
                start_coord.y + galley.size().y,
            ),
        );

        let next_position = ui.next_widget_position();
        let label_rect = Rect::from_two_pos(
            Pos2::new(start_coord.x + 20.0, start_coord.y - galley.size().y),
            Pos2::new(
                start_coord.x + galley.size().x + 20.0,
                start_coord.y + galley.size().y,
            ),
        );
        let label_rich_text =
            RichText::new(label_text).background_color(ui.style().visuals.window_fill);
        ui.put(label_rect, Label::new(label_rich_text));
        let restart_rect = Rect::from_two_pos(ui.next_widget_position(), next_position);
        ui.allocate_space(restart_rect.size());

        response.response
    }
}

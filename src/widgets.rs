use egui::{
    AsIdSalt, NumExt, Response, Role, Sense, TextStyle, Ui, Widget, WidgetInfo, WidgetText, epaint,
    pos2, vec2,
};
use ssbh_data::skel_data::SkelData;

mod dragslider;
pub use dragslider::DragSlider;

pub struct EyeCheckBox<'a> {
    checked: &'a mut bool,
    text: WidgetText,
}

impl<'a> EyeCheckBox<'a> {
    pub fn new(checked: &'a mut bool, text: impl Into<WidgetText>) -> Self {
        EyeCheckBox {
            checked,
            text: text.into(),
        }
    }
}

impl<'a> Widget for EyeCheckBox<'a> {
    fn ui(self, ui: &mut Ui) -> Response {
        let EyeCheckBox { checked, text } = self;

        ui.spacing_mut().icon_width = 18.0;

        let spacing = &ui.spacing();
        let icon_width = spacing.icon_width;
        let icon_spacing = ui.spacing().icon_spacing;
        let button_padding = spacing.button_padding;
        let total_extra = button_padding + vec2(icon_width + icon_spacing, 0.0) + button_padding;

        let wrap_width = ui.available_width() - total_extra.x;
        let text = text.into_galley(ui, None, wrap_width, TextStyle::Button);
        let mut desired_size = total_extra + text.size();
        desired_size = desired_size.at_least(spacing.interact_size);
        desired_size.y = desired_size.y.max(icon_width);
        let (rect, mut response) = ui.allocate_exact_size(desired_size, Sense::click());

        if response.clicked() {
            *checked = !*checked;
            response.mark_changed();
        }
        response.widget_info(|| WidgetInfo::selected(Role::CheckBox, true, *checked, text.text()));

        if ui.is_rect_visible(rect) {
            let visuals = ui.style().interact(&response);
            let text_pos = pos2(
                rect.min.x + button_padding.x + icon_width + icon_spacing,
                rect.center().y - 0.5 * text.size().y,
            );
            let (_small_icon_rect, big_icon_rect) = ui.spacing().icon_rectangles(rect);
            ui.painter().add(epaint::RectShape::filled(
                big_icon_rect.expand(visuals.expansion),
                visuals.corner_radius,
                visuals.bg_fill,
            ));

            if *checked {
                eye_open_icon(ui, big_icon_rect, visuals);
            } else {
                // TODO: closed eye icon.
            }

            ui.painter().galley(text_pos, text, visuals.text_color());
        }

        response
    }
}

fn eye_open_icon(ui: &Ui, rect: egui::Rect, visuals: &egui::style::WidgetVisuals) {
    egui::Image::new(egui::include_image!("icons/eye-lucide.svg"))
        .tint(visuals.text_color())
        .paint_at(ui, rect);
}

pub fn enum_combo_box<V>(ui: &mut egui::Ui, id_source: impl AsIdSalt, value: &mut V)
where
    V: PartialEq + strum::IntoEnumIterator + ToString,
{
    egui::ComboBox::from_id_salt(id_source)
        .width(ui.available_width())
        .selected_text(value.to_string())
        .show_ui(ui, |ui| {
            for v in V::iter() {
                let text = v.to_string();
                ui.selectable_value(value, v, text);
            }
        });
}

pub fn bone_combo_box(
    ui: &mut egui::Ui,
    bone_name: &mut String,
    id: impl AsIdSalt,
    skel: Option<&SkelData>,
    extra_names: &[&str],
) {
    egui::ComboBox::from_id_salt(id)
        .selected_text(bone_name.clone())
        .show_ui(ui, |ui| {
            for name in extra_names {
                ui.selectable_value(bone_name, name.to_string(), *name);
            }

            if let Some(skel) = skel {
                for bone in &skel.bones {
                    ui.selectable_value(bone_name, bone.name.clone(), &bone.name);
                }
            } else {
                ui.text_edit_singleline(bone_name);
            }
        });
}

#[derive(PartialEq, Eq, Clone, Copy, Default)]
pub enum FilterState {
    Include,
    Exclude,
    #[default]
    Undecided,
}

impl FilterState {
    pub fn check(&self, value: bool) -> bool {
        match self {
            FilterState::Include => value,
            FilterState::Exclude => !value,
            FilterState::Undecided => true,
        }
    }
}

pub fn tri_state_switch(ui: &mut Ui, filter: &mut FilterState) {
    // Represent yes, no, don't care using two separate toggles.
    // This avoids needing a control with a hidden third state.
    // Users can only click one option per frame, so this should be mutually exclusive.
    let mut is_yes = *filter == FilterState::Include;
    let mut is_no = *filter == FilterState::Exclude;
    ui.horizontal(|ui| {
        ui.toggle_value(&mut is_yes, "Yes");
        ui.toggle_value(&mut is_no, "No");
    });
    *filter = if is_yes {
        FilterState::Include
    } else if is_no {
        FilterState::Exclude
    } else {
        FilterState::Undecided
    };
}

use egui::{Ui, collapsing_header::CollapsingState};

use crate::{RenderState, app::SsbhApp, path::folder_display_name, widgets::EyeCheckBox};

pub fn mesh_list(app: &mut SsbhApp, ui: &mut Ui, render_state: &mut RenderState) {
    // Don't show non model folders like animation or texture folders.
    for (i, folder) in app
        .models
        .iter_mut()
        .enumerate()
        .filter(|(_, folder)| folder.is_model_folder())
    {
        let id = ui.make_persistent_id("meshlist").with(i);

        // Allow programmatically toggling the open state of each folder.
        let mut state = CollapsingState::load_with_default_open(ui, id, true);
        state.set_open(folder.is_meshlist_open);
        state
            .show_header(ui, |ui| {
                if let Some(render_model) = render_state.render_models.get_mut(i) {
                    render_model.is_selected |= ui
                        .add(EyeCheckBox::new(
                            &mut render_model.is_visible,
                            folder_display_name(folder),
                        ))
                        .hovered();
                }
            })
            .body(|ui| {
                // TODO: How to ensure the render models stay in sync with the model folder?
                if let Some(render_model) = render_state.render_models.get_mut(i) {
                    ui.add_enabled_ui(render_model.is_visible, |ui| {
                        // Indent without the vertical line.
                        ui.visuals_mut().widgets.noninteractive.bg_stroke.width = 0.0;
                        ui.spacing_mut().indent = 24.0;
                        ui.indent("indent", |ui| {
                            for mesh in &mut render_model.meshes {
                                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);

                                mesh.is_selected |= ui
                                    .add(EyeCheckBox::new(&mut mesh.is_visible, &mesh.name))
                                    .on_hover_text(&mesh.name)
                                    .hovered();
                            }
                        });
                    });
                }
            });
        let state = CollapsingState::load_with_default_open(ui, id, true);
        folder.is_meshlist_open = state.is_open();
    }
}

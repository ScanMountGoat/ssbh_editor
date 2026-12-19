use crate::{
    app::{FilterState, MatlEditorState, ShaderFinderState},
    editors::matl::{
        ALPHA_TEST_DESCRIPTION, ANISOTROPIC_ROTATION_DESCRIPTION, LIGHTSET_DESCRIPTION,
        PREMULTIPLIED_DESCRIPTION, RECEIVES_SHADOW_DESCRIPTION, RENORMAL_DESCRIPTION,
        SH_DESCRIPTION, param_label, shader_complexity_color,
    },
    horizontal_separator_empty,
    material::*,
};
use egui::{Button, CentralPanel, CollapsingHeader, Grid, Panel, ScrollArea, Ui, Window};

use ssbh_data::matl_data::*;
use ssbh_wgpu::shader_database::{ShaderDatabase, ShaderProgram, split_param};
use std::str::FromStr;

pub fn shader_finder_window(
    state: &mut MatlEditorState,
    ctx: &egui::Context,
    entry: Option<&mut MatlEntryData>,
    shader_database: &ShaderDatabase,
) -> bool {
    let mut open = state.shader_finder_window_open;
    Window::new("Shader Finder")
        .default_size((500.0, 500.0))
        .open(&mut state.shader_finder_window_open)
        .resizable(true)
        .show(ctx, |ui| {
            Panel::bottom("shader_finder_bottom").show(ui, |ui| {
                // TODO: Why does this not center vertically?
                ui.centered_and_justified(|ui| {
                    let shader = shader_database.get_no_exprs(&state.shader_finder.selected_shader);
                    if ui
                        .add_enabled(shader.is_some() && entry.is_some(), Button::new("Apply"))
                        .clicked()
                        && let Some(shader) = &shader
                        && let Some(entry) = entry
                    {
                        *entry = apply_shader(entry, &state.shader_finder.selected_shader, shader);

                        open = false;
                    }
                });
            });
            Panel::left("shader_finder_left")
                .default_size(250.0)
                .show(ui, |ui| {
                    ScrollArea::vertical()
                        .auto_shrink([false; 2])
                        .show(ui, |ui| {
                            CollapsingHeader::new("Custom Booleans").show(ui, |ui| {
                                shader_finder_booleans(ui, &mut state.shader_finder);
                            });

                            CollapsingHeader::new("Custom Floats").show(ui, |ui| {
                                shader_finder_floats(ui, &mut state.shader_finder);
                            });

                            CollapsingHeader::new("Custom Vectors").show(ui, |ui| {
                                shader_finder_vectors(ui, &mut state.shader_finder);
                            });

                            CollapsingHeader::new("Textures")
                                .default_open(true)
                                .show(ui, |ui| {
                                    shader_finder_textures(ui, &mut state.shader_finder);
                                });

                            // Don't include samplers since textures always have a corresponding sampler.
                            // Don't include rasterizer or blend states since every shader has them.

                            CollapsingHeader::new("Attributes")
                                .default_open(true)
                                .show(ui, |ui| {
                                    shader_finder_attributes(ui, &mut state.shader_finder);
                                });

                            CollapsingHeader::new("Shader").show(ui, |ui| {
                                shader_finder_shader(ui, &mut state.shader_finder);
                            });

                            horizontal_separator_empty(ui);
                        });
                });

            let filtered: Vec<_> = shader_database
                .0
                .programs_no_exprs()
                .into_iter()
                .filter(|(_, shader)| should_include_shader(&state.shader_finder, shader))
                .collect();

            // Only show the visible rows to improve FPS.
            CentralPanel::default().show(ui, |ui| {
                ScrollArea::vertical().auto_shrink([false; 2]).show_rows(
                    ui,
                    16.0,
                    filtered.len(),
                    |ui, range| {
                        // The database uses a sorted map, so we don't need to sort by name.
                        for index in range {
                            let (name, shader) = &filtered[index];
                            ui.horizontal(|ui| {
                                // TODO: Center these vertically?
                                shader_complexity_color(ui, shader.complexity).on_hover_text(
                                    format!("Shader Complexity: {:.3}", shader.complexity),
                                );

                                ui.selectable_value(
                                    &mut state.shader_finder.selected_shader,
                                    name.to_string(),
                                    name.as_str(),
                                )
                                .on_hover_ui(|ui| {
                                    for param in &shader.parameters {
                                        ui.label(param.as_str());
                                    }
                                });
                            });
                        }
                    },
                );
            });
        });

    open
}

fn shader_finder_shader(ui: &mut Ui, state: &mut ShaderFinderState) {
    Grid::new("shader_finder_shader_grid")
        .num_columns(2)
        .show(ui, |ui| {
            tri_state_switch_row(ui, &mut state.discard, "Alpha Testing")
                .on_hover_text(ALPHA_TEST_DESCRIPTION);

            tri_state_switch_row(ui, &mut state.premultiplied, "Premultiplied Alpha")
                .on_hover_text(PREMULTIPLIED_DESCRIPTION);

            tri_state_switch_row(ui, &mut state.receives_shadow, "Receives Shadow")
                .on_hover_text(RECEIVES_SHADOW_DESCRIPTION);

            tri_state_switch_row(ui, &mut state.sh, "SH Lighting").on_hover_text(SH_DESCRIPTION);

            tri_state_switch_row(ui, &mut state.lighting, "Lightset Lighting")
                .on_hover_text(LIGHTSET_DESCRIPTION);

            tri_state_switch_row(ui, &mut state.anisotropic_rotation, "Anisotropic Rotation")
                .on_hover_text(ANISOTROPIC_ROTATION_DESCRIPTION);

            tri_state_switch_row(ui, &mut state.renormal, "Renormal")
                .on_hover_text(RENORMAL_DESCRIPTION);
        });
}

fn shader_finder_attributes(ui: &mut Ui, state: &mut ShaderFinderState) {
    Grid::new("shader_finder_attributes_grid")
        .num_columns(2)
        .show(ui, |ui| {
            tri_state_switch_row(ui, &mut state.color_set1, "colorSet1");
            tri_state_switch_row(ui, &mut state.color_set2, "colorSet2");
            tri_state_switch_row(ui, &mut state.color_set2_1, "colorSet2_1");
            tri_state_switch_row(ui, &mut state.color_set2_2, "colorSet2_2");
            tri_state_switch_row(ui, &mut state.color_set2_3, "colorSet2_3");
            tri_state_switch_row(ui, &mut state.color_set3, "colorSet3");
            tri_state_switch_row(ui, &mut state.color_set4, "colorSet4");
            tri_state_switch_row(ui, &mut state.color_set5, "colorSet5");
            tri_state_switch_row(ui, &mut state.color_set6, "colorSet6");
            tri_state_switch_row(ui, &mut state.color_set7, "colorSet7");

            tri_state_switch_row(ui, &mut state.map1, "map1");
            tri_state_switch_row(ui, &mut state.bake1, "bake1");
            tri_state_switch_row(ui, &mut state.uv_set, "uvSet");
            tri_state_switch_row(ui, &mut state.uv_set1, "uvSet1");
            tri_state_switch_row(ui, &mut state.uv_set2, "uvSet2");
        });
}

fn shader_finder_floats(ui: &mut Ui, state: &mut ShaderFinderState) {
    // TODO: Skip parameters not used by any shader?
    Grid::new("shader_finder_bool_grid")
        .num_columns(2)
        .show(ui, |ui| {
            for (i, has_float) in state.has_float.iter_mut().enumerate() {
                let param = ParamId::from_str(&format!("CustomFloat{i}")).unwrap();
                ui.label(param_label(param));
                tri_state_switch(ui, has_float);
                ui.end_row();
            }
        });
}

fn shader_finder_booleans(ui: &mut Ui, state: &mut ShaderFinderState) {
    // TODO: Skip parameters not used by any shader?
    Grid::new("shader_finder_bool_grid")
        .num_columns(2)
        .show(ui, |ui| {
            for (i, has_boolean) in state.has_boolean.iter_mut().enumerate() {
                let param = ParamId::from_str(&format!("CustomBoolean{i}")).unwrap();
                ui.label(param_label(param));
                tri_state_switch(ui, has_boolean);
                ui.end_row();
            }
        });
}

fn shader_finder_textures(ui: &mut Ui, state: &mut ShaderFinderState) {
    // TODO: Skip parameters not used by any shader?
    Grid::new("shader_finder_texture_grid")
        .num_columns(2)
        .show(ui, |ui| {
            for (i, has_texture) in state.has_texture.iter_mut().enumerate() {
                let param = ParamId::from_str(&format!("Texture{i}")).unwrap();
                ui.label(param_label(param));
                tri_state_switch(ui, has_texture);
                ui.end_row();
            }
        });
}

fn shader_finder_vectors(ui: &mut Ui, state: &mut ShaderFinderState) {
    // TODO: Skip parameters not used by any shader?
    Grid::new("shader_finder_vector_grid")
        .num_columns(2)
        .show(ui, |ui| {
            for (i, has_vector) in state.has_vector.iter_mut().enumerate() {
                let param = ParamId::from_str(&format!("CustomVector{i}")).unwrap();
                ui.label(param_label(param));
                tri_state_switch(ui, has_vector);
                ui.end_row();
            }
        });
}

fn tri_state_switch_row(ui: &mut Ui, filter: &mut FilterState, label: &str) -> egui::Response {
    let label_response = ui.label(label);
    tri_state_switch(ui, filter);
    ui.end_row();
    label_response
}

fn tri_state_switch(ui: &mut Ui, filter: &mut FilterState) {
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

fn should_include_shader(state: &ShaderFinderState, shader: &ShaderProgram) -> bool {
    // TODO: Does this need optimization?
    // Simplify (a && b) || !a to !a || b
    has_params(&state.has_texture, shader, "Texture")
        && has_params(&state.has_boolean, shader, "CustomBoolean")
        && has_params(&state.has_float, shader, "CustomFloat")
        && has_params(&state.has_vector, shader, "CustomVector")
        && state.discard.check(shader.discard)
        && state.premultiplied.check(shader.premultiplied)
        && state.receives_shadow.check(shader.receives_shadow)
        && state.sh.check(shader.sh)
        && state.lighting.check(shader.lighting)
        && state
            .anisotropic_rotation
            .check(shader.anisotropic_rotation)
        && state.renormal.check(shader.renormal)
        && has_attr(state.color_set1, "colorSet1", shader)
        && has_attr(state.color_set2, "colorSet2", shader)
        && has_attr(state.color_set2_1, "colorSet2_1", shader)
        && has_attr(state.color_set2_2, "colorSet2_2", shader)
        && has_attr(state.color_set2_3, "colorSet2_3", shader)
        && has_attr(state.color_set3, "colorSet3", shader)
        && has_attr(state.color_set4, "colorSet4", shader)
        && has_attr(state.color_set5, "colorSet5", shader)
        && has_attr(state.color_set6, "colorSet6", shader)
        && has_attr(state.color_set7, "colorSet7", shader)
        && has_attr(state.map1, "map1", shader)
        && has_attr(state.bake1, "bake1", shader)
        && has_attr(state.uv_set, "uvSet", shader)
        && has_attr(state.uv_set1, "uvSet1", shader)
        && has_attr(state.uv_set2, "uvSet2", shader)
}

fn has_attr(filter: FilterState, attribute: &str, shader: &ShaderProgram) -> bool {
    match filter {
        FilterState::Include => shader
            .attributes
            .iter()
            .any(|a| split_param(a).0 == attribute),
        FilterState::Exclude => !shader
            .attributes
            .iter()
            .any(|a| split_param(a).0 == attribute),
        FilterState::Undecided => true,
    }
}

fn has_params(has_params: &[FilterState], shader: &ShaderProgram, prefix: &str) -> bool {
    has_params.iter().enumerate().all(|(i, should_have_param)| {
        // Filter based on selected parameters.
        match should_have_param {
            FilterState::Include => {
                let param_name = format!("{prefix}{i}");
                shader
                    .parameters
                    .iter()
                    .any(|p| split_param(p).0 == param_name)
            }
            FilterState::Exclude => {
                let param_name = format!("{prefix}{i}");
                !shader
                    .parameters
                    .iter()
                    .any(|p| split_param(p).0 == param_name)
            }
            FilterState::Undecided => true,
        }
    })
}

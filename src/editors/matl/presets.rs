use std::collections::HashMap;

use crate::{
    app::UiState,
    editors::matl::{edit_matl_entry, help_menu, remove_duplicates, select_material_dnd},
    material::*,
    path::presets_file,
    presets::{load_json_presets, load_xml_presets},
    thumbnail::Thumbnail,
};
use egui::{Button, CentralPanel, Panel, ScrollArea, TextWrapMode, Ui, Window};
use rfd::FileDialog;
use ssbh_data::matl_data::*;
use ssbh_wgpu::shader_database::ShaderDatabase;
use tracing::error;

// TODO: Validate presets?
pub fn preset_editor(
    ctx: &egui::Context,
    ui_state: &mut UiState,
    user_presets: &mut Vec<MatlEntryData>,
    default_thumbnails: &HashMap<String, Thumbnail>,
    shader_database: &ShaderDatabase,
) {
    Window::new("Material Preset Editor")
        .open(&mut ui_state.preset_editor_open)
        .default_size(egui::vec2(900.0, 900.0))
        .show(ctx, |ui| {
            Panel::top("matl_presets_top_panel").show(ui, |ui| {
                presets_menu(ui, user_presets);
            });

            Panel::left("matl_presets_left_panel")
                .default_size(300.0)
                .show(ui, |ui| {
                    ScrollArea::vertical()
                        .auto_shrink([false; 2])
                        .content_margin(egui::Margin::same(1))
                        .show(ui, |ui| {
                            select_material_dnd(user_presets, ui, &[], &mut ui_state.preset_editor);
                        });
                });

            CentralPanel::default().show(ui, |ui| {
                ScrollArea::vertical()
                    .auto_shrink([false; 2])
                    .content_margin(egui::Margin::same(1))
                    .show(ui, |ui| {
                        // Use an empty model thumbnail list to encourage using default textures.
                        // These textures will be replaced by param specific defaults anyway.
                        if let Some(entry) =
                            user_presets.get_mut(ui_state.preset_editor.selected_material_index)
                        {
                            edit_matl_entry(
                                ui,
                                entry,
                                None,
                                &[],
                                &HashMap::new(),
                                default_thumbnails,
                                shader_database,
                                &mut ui_state.preset_editor,
                                &mut None,
                            );
                        }
                    });
            });
        });
}

fn presets_menu(ui: &mut Ui, user_presets: &mut Vec<MatlEntryData>) {
    egui::MenuBar::new().ui(ui, |ui| {
        ui.menu_button("File", |ui| {
            if ui.button("Save").clicked() {
                let path = presets_file();
                save_material_presets(user_presets, path);
            }
        });

        ui.menu_button("Import", |ui| {
            // Import presets from external formats.
            if ui
                .add(Button::new("JSON Presets (ssbh_data_json)").wrap_mode(TextWrapMode::Extend))
                .clicked()
                && let Some(file) = FileDialog::new()
                    .add_filter("Matl JSON", &["json"])
                    .pick_file()
            {
                load_presets_from_file(user_presets, file, load_json_presets);
            }

            if ui
                .add(Button::new("XML Presets (Cross Mod)").wrap_mode(TextWrapMode::Extend))
                .clicked()
                && let Some(file) = FileDialog::new()
                    .add_filter("Matl XML", &["xml"])
                    .pick_file()
            {
                load_presets_from_file(user_presets, file, load_xml_presets);
            }
        });

        ui.menu_button("Material", |ui| {
            if ui.button("Add New Material").clicked() {
                let new_entry = default_material();
                user_presets.push(new_entry);
            }

            if ui.button("Remove Duplicates").clicked() {
                remove_duplicates(user_presets);
            }
        });
        help_menu(ui);
    });
}

fn load_presets_from_file<F: Fn(&[u8]) -> anyhow::Result<Vec<MatlEntryData>>>(
    presets: &mut Vec<MatlEntryData>,
    file: std::path::PathBuf,
    load_presets: F,
) {
    match std::fs::read(&file)
        .map_err(|e| {
            error!("Error reading presets file {file:?}: {e}");
            e.into()
        })
        .and_then(|bytes| load_presets(&bytes))
    {
        Ok(new_presets) => presets.extend(new_presets),
        Err(e) => error!("Error importing presets: {e}"),
    }
}

fn save_material_presets(presets: &[MatlEntryData], file: std::path::PathBuf) {
    // TODO: Give a visual indication that the file saved?
    match serde_json::to_string_pretty(&MatlData {
        major_version: 1,
        minor_version: 6,
        entries: presets.to_vec(),
    }) {
        Ok(presets_json) => {
            if let Err(e) = std::fs::write(file, presets_json) {
                error!("Failed to save material presets JSON: {e}");
            }
        }
        Err(e) => error!("Failed to convert material presets to JSON: {e}"),
    }
}

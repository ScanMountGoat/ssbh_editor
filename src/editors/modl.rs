use crate::{
    EditorMessage, EditorResponse,
    app::{
        ModlEditorState, ModlEditorTab,
        icon::{draggable_icon, github_button},
        warning_icon_text,
    },
    horizontal_separator_empty,
    path::folder_editor_title,
    save_file, save_file_as,
    validation::{ModlValidationError, ModlValidationErrorKind},
};
use egui::{Grid, Label, RichText, ScrollArea, TextEdit, TextWrapMode};
use egui_dnd::dnd;

use ssbh_data::{mesh_data::MeshObjectData, modl_data::ModlEntryData, prelude::*};
use std::path::Path;
use tracing::error;

pub fn modl_editor(
    ctx: &egui::Context,
    folder_name: &Path,
    file_name: &str,
    modl: &mut ModlData,
    mesh: Option<&MeshData>,
    matl: Option<&MatlData>,
    validation_errors: &[ModlValidationError],
    state: &mut ModlEditorState,
) -> EditorResponse {
    let mut open = true;
    let mut saved = false;
    let mut message = None;

    let title = folder_editor_title(folder_name, file_name);
    egui::Window::new(format!("Modl Editor ({title})"))
        .open(&mut open)
        .default_size(egui::vec2(550.0, 600.0))
        .resizable(true)
        .show(ctx, |ui| {
            egui::MenuBar::new().ui(ui, |ui| {
                ui.menu_button("File", |ui| {
                    if ui.button("Save").clicked() {
                        saved |= save_file(modl, folder_name, file_name);
                    }

                    if ui.button("Save As...").clicked() {
                        saved |= save_file_as(modl, folder_name, file_name, "Modl", "numdlb");
                    }
                });

                ui.menu_button("Modl", |ui| {
                    if ui.button("Rebuild from Mesh").clicked()
                        && let Some(mesh) = mesh
                    {
                        rebuild_from_mesh(modl, mesh, matl);
                    }
                });

                ui.menu_button("Help", |ui| {
                    if github_button(ui, "Modl Editor Wiki").clicked() {
                        let link = "https://github.com/ScanMountGoat/ssbh_editor/wiki/Modl-Editor";
                        if let Err(e) = open::that(link) {
                            error!("Failed to open {link}: {e}");
                        }
                    }
                });
            });
            ui.separator();

            ui.horizontal(|ui| {
                ui.selectable_value(
                    &mut state.editor_tab,
                    ModlEditorTab::Assignments,
                    RichText::new("Materials").heading(),
                );
                ui.selectable_value(
                    &mut state.editor_tab,
                    ModlEditorTab::Files,
                    RichText::new("Files").heading(),
                );
            });

            match state.editor_tab {
                ModlEditorTab::Assignments => {
                    edit_modl_entries(ui, modl, mesh, matl, state, validation_errors, &mut message)
                }
                ModlEditorTab::Files => edit_modl_file_names(ui, modl),
            }
        });

    EditorResponse {
        open,
        changed: false,
        saved,
        message,
    }
}

fn rebuild_from_mesh(modl: &mut ModlData, mesh: &MeshData, matl: Option<&MatlData>) {
    // TODO: Optimize this?
    let missing_entries = missing_mesh_objects(modl, mesh);
    let has_unused_entries = has_unused_entries(modl, mesh);

    // Pick an arbitrary material to make the mesh visible in the viewport.
    let default_material = matl
        .and_then(|m| m.entries.first().map(|e| e.material_label.clone()))
        .unwrap_or_else(|| String::from("PLACEHOLDER"));

    if !missing_entries.is_empty() {
        for mesh in missing_entries {
            modl.entries.push(ModlEntryData {
                mesh_object_name: mesh.name.clone(),
                mesh_object_subindex: mesh.subindex,
                material_label: default_material.clone(),
            });
        }
    }

    if has_unused_entries {
        modl.entries.retain(|e| {
            mesh.objects.iter().any(|mesh| {
                e.mesh_object_name == mesh.name && e.mesh_object_subindex == mesh.subindex
            })
        });
    }
}

fn edit_modl_entries(
    ui: &mut egui::Ui,
    modl: &mut ModlData,
    mesh: Option<&MeshData>,
    matl: Option<&MatlData>,
    state: &mut ModlEditorState,
    validation_errors: &[ModlValidationError],
    message: &mut Option<EditorMessage>,
) {
    if let Some(mesh) = mesh {
        // TODO: Optimize this?
        let missing_entries = missing_mesh_objects(modl, mesh);
        let has_unused_entries = has_unused_entries(modl, mesh);

        // Pick an arbitrary material to make the mesh visible in the viewport.
        let default_material = matl
            .and_then(|m| m.entries.first().map(|e| e.material_label.clone()))
            .unwrap_or_else(|| String::from("PLACEHOLDER"));

        if !missing_entries.is_empty() && ui.button("Add Missing Entries").clicked() {
            for mesh in missing_entries {
                modl.entries.push(ModlEntryData {
                    mesh_object_name: mesh.name.clone(),
                    mesh_object_subindex: mesh.subindex,
                    material_label: default_material.clone(),
                });
            }
        }

        if has_unused_entries && ui.button("Remove Unused Entries").clicked() {
            modl.entries.retain(|e| {
                mesh.objects.iter().any(|mesh| {
                    e.mesh_object_name == mesh.name && e.mesh_object_subindex == mesh.subindex
                })
            });
        }
    }
    horizontal_separator_empty(ui);

    ScrollArea::vertical()
        .auto_shrink([false; 2])
        .show(ui, |ui| {
            let mut entry_to_duplicate = None;
            let mut entry_to_remove = None;

            // TODO: Avoid allocating here.
            let mut items: Vec<_> = (0..modl.entries.len()).collect();

            let response = dnd(ui, egui::Id::unique("modl_dnd")).show_custom_vec(
                &mut items,
                |ui, items, iter| {
                    Grid::new("modl_grid").num_columns(3).show(ui, |ui| {
                        ui.label("");
                        ui.heading("Mesh Object");
                        ui.heading("Material");
                        ui.end_row();

                        for (i, item) in items.iter().enumerate() {
                            let entry = &mut modl.entries[*item];
                            let id = egui::Id::unique("modl").with(*item);

                            iter.next(ui, id, i, false, |ui, item_handle| {
                                // Make sure the icon fills the grid row to properly center.
                                let response = ui.horizontal_centered(|ui| {
                                    item_handle.ui(ui, |ui, handle, _state| {
                                        handle.ui(ui, |ui| {
                                            draggable_icon(ui);
                                        });
                                    })
                                });

                                // Check for assignment errors for the current entry.
                                let mut valid_mesh = true;
                                let mut valid_material = true;
                                for e in validation_errors.iter().filter(|e| e.entry_index == *item)
                                {
                                    match &e.kind {
                                        ModlValidationErrorKind::InvalidMeshObject { .. } => {
                                            valid_mesh = false
                                        }
                                        ModlValidationErrorKind::InvalidMaterial { .. } => {
                                            valid_material = false
                                        }
                                    }
                                }

                                // Show errors for the selected mesh object for this entry.
                                let mesh_text = if valid_mesh {
                                    RichText::new(&entry.mesh_object_name)
                                } else {
                                    warning_icon_text(ui, &entry.mesh_object_name)
                                };

                                if state.mesh_entry_to_rename == Some(i) {
                                    if ui
                                        .text_edit_singleline(&mut entry.mesh_object_name)
                                        .lost_focus()
                                    {
                                        state.mesh_entry_to_rename = None;
                                    }
                                } else {
                                    let name_response =
                                        ui.add(Label::new(mesh_text).sense(egui::Sense::click()));

                                    name_response.context_menu(|ui| {
                                        if ui.button("Rename").clicked() {
                                            state.mesh_entry_to_rename = Some(i);
                                        }

                                        if ui.button("Duplicate").clicked() {
                                            entry_to_duplicate = Some(*item);
                                        }

                                        if ui.button("Delete").clicked() {
                                            entry_to_remove = Some(*item);
                                        }
                                    });

                                    // TODO: Add a menu option to match the numshb order (in game convention?).
                                    // Outline the selected mesh in the viewport.
                                    // Check the response first to only have to search for one render mesh.
                                    // TODO: This response check isn't working.
                                    if name_response.hovered() {
                                        *message = Some(EditorMessage::SelectMesh {
                                            mesh_object_name: entry.mesh_object_name.clone(),
                                            mesh_object_subindex: entry.mesh_object_subindex,
                                        });
                                    }
                                }

                                material_label_combo_box(
                                    ui,
                                    &mut entry.material_label,
                                    id.with("matl"),
                                    matl,
                                    valid_material,
                                );
                                ui.end_row();

                                response.inner
                            });
                        }
                    });
                },
            );

            if let Some(i) = entry_to_duplicate {
                let duplicated_entry = modl.entries[i].clone();
                modl.entries.insert(i + 1, duplicated_entry);
            }

            if let Some(i) = entry_to_remove {
                modl.entries.remove(i);
            }

            if let Some(response) = response.final_update() {
                egui_dnd::utils::shift_vec(response.from, response.to, &mut modl.entries);
            }
        });
}

fn has_unused_entries(modl: &ModlData, mesh: &MeshData) -> bool {
    modl.entries.iter().any(|e| {
        !mesh
            .objects
            .iter()
            .any(|mesh| e.mesh_object_name == mesh.name && e.mesh_object_subindex == mesh.subindex)
    })
}

fn missing_mesh_objects<'a>(modl: &ModlData, mesh: &'a MeshData) -> Vec<&'a MeshObjectData> {
    mesh.objects
        .iter()
        .filter(|mesh| {
            !modl
                .entries
                .iter()
                .any(|e| e.mesh_object_name == mesh.name && e.mesh_object_subindex == mesh.subindex)
        })
        .collect()
}

fn edit_modl_file_names(ui: &mut egui::Ui, modl: &mut ModlData) {
    ui.heading("Model Files");
    Grid::new("modl_files_grid").show(ui, |ui| {
        let size = [125.0, 20.0];
        ui.label("Model Name");
        ui.add_sized(size, TextEdit::singleline(&mut modl.model_name));
        ui.end_row();

        ui.label("Skeleton File Name");
        ui.add_sized(size, TextEdit::singleline(&mut modl.skeleton_file_name));
        ui.end_row();

        ui.label("Material File Names");
        for file_name in &mut modl.material_file_names {
            ui.add_sized(size, TextEdit::singleline(file_name));
        }
        ui.end_row();

        ui.label("Animation File Name");
        if let Some(file_name) = modl.animation_file_name.as_mut() {
            ui.add_sized(size, TextEdit::singleline(file_name));
            if ui.button("Remove").clicked() {
                modl.animation_file_name = None;
            }
        } else if ui.button("Add File").clicked() {
            modl.animation_file_name = Some("model.nuanmb".to_string());
        }
        ui.end_row();

        ui.label("Mesh File Name");
        ui.add_sized(size, TextEdit::singleline(&mut modl.mesh_file_name));
        ui.end_row();
    });
}

fn material_label_combo_box(
    ui: &mut egui::Ui,
    material_label: &mut String,
    id: impl egui::AsIdSalt,
    matl: Option<&MatlData>,
    is_valid: bool,
) {
    let text = if is_valid {
        RichText::new(material_label.as_str())
    } else {
        warning_icon_text(ui, material_label)
    };
    egui::ComboBox::from_id_salt(id)
        .selected_text(text)
        .wrap_mode(TextWrapMode::Truncate)
        .width(ui.available_width())
        .show_ui(ui, |ui| {
            // TODO: Just use text boxes if the matl is missing?
            if let Some(matl) = matl {
                for label in matl.entries.iter().map(|e| &e.material_label) {
                    ui.selectable_value(material_label, label.to_string(), label);
                }
            }
        })
        .response
        .on_hover_text(material_label.as_str());
}

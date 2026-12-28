use std::path::Path;

use crate::{
    EditorResponse,
    app::{
        SkelEditorState, SkelMode,
        icon::{draggable_icon, github_button},
    },
    path::folder_editor_title,
    widgets::{DragSlider, enum_combo_box},
};
use egui::{
    Button, CentralPanel, CollapsingHeader, DragValue, Grid, Id, Panel, Response, RichText,
    ScrollArea, TextWrapMode, Ui,
};
use egui_dnd::dnd;
use glam::{Mat4, Quat};
use rfd::FileDialog;
use ssbh_data::{prelude::*, skel_data::BoneData};
use tracing::error;

pub fn skel_editor(
    ctx: &egui::Context,
    folder_name: &Path,
    file_name: &str,
    skel: &mut SkelData,
    state: &mut SkelEditorState,
) -> EditorResponse {
    let mut open = true;
    let mut saved = false;

    let title = folder_editor_title(folder_name, file_name);
    egui::Window::new(format!("Skel Editor ({title})"))
        .resizable(true)
        .open(&mut open)
        .show(ctx, |ui| {
            Panel::top("skel_top_panel").show(ui, |ui| {
                egui::MenuBar::new().ui(ui, |ui| {
                    ui.menu_button("File", |ui| {
                        if ui.button("Save").clicked() {
                            let file = Path::new(folder_name).join(file_name);
                            if let Err(e) = skel.write_to_file(&file) {
                                error!("Failed to save {file:?}: {e}");
                            } else {
                                saved = true;
                            }
                        }

                        if ui.button("Save As...").clicked()
                            && let Some(file) = FileDialog::new()
                                .add_filter("Skel", &["nusktb"])
                                .save_file()
                            && let Err(e) = skel.write_to_file(&file)
                        {
                            error!("Failed to save {file:?}: {e}");
                        }
                    });

                    ui.menu_button("Skeleton", |ui| {
                        if ui
                            .add(
                                Button::new("Match Reference Bone Order...")
                                    .wrap_mode(TextWrapMode::Extend),
                            )
                            .clicked()
                            && let Some(file) = FileDialog::new()
                                .add_filter("Skel", &["nusktb"])
                                .pick_file()
                        {
                            match SkelData::from_file(&file) {
                                Ok(reference) => match_skel_order(skel, &reference),
                                Err(e) => error!("Failed to read {file:?}: {e}"),
                            }
                        }
                    });

                    ui.menu_button("Help", |ui| {
                        if github_button(ui, "Skel Editor Wiki").clicked() {
                            let link =
                                "https://github.com/ScanMountGoat/ssbh_editor/wiki/Skel-Editor";
                            if let Err(e) = open::that(link) {
                                error!("Failed to open {link}: {e}");
                            }
                        }
                    });
                });
            });

            CentralPanel::default().show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.selectable_value(
                        &mut state.mode,
                        SkelMode::List,
                        RichText::new("List").heading(),
                    );
                    ui.selectable_value(
                        &mut state.mode,
                        SkelMode::Hierarchy,
                        RichText::new("Hierarchy").heading(),
                    );
                });
                match state.mode {
                    SkelMode::List => edit_bones_list(ui, skel, state),
                    SkelMode::Hierarchy => edit_bones_hierarchy(ui, skel),
                }
            });
        });

    EditorResponse {
        open,
        changed: false,
        saved,
        message: None,
    }
}

fn edit_bones_list(ui: &mut egui::Ui, skel: &mut SkelData, state: &mut SkelEditorState) {
    Panel::left("skel_edit_left").show(ui, |ui| {
        ScrollArea::vertical()
            .auto_shrink([false; 2])
            .show(ui, |ui| {
                // TODO: Avoid allocating here.
                let mut items: Vec<_> = (0..skel.bones.len()).collect();

                let response = dnd(ui, egui::Id::unique("skel_dnd")).show_vec(
                    &mut items,
                    |ui, item_index, handle, _| {
                        // Making this any smaller breaks centering likely due to padding.
                        let row_height = 22.0;

                        ui.allocate_ui(egui::vec2(ui.available_width(), row_height), |ui| {
                            ui.with_layout(
                                egui::Layout::left_to_right(egui::Align::Center),
                                |ui| {
                                    let entry = &skel.bones[*item_index];

                                    handle.ui(ui, |ui| {
                                        draggable_icon(ui);
                                    });

                                    // Truncate long labels.
                                    ui.style_mut().wrap_mode = Some(TextWrapMode::Truncate);

                                    let response = ui.selectable_label(
                                        state.selected_bone_index == Some(*item_index),
                                        &entry.name,
                                    );
                                    if response.clicked() {
                                        state.selected_bone_index = Some(*item_index);
                                    }
                                },
                            );
                        });
                    },
                );

                if let Some(response) = response.final_update() {
                    skel.bones = move_bone(response.from, response.to, &skel.bones);
                }
            });
    });

    CentralPanel::default().show(ui, |ui| {
        // TODO: Do this without clone?
        let other_bones = skel.bones.clone();

        if let Some(i) = state.selected_bone_index
            && let Some(bone) = skel.bones.get_mut(i)
        {
            Grid::new("skel_grid").num_columns(2).show(ui, |ui| {
                ui.label("Parent Bone");
                let parent_bone_name = bone
                    .parent_index
                    .and_then(|i| other_bones.get(i))
                    .map(|p| p.name.as_str())
                    .unwrap_or("None");

                egui::ComboBox::from_id_salt("skel_parent_bone")
                    .selected_text(parent_bone_name)
                    .width(250.0)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut bone.parent_index, None, "None");
                        ui.separator();
                        // TODO: Is there a way to make this not O(N)?
                        for (other_i, other_bone) in other_bones.iter().enumerate() {
                            if i != other_i {
                                ui.selectable_value(
                                    &mut bone.parent_index,
                                    Some(other_i),
                                    &other_bone.name,
                                );
                            }
                        }
                    });
                ui.end_row();

                ui.label("Billboard Type");
                enum_combo_box(ui, "skel_bone_billboard", &mut bone.billboard_type);
                ui.end_row();

                // TODO: decompose to TRS and apply only on change to preserve values
                let (mut scale, mut rotation, mut translation) =
                    bone.transform.to_scale_rotation_translation();

                ui.label("Translation X");
                if edit_float(ui, &mut translation.x).changed() {
                    bone.transform =
                        Mat4::from_scale_rotation_translation(scale, rotation, translation);
                }
                ui.end_row();

                ui.label("Translation Y");
                if edit_float(ui, &mut translation.y).changed() {
                    bone.transform =
                        Mat4::from_scale_rotation_translation(scale, rotation, translation);
                }
                ui.end_row();

                ui.label("Translation Z");
                if edit_float(ui, &mut translation.z).changed() {
                    bone.transform =
                        Mat4::from_scale_rotation_translation(scale, rotation, translation);
                }
                ui.end_row();

                // TODO: euler?
                ui.label("Rotation");
                if edit_quat(ui, Id::unique("skel_rot_quat"), &mut rotation) {
                    bone.transform =
                        Mat4::from_scale_rotation_translation(scale, rotation, translation);
                }
                ui.end_row();

                // TODO: only change when pressing enter.
                // TODO: prevent zero values?
                ui.label("Scale X");
                if edit_float(ui, &mut scale.x).changed() {
                    bone.transform =
                        Mat4::from_scale_rotation_translation(scale, rotation, translation);
                }
                ui.end_row();

                ui.label("Scale Y");
                if edit_float(ui, &mut scale.y).changed() {
                    bone.transform =
                        Mat4::from_scale_rotation_translation(scale, rotation, translation);
                }
                ui.end_row();

                ui.label("Scale Z");
                if edit_float(ui, &mut scale.z).changed() {
                    bone.transform =
                        Mat4::from_scale_rotation_translation(scale, rotation, translation);
                }
                ui.end_row();
            });
        }
    });
}

fn edit_float(ui: &mut Ui, value: &mut f32) -> Response {
    ui.add(DragValue::new(value).update_while_editing(false))
}

fn edit_quat(ui: &mut Ui, id: egui::Id, value: &mut Quat) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        changed |= ui
            .add(DragSlider::new(id.with("x"), &mut value.x).width(40.0))
            .changed();
        changed |= ui
            .add(DragSlider::new(id.with("y"), &mut value.y).width(40.0))
            .changed();
        changed |= ui
            .add(DragSlider::new(id.with("z"), &mut value.z).width(40.0))
            .changed();
        changed |= ui
            .add(DragSlider::new(id.with("w"), &mut value.w).width(40.0))
            .changed();
    });
    changed
}

fn move_bone(from: usize, to: usize, bones: &[BoneData]) -> Vec<BoneData> {
    // Create a mapping from old indices to new bone indices.
    // This lets us update the bones and parents in one step.
    let mut new_bone_indices: Vec<_> = (0..bones.len()).collect();
    egui_dnd::utils::shift_vec(from, to, &mut new_bone_indices);

    // TODO: Is there a better way to handle invalid parent indices?
    new_bone_indices
        .iter()
        .map(|i| BoneData {
            parent_index: bones[*i]
                .parent_index
                .and_then(|p| new_bone_indices.iter().position(|new_i| *new_i == p)),
            ..bones[*i].clone()
        })
        .collect()
}

fn edit_bones_hierarchy(ui: &mut egui::Ui, skel: &mut SkelData) {
    ScrollArea::vertical()
        .auto_shrink([false; 2])
        .show(ui, |ui| {
            for (i, bone) in skel.bones.iter().enumerate() {
                if bone.parent_index.is_none() {
                    display_bones_recursive(ui, i, &skel.bones);
                }
            }
        });
}

fn display_bones_recursive(ui: &mut egui::Ui, root_index: usize, bones: &[BoneData]) {
    // TODO: Does this handle cycles?
    // Don't assume bone names are unique.
    let name = &bones[root_index].name;
    let id = ui.make_persistent_id("skel").with(name).with(root_index);

    CollapsingHeader::new(name)
        .id_salt(id)
        .default_open(true)
        .show(ui, |ui| {
            // Recursively iterate over the child bones.
            for (i, _) in bones
                .iter()
                .enumerate()
                .filter(|(_, b)| b.parent_index == Some(root_index))
            {
                display_bones_recursive(ui, i, bones);
            }
        });
}

fn match_skel_order(skel: &mut SkelData, reference: &SkelData) {
    // TODO: Sort by helper bones, swing bones, etc for added bones?
    // TODO: This won't correctly handle added bones.
    skel.bones.sort_by_key(|o| {
        // The sort is stable, so unmatched bones will be placed at the end in the same order.
        reference
            .bones
            .iter()
            .position(|r| r.name == o.name)
            .unwrap_or(reference.bones.len())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    use glam::Mat4;
    use ssbh_data::skel_data::{BillboardType, BoneData};

    #[test]
    fn skel_order_empty_reference() {
        let mut skel = SkelData {
            major_version: 1,
            minor_version: 0,
            bones: vec![
                BoneData {
                    name: "a".to_owned(),
                    transform: Mat4::IDENTITY,
                    parent_index: None,
                    billboard_type: BillboardType::Disabled,
                },
                BoneData {
                    name: "b".to_owned(),
                    transform: Mat4::IDENTITY,
                    parent_index: None,
                    billboard_type: BillboardType::Disabled,
                },
                BoneData {
                    name: "c".to_owned(),
                    transform: Mat4::IDENTITY,
                    parent_index: None,
                    billboard_type: BillboardType::Disabled,
                },
            ],
        };

        let reference = SkelData {
            major_version: 1,
            minor_version: 0,
            bones: Vec::new(),
        };

        match_skel_order(&mut skel, &reference);

        assert_eq!("a", skel.bones[0].name);
        assert_eq!("b", skel.bones[1].name);
        assert_eq!("c", skel.bones[2].name);
    }

    #[test]
    fn skel_order_added_bonees() {
        let mut skel = SkelData {
            major_version: 1,
            minor_version: 0,
            bones: vec![
                BoneData {
                    name: "a".to_owned(),
                    transform: Mat4::IDENTITY,
                    parent_index: None,
                    billboard_type: BillboardType::Disabled,
                },
                BoneData {
                    name: "b".to_owned(),
                    transform: Mat4::IDENTITY,
                    parent_index: None,
                    billboard_type: BillboardType::Disabled,
                },
                BoneData {
                    name: "c".to_owned(),
                    transform: Mat4::IDENTITY,
                    parent_index: None,
                    billboard_type: BillboardType::Disabled,
                },
            ],
        };

        let reference = SkelData {
            major_version: 1,
            minor_version: 0,
            bones: vec![BoneData {
                name: "c".to_owned(),
                transform: Mat4::IDENTITY,
                parent_index: None,
                billboard_type: BillboardType::Disabled,
            }],
        };

        match_skel_order(&mut skel, &reference);

        assert_eq!("c", skel.bones[0].name);
        assert_eq!("a", skel.bones[1].name);
        assert_eq!("b", skel.bones[2].name);
    }

    #[test]
    fn swap_bones_same_indices() {
        let before = vec![
            BoneData {
                name: "a".to_owned(),
                transform: Mat4::IDENTITY,
                parent_index: None,
                billboard_type: BillboardType::Disabled,
            },
            BoneData {
                name: "b".to_owned(),
                transform: Mat4::IDENTITY,
                parent_index: Some(0),
                billboard_type: BillboardType::Disabled,
            },
        ];

        let after = move_bone(0, 0, &before);
        assert_eq!(before, after);
    }

    #[test]
    fn swap_bones_different_indices() {
        let before = vec![
            BoneData {
                name: "a".to_owned(),
                transform: Mat4::IDENTITY,
                parent_index: None,
                billboard_type: BillboardType::Disabled,
            },
            BoneData {
                name: "b".to_owned(),
                transform: Mat4::IDENTITY,
                parent_index: Some(0),
                billboard_type: BillboardType::Disabled,
            },
        ];

        // The target index is 1 higher than expected when moving down.
        let after = move_bone(0, 2, &before);
        assert_eq!(
            vec![
                BoneData {
                    name: "b".to_owned(),
                    transform: Mat4::IDENTITY,
                    parent_index: Some(1),
                    billboard_type: BillboardType::Disabled,
                },
                BoneData {
                    name: "a".to_owned(),
                    transform: Mat4::IDENTITY,
                    parent_index: None,
                    billboard_type: BillboardType::Disabled,
                },
            ],
            after
        );
    }

    #[test]
    fn swap_bones_with_parents() {
        let before = vec![
            BoneData {
                name: "a".to_owned(),
                transform: Mat4::IDENTITY,
                parent_index: Some(1),
                billboard_type: BillboardType::Disabled,
            },
            BoneData {
                name: "b".to_owned(),
                transform: Mat4::IDENTITY,
                parent_index: Some(0),
                billboard_type: BillboardType::Disabled,
            },
            BoneData {
                name: "c".to_owned(),
                transform: Mat4::IDENTITY,
                parent_index: Some(0),
                billboard_type: BillboardType::Disabled,
            },
            BoneData {
                name: "d".to_owned(),
                transform: Mat4::IDENTITY,
                parent_index: Some(2),
                billboard_type: BillboardType::Disabled,
            },
        ];

        // Swap b and c.
        // The bones should still point to the correct parents.
        let after = move_bone(1, 3, &before);
        assert_eq!(
            vec![
                BoneData {
                    name: "a".to_owned(),
                    transform: Mat4::IDENTITY,
                    parent_index: Some(2),
                    billboard_type: BillboardType::Disabled,
                },
                BoneData {
                    name: "c".to_owned(),
                    transform: Mat4::IDENTITY,
                    parent_index: Some(0),
                    billboard_type: BillboardType::Disabled,
                },
                BoneData {
                    name: "b".to_owned(),
                    transform: Mat4::IDENTITY,
                    parent_index: Some(0),
                    billboard_type: BillboardType::Disabled,
                },
                BoneData {
                    name: "d".to_owned(),
                    transform: Mat4::IDENTITY,
                    parent_index: Some(1),
                    billboard_type: BillboardType::Disabled,
                },
            ],
            after
        );
    }
}

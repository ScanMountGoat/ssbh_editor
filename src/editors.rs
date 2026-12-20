use std::io::Cursor;

use crate::{
    EditorResponse, FileResult,
    app::{AnimEditorState, HlpbEditorState, MeshEditorState, ModlEditorState, SkelEditorState},
    editors::{
        adj::adj_editor, anim::anim_editor, hlpb::hlpb_editor, mesh::mesh_editor,
        meshex::meshex_editor, modl::modl_editor, skel::skel_editor,
    },
    model_folder::{FileChanged, ModelFolderState},
};
use egui::Context;
use ssbh_data::prelude::*;
use ssbh_wgpu::ModelFiles;
use tracing::error;

pub mod adj;
pub mod anim;
pub mod hlpb;
pub mod matl;
pub mod mesh;
pub mod meshex;
pub mod modl;
pub mod nutexb;
pub mod skel;

/// The logic required to open and close an editor window from an open file index.
pub trait Editor {
    type EditorState;

    // TODO: Find a way to simplify these parameters.
    // Merge the open index with the editor state?
    fn editor(
        ctx: &Context,
        model: &mut ModelFolderState,
        open_file_index: &mut Option<usize>,
        state: &mut Self::EditorState,
    ) -> Option<EditorResponse>;

    fn set_changed(response: &EditorResponse, changed: &mut FileChanged, index: usize);
}

impl Editor for AdjData {
    type EditorState = ();

    fn editor(
        ctx: &Context,
        model: &mut ModelFolderState,
        open_file_index: &mut Option<usize>,
        _: &mut Self::EditorState,
    ) -> Option<EditorResponse> {
        let (name, adj) = get_file_to_edit(&mut model.model.adjs, *open_file_index)?;
        let original_bytes = to_bytes(adj);
        let response = adj_editor(
            ctx,
            &model.folder_path,
            name,
            adj,
            find_file(&model.model.meshes, "model.numshb"),
            model
                .validation
                .adj_errors
                .get(open_file_index.as_ref()?)
                .map(|e| e.as_slice())
                .unwrap_or_default(),
        );
        Some(check_changes(&original_bytes, adj, response))
    }

    fn set_changed(response: &EditorResponse, changed: &mut FileChanged, index: usize) {
        response.set_changed(&mut changed.adjs[index]);
    }
}

impl Editor for HlpbData {
    type EditorState = HlpbEditorState;

    fn editor(
        ctx: &Context,
        model: &mut ModelFolderState,
        open_file_index: &mut Option<usize>,
        state: &mut Self::EditorState,
    ) -> Option<EditorResponse> {
        let (name, hlpb) = get_file_to_edit(&mut model.model.hlpbs, *open_file_index)?;
        let original_bytes = to_bytes(hlpb);
        let response = hlpb_editor(
            ctx,
            &model.folder_path,
            name,
            hlpb,
            find_file(&model.model.skels, "model.nusktb"),
            state,
        );
        Some(check_changes(&original_bytes, hlpb, response))
    }

    fn set_changed(response: &EditorResponse, changed: &mut FileChanged, index: usize) {
        response.set_changed(&mut changed.hlpbs[index])
    }
}

impl Editor for SkelData {
    type EditorState = SkelEditorState;

    fn editor(
        ctx: &Context,
        model: &mut ModelFolderState,
        open_file_index: &mut Option<usize>,
        state: &mut Self::EditorState,
    ) -> Option<EditorResponse> {
        let (name, skel) = get_file_to_edit(&mut model.model.skels, *open_file_index)?;
        let original_bytes = to_bytes(skel);
        let response = skel_editor(ctx, &model.folder_path, name, skel, state);
        Some(check_changes(&original_bytes, skel, response))
    }

    fn set_changed(response: &EditorResponse, changed: &mut FileChanged, index: usize) {
        response.set_changed(&mut changed.skels[index])
    }
}

impl Editor for AnimData {
    type EditorState = AnimEditorState;

    fn editor(
        ctx: &Context,
        model: &mut ModelFolderState,
        open_file_index: &mut Option<usize>,
        state: &mut Self::EditorState,
    ) -> Option<EditorResponse> {
        let (name, anim) = get_file_to_edit(&mut model.model.anims, *open_file_index)?;
        let original_bytes = to_bytes(anim);
        let response = anim_editor(ctx, &model.folder_path, name, anim, state);
        Some(check_changes(&original_bytes, anim, response))
    }

    fn set_changed(response: &EditorResponse, changed: &mut FileChanged, index: usize) {
        response.set_changed(&mut changed.anims[index])
    }
}

impl Editor for MeshExData {
    type EditorState = ();

    fn editor(
        ctx: &Context,
        model: &mut ModelFolderState,
        open_file_index: &mut Option<usize>,
        _: &mut Self::EditorState,
    ) -> Option<EditorResponse> {
        let (name, meshex) = get_file_to_edit(&mut model.model.meshexes, *open_file_index)?;
        let original_bytes = to_bytes(meshex);
        let response = meshex_editor(
            ctx,
            &model.folder_path,
            name,
            meshex,
            find_file(&model.model.meshes, "model.numshb"),
        );
        Some(check_changes(&original_bytes, meshex, response))
    }

    fn set_changed(response: &EditorResponse, changed: &mut FileChanged, index: usize) {
        response.set_changed(&mut changed.meshexes[index])
    }
}

impl Editor for MeshData {
    type EditorState = MeshEditorState;

    fn editor(
        ctx: &Context,
        model: &mut ModelFolderState,
        open_file_index: &mut Option<usize>,
        state: &mut Self::EditorState,
    ) -> Option<EditorResponse> {
        let (name, mesh) = get_file_to_edit(&mut model.model.meshes, *open_file_index)?;
        let orginal_bytes = to_bytes(mesh);
        let response = mesh_editor(
            ctx,
            &model.folder_path,
            name,
            mesh,
            find_file(&model.model.skels, "model.nusktb"),
            model
                .validation
                .mesh_errors
                .get(open_file_index.as_ref()?)
                .map(|e| e.as_slice())
                .unwrap_or_default(),
            state,
        );
        Some(check_changes(&orginal_bytes, mesh, response))
    }

    fn set_changed(response: &EditorResponse, changed: &mut FileChanged, index: usize) {
        response.set_changed(&mut changed.meshes[index])
    }
}

pub fn to_bytes<T: SsbhData>(value: &T) -> Vec<u8> {
    // TODO: Find a faster alternative to binrw for optimizing MeshData diffing.
    // TODO: serialize the SsbhData types directly to avoid potential errors when converting to ssbh_lib?
    let mut writer = Cursor::new(Vec::new());
    match value.write(&mut writer) {
        Ok(_) => writer.into_inner(),
        Err(e) => {
            error!("Error saving {}: {e:?}", std::any::type_name::<T>());
            Vec::new()
        }
    }
}

impl Editor for ModlData {
    type EditorState = ModlEditorState;
    fn editor(
        ctx: &Context,
        model: &mut ModelFolderState,
        open_file_index: &mut Option<usize>,
        state: &mut Self::EditorState,
    ) -> Option<EditorResponse> {
        let (name, modl) = get_file_to_edit(&mut model.model.modls, *open_file_index)?;
        let original_bytes = to_bytes(modl);
        let response = modl_editor(
            ctx,
            &model.folder_path,
            name,
            modl,
            find_file(&model.model.meshes, "model.numshb"),
            find_file(&model.model.matls, "model.numatb"),
            model
                .validation
                .modl_errors
                .get(open_file_index.as_ref()?)
                .map(|e| e.as_slice())
                .unwrap_or_default(),
            state,
        );
        Some(check_changes(&original_bytes, modl, response))
    }

    fn set_changed(response: &EditorResponse, changed: &mut FileChanged, index: usize) {
        response.set_changed(&mut changed.modls[index])
    }
}

pub fn check_changes<T: SsbhData>(
    original_bytes: &[u8],
    edited: &T,
    response: EditorResponse,
) -> EditorResponse {
    // Don't compare values directly since PartialEq is not reflexive.
    // A single NaN would mark the file as always changed.
    // Writing to bytes is cheap enough since files are small and we only check open editors.
    let edited_bytes = to_bytes(edited);

    let changed = &edited_bytes != original_bytes;
    EditorResponse {
        changed,
        ..response
    }
}

fn get_file_to_edit<T>(
    files: &mut ModelFiles<T>,
    index: Option<usize>,
) -> Option<(&mut String, &mut T)> {
    index
        .and_then(|index| files.get_mut(index))
        .and_then(|(name, file)| Some((name, file.as_mut()?)))
}

fn find_file<'a, T>(files: &'a [(String, FileResult<T>)], name: &str) -> Option<&'a T> {
    files
        .iter()
        .find(|(f, _)| f == name)
        .and_then(|(_, m)| m.as_ref())
}

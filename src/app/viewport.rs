use std::collections::HashSet;

use egui::Ui;
use egui_wgpu::{CallbackResources, CallbackTrait, ScreenDescriptor};

use crate::{CameraState, RenderState};

pub struct ViewportCallback {
    pub width: f32,
    pub height: f32,
    pub scale_factor: f32,
    pub draw_bone_names: bool,
    pub mvp_matrix: glam::Mat4,
    pub hidden_collisions: Vec<HashSet<u64>>,
}

impl CallbackTrait for ViewportCallback {
    fn prepare(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        _screen_descriptor: &ScreenDescriptor,
        egui_encoder: &mut wgpu::CommandEncoder,
        callback_resources: &mut CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        let state: &mut RenderState = callback_resources.get_mut().unwrap();

        state.renderer.begin_render_models(
            egui_encoder,
            &state.render_models,
            state.shared_data.database(),
            &state.model_render_options,
        );

        // TODO: Make the font size configurable.
        if state.model_render_options.draw_bones && self.draw_bone_names {
            state.bone_name_renderer.prepare(
                device,
                queue,
                &state.render_models,
                self.width as u32,
                self.height as u32,
                self.mvp_matrix,
                18.0 * self.scale_factor,
            );
        }

        Vec::new()
    }

    fn paint(
        &self,
        _info: egui::PaintCallbackInfo,
        render_pass: &mut wgpu::RenderPass<'static>,
        callback_resources: &egui_wgpu::CallbackResources,
    ) {
        let state: &RenderState = callback_resources.get().unwrap();
        state.renderer.end_render_models(render_pass);

        for (render_model, hidden_collisions) in state
            .render_models
            .iter()
            .zip(self.hidden_collisions.iter())
        {
            state
                .renderer
                .render_swing(render_pass, render_model, hidden_collisions);
        }

        if state.model_render_options.draw_bones && self.draw_bone_names {
            state.bone_name_renderer.render(render_pass);
        }
    }
}

pub fn handle_viewport_input(ui: &mut Ui, camera: &mut CameraState, height: f32) {
    // It's possible to interact with the UI with the mouse over the viewport.
    // Disable tracking the mouse in this case to prevent unwanted camera rotations.
    // This mostly affects resizing the left and right side panels.
    let ui_contains_pointer = ui.ui_contains_pointer();
    if !ui.egui_wants_keyboard_input() && !ui.egui_is_using_pointer() {
        ui.input(|input| {
            // Handle camera input here to get the viewport's actual size.
            if ui_contains_pointer {
                if input.pointer.primary_pressed() {
                    camera.is_mouse_primary_drag = true;
                }
                if input.pointer.secondary_pressed() {
                    camera.is_mouse_secondary_drag = true;
                }
            }
            if input.pointer.primary_released() {
                camera.is_mouse_primary_drag = false;
            }
            if input.pointer.secondary_released() {
                camera.is_mouse_secondary_drag = false;
            }
            if camera.is_mouse_primary_drag {
                // Left click rotation.
                // Swap XY so that dragging left right rotates left right.
                let delta = input.pointer.delta();
                camera.values.rotation_radians.x += delta.y * 0.01;
                camera.values.rotation_radians.y += delta.x * 0.01;
            }
            if camera.is_mouse_secondary_drag {
                // Right click panning.
                // Translate an equivalent distance in screen space based on the camera.
                // The viewport height and vertical field of view define the conversion.
                let fac =
                    camera.values.fov_y_radians.sin() * camera.values.translation.z.abs() / height;

                // Negate y so that dragging up "drags" the model up.
                let delta = input.pointer.delta();
                camera.values.translation.x += delta.x * fac;
                camera.values.translation.y -= delta.y * fac;
            }
            if ui_contains_pointer {
                // Scale zoom speed with distance to make it easier to zoom out large scenes.
                let delta_z =
                    input.smooth_scroll_delta.y * camera.values.translation.z.abs() * 0.002;
                // Clamp to prevent the user from zooming through the origin.
                camera.values.translation.z = (camera.values.translation.z + delta_z).min(-1.0);
            }
            if input.key_down(egui::Key::ArrowLeft) {
                camera.values.translation.x += 0.25;
            }
            if input.key_down(egui::Key::ArrowRight) {
                camera.values.translation.x -= 0.25;
            }
            if input.key_down(egui::Key::ArrowUp) {
                camera.values.translation.y -= 0.25;
            }
            if input.key_down(egui::Key::ArrowDown) {
                camera.values.translation.y += 0.25;
            }
        });
    }
}

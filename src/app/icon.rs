use egui::{Color32, ImageSource, Label, Rect, Response, RichText, Ui};

use crate::{
    app::{ICON_SIZE, ICON_TEXT_SIZE},
    style::{error_color, text_color, warning_color},
};

pub fn draggable_icon(ui: &mut Ui) -> Response {
    ui.add(
        egui::Image::new(egui::include_image!("../icons/grip-vertical-lucide.svg"))
            .tint(text_color(ui))
            .fit_to_exact_size(egui::vec2(20.0, 20.0)),
    )
}

// All the icons are designed to render properly at 16x16 pixels.
pub fn mesh_icon(ui: &mut Ui) {
    file_icon(ui, egui::include_image!("../icons/mesh.svg"))
}

pub fn matl_icon(ui: &mut Ui) {
    file_icon(ui, egui::include_image!("../icons/matl.svg"))
}

pub fn adj_icon(ui: &mut Ui) {
    file_icon(ui, egui::include_image!("../icons/adj.svg"))
}

pub fn anim_icon(ui: &mut Ui) {
    file_icon(ui, egui::include_image!("../icons/anim.svg"))
}

pub fn skel_icon(ui: &mut Ui) {
    file_icon(ui, egui::include_image!("../icons/skel.svg"))
}

pub fn hlpb_icon(ui: &mut Ui) {
    file_icon(ui, egui::include_image!("../icons/hlpb.svg"))
}

fn file_icon(ui: &mut Ui, image: ImageSource) {
    // Center within a larger container in the file list.
    let (_, outer_rect) = ui.allocate_space(egui::vec2(20.0, 20.0));

    let rect = Rect::from_center_size(outer_rect.center(), egui::vec2(16.0, 16.0));

    let image = egui::Image::new(image)
        .tint(text_color(ui))
        .fit_to_exact_size(egui::vec2(16.0, 16.0));

    image.paint_at(ui, rect);
}

pub fn folder_closed_icon() -> egui::Image<'static> {
    // Modified from the original source to remove padding.
    egui::Image::new(egui::include_image!("../icons/folder-closed-lucide.svg"))
}

pub fn folder_open_icon() -> egui::Image<'static> {
    // Modified from the original source to remove padding.
    egui::Image::new(egui::include_image!("../icons/folder-open-lucide.svg"))
}

pub fn github_button(ui: &mut Ui, text: &str) -> Response {
    // https://brand.github.com/foundations/logo
    ui.add(
        egui::Button::image_and_text(
            egui::Image::new(egui::include_image!(
                "../icons/GitHub_Invertocat_White_Clearspace.svg"
            ))
            .tint(text_color(ui)),
            text,
        )
        .wrap_mode(egui::TextWrapMode::Extend),
    )
}

pub fn empty_icon(ui: &mut Ui) {
    ui.allocate_space(egui::vec2(ICON_SIZE, ICON_SIZE));
}

pub fn missing_icon(ui: &mut Ui) -> Response {
    ui.add_sized(
        [ICON_SIZE, ICON_SIZE],
        Label::new(RichText::new("⚠").size(ICON_TEXT_SIZE)),
    )
}

pub fn warning_icon(ui: &mut Ui) -> Response {
    let text = RichText::new("⚠").strong().color(warning_color(ui));
    let label = Label::new(text.size(ICON_TEXT_SIZE));
    ui.add_sized([ICON_SIZE, ICON_SIZE], label)
}

pub fn error_icon(ui: &mut Ui) -> Response {
    let text = RichText::new("⚠").strong().color(error_color(ui));
    let label = Label::new(text.size(ICON_TEXT_SIZE));
    ui.add_sized([ICON_SIZE, ICON_SIZE], label)
}

pub fn red_checkerboard(ui: &mut Ui) -> Response {
    ui.add(
        egui::Image::new(egui::include_image!("../icons/checkerboard.svg"))
            .tint(Color32::RED)
            .fit_to_exact_size(egui::vec2(16.0, 16.0)),
    )
}

pub fn yellow_checkerboard(ui: &mut Ui) -> Response {
    ui.add(
        egui::Image::new(egui::include_image!("../icons/checkerboard.svg"))
            .tint(Color32::YELLOW)
            .fit_to_exact_size(egui::vec2(16.0, 16.0)),
    )
}

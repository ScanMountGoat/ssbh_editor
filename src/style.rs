use std::{collections::BTreeMap, sync::Arc};

use egui::{
    Color32, Context, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Stroke, Style,
    TextStyle, Theme, ThemePreference, Visuals,
    style::{WidgetVisuals, Widgets},
};

use crate::{FONT_BYTES, preferences::AppPreferences};

pub fn update_color_theme(preferences: &AppPreferences, ctx: &egui::Context) {
    // Never follow the system theme.
    if preferences.dark_mode {
        ctx.set_theme(ThemePreference::Dark);
    } else {
        ctx.set_theme(ThemePreference::Light);
    }
}

pub fn text_color(ctx: &Context) -> Color32 {
    match ctx.theme() {
        Theme::Dark => TEXT_COLOR_DARK,
        Theme::Light => TEXT_COLOR_LIGHT,
    }
}

pub fn initialize_styles(ctx: &Context) {
    ctx.set_style_of(
        Theme::Dark,
        Style {
            text_styles: default_text_styles(),
            visuals: Visuals {
                widgets: widgets_dark(),
                ..Visuals::dark()
            },
            ..Default::default()
        },
    );
    ctx.set_style_of(
        Theme::Light,
        Style {
            text_styles: default_text_styles(),
            visuals: Visuals {
                widgets: widgets_light(),
                ..Visuals::light()
            },
            ..Default::default()
        },
    );
    ctx.set_fonts(default_fonts());
}

fn default_fonts() -> FontDefinitions {
    // The default fonts don't have very good legibility on some displays.
    // The default fonts also don't support Japanese or Chinese characters.
    // These languages are required to display some user mods correctly.
    let mut fonts = FontDefinitions::default();

    fonts.font_data.insert(
        "noto".to_owned(),
        Arc::new(FontData::from_owned(FONT_BYTES.clone())),
    );
    // Use the same font for monospace for a consistent look for numeric digits
    fonts
        .families
        .entry(FontFamily::Monospace)
        .or_default()
        .insert(0, "noto".to_owned());
    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, "noto".to_owned());

    fonts
}

pub fn default_text_styles() -> BTreeMap<TextStyle, FontId> {
    // Modified from the default theme.
    let mut text_styles = BTreeMap::new();
    text_styles.insert(TextStyle::Small, FontId::new(9.0, FontFamily::Proportional));
    text_styles.insert(TextStyle::Body, FontId::new(12.5, FontFamily::Proportional));
    text_styles.insert(
        TextStyle::Button,
        FontId::new(12.5, FontFamily::Proportional),
    );
    text_styles.insert(
        TextStyle::Heading,
        FontId::new(18.0, FontFamily::Proportional),
    );
    // Use a consistent font for sliders and drag values.
    text_styles.insert(
        TextStyle::Monospace,
        FontId::new(12.5, FontFamily::Proportional),
    );
    text_styles
}

const TEXT_COLOR_DARK: Color32 = Color32::from_gray(200);
const TEXT_COLOR_LIGHT: Color32 = Color32::from_gray(40);

pub fn widgets_dark() -> Widgets {
    // Modified from the default theme to have higher text contrast.
    Widgets {
        noninteractive: WidgetVisuals {
            weak_bg_fill: Color32::from_gray(27),
            bg_fill: Color32::from_gray(27),
            bg_stroke: Stroke::new(1.0f32, Color32::from_gray(60)), // separators, indentation lines, windows outlines
            fg_stroke: Stroke::new(1.0f32, TEXT_COLOR_DARK),        // normal text color
            corner_radius: CornerRadius::same(2),
            expansion: 0.0,
        },
        inactive: WidgetVisuals {
            weak_bg_fill: Color32::from_gray(60), // button background
            bg_fill: Color32::from_gray(60),      // checkbox background
            bg_stroke: Default::default(),
            fg_stroke: Stroke::new(1.0f32, TEXT_COLOR_DARK), // button text
            corner_radius: CornerRadius::same(2),
            expansion: 0.0,
        },
        hovered: WidgetVisuals {
            weak_bg_fill: Color32::from_gray(70),
            bg_fill: Color32::from_gray(70),
            bg_stroke: Stroke::new(1.0f32, Color32::from_gray(150)), // e.g. hover over window edge or button
            fg_stroke: Stroke::new(1.5f32, Color32::from_gray(255)),
            corner_radius: CornerRadius::same(3),
            expansion: 1.0,
        },
        active: WidgetVisuals {
            weak_bg_fill: Color32::from_gray(55),
            bg_fill: Color32::from_gray(55),
            bg_stroke: Stroke::new(1.0f32, Color32::from_gray(255)),
            fg_stroke: Stroke::new(2.0f32, Color32::from_gray(255)),
            corner_radius: CornerRadius::same(2),
            expansion: 1.0,
        },
        open: WidgetVisuals {
            weak_bg_fill: Color32::from_gray(27),
            bg_fill: Color32::from_gray(27),
            bg_stroke: Stroke::new(1.0f32, Color32::from_gray(60)),
            fg_stroke: Stroke::new(1.0f32, TEXT_COLOR_DARK),
            corner_radius: CornerRadius::same(2),
            expansion: 0.0,
        },
    }
}

pub fn widgets_light() -> Widgets {
    // TODO: Make it more obvious when a label is hovered.
    Widgets {
        noninteractive: WidgetVisuals {
            weak_bg_fill: Color32::from_gray(248),
            bg_fill: Color32::from_gray(248),
            bg_stroke: Stroke::new(1.0f32, Color32::from_gray(190)), // separators, indentation lines, windows outlines
            fg_stroke: Stroke::new(1.0f32, TEXT_COLOR_LIGHT),        // normal text color
            corner_radius: CornerRadius::same(2),
            expansion: 0.0,
        },
        inactive: WidgetVisuals {
            weak_bg_fill: Color32::from_gray(230), // button background
            bg_fill: Color32::from_gray(230),      // checkbox background
            bg_stroke: Default::default(),
            fg_stroke: Stroke::new(1.0f32, TEXT_COLOR_LIGHT), // button text
            corner_radius: CornerRadius::same(2),
            expansion: 0.0,
        },
        hovered: WidgetVisuals {
            weak_bg_fill: Color32::from_gray(220),
            bg_fill: Color32::from_gray(220),
            bg_stroke: Stroke::new(1.0f32, Color32::from_gray(105)), // e.g. hover over window edge or button
            fg_stroke: Stroke::new(1.5f32, Color32::BLACK),
            corner_radius: CornerRadius::same(3),
            expansion: 1.0,
        },
        active: WidgetVisuals {
            weak_bg_fill: Color32::from_gray(165),
            bg_fill: Color32::from_gray(165),
            bg_stroke: Stroke::new(1.0f32, Color32::BLACK),
            fg_stroke: Stroke::new(2.0f32, Color32::BLACK),
            corner_radius: CornerRadius::same(2),
            expansion: 1.0,
        },
        open: WidgetVisuals {
            weak_bg_fill: Color32::from_gray(220),
            bg_fill: Color32::from_gray(220),
            bg_stroke: Stroke::new(1.0f32, Color32::from_gray(160)),
            fg_stroke: Stroke::new(1.0f32, TEXT_COLOR_LIGHT),
            corner_radius: CornerRadius::same(2),
            expansion: 0.0,
        },
    }
}

pub fn warning_color(ctx: &Context) -> Color32 {
    match ctx.theme() {
        Theme::Dark => Color32::from_rgb(255, 210, 0),
        Theme::Light => Color32::from_rgb(191, 158, 0),
    }
}

pub fn error_color(ctx: &Context) -> Color32 {
    match ctx.theme() {
        Theme::Dark => Color32::from_rgb(240, 80, 80),
        Theme::Light => Color32::from_rgb(240, 80, 80),
    }
}

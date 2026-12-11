// SPDX-License-Identifier: AGPL-3.0-only
// SPDX-FileCopyrightText: 2026 Artem Boiko / DataDrivenConstruction.io and OpenConstructionDesign Contributors
//! Hưng Trí Design brand: window icon, product mark and organization link.

use ddc_ui::theme::space;
use ddc_ui::typo::Role;
use ddc_ui::{Catalog, Theme};
use egui::{self, RichText, TextureHandle, TextureOptions, Vec2};
use std::io::Cursor;

pub const PRODUCT: &str = "Hưng Trí Design";
pub const URL_ORGANIZATION: &str = "https://hungtri.com";

const LOGO: &[u8] = include_bytes!("../data/brand/hungtri-logo.png");

fn logo_pixels() -> Option<(usize, usize, Vec<u8>)> {
    let mut decoder = png::Decoder::new(Cursor::new(LOGO));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).ok()?;
    let (width, height) = (info.width as usize, info.height as usize);
    let channels = match info.color_type {
        png::ColorType::Rgb => 3,
        png::ColorType::Rgba => 4,
        png::ColorType::Grayscale => 1,
        png::ColorType::GrayscaleAlpha => 2,
        png::ColorType::Indexed => return None,
    };
    let pixels = &buf[..info.buffer_size()];
    let mut rgba = Vec::with_capacity(width * height * 4);
    for pixel in pixels.chunks_exact(channels) {
        match info.color_type {
            png::ColorType::Rgb => rgba.extend_from_slice(&[pixel[0], pixel[1], pixel[2], 255]),
            png::ColorType::Rgba => rgba.extend_from_slice(pixel),
            png::ColorType::Grayscale => rgba.extend_from_slice(&[pixel[0], pixel[0], pixel[0], 255]),
            png::ColorType::GrayscaleAlpha => rgba.extend_from_slice(&[pixel[0], pixel[0], pixel[0], pixel[1]]),
            png::ColorType::Indexed => return None,
        }
    }
    let mut bounds = (width, height, 0usize, 0usize);
    for y in 0..height {
        for x in 0..width {
            let p = (y * width + x) * 4;
            if rgba[p + 3] != 0 && rgba[p..p + 3].iter().any(|&c| c < 250) {
                bounds.0 = bounds.0.min(x);
                bounds.1 = bounds.1.min(y);
                bounds.2 = bounds.2.max(x + 1);
                bounds.3 = bounds.3.max(y + 1);
            }
        }
    }
    if bounds.0 >= bounds.2 || bounds.1 >= bounds.3 {
        return None;
    }
    let (cropped_width, cropped_height) = (bounds.2 - bounds.0, bounds.3 - bounds.1);
    let mut cropped = Vec::with_capacity(cropped_width * cropped_height * 4);
    for y in bounds.1..bounds.3 {
        let start = (y * width + bounds.0) * 4;
        cropped.extend_from_slice(&rgba[start..start + cropped_width * 4]);
    }
    Some((cropped_width, cropped_height, cropped))
}

fn logo_texture(ctx: &egui::Context) -> Option<(TextureHandle, f32)> {
    let id = egui::Id::new("brand.hungtri.logo");
    if let Some(cached) = ctx.data(|d| d.get_temp::<(TextureHandle, f32)>(id)) {
        return Some(cached);
    }
    let (width, height, rgba) = logo_pixels()?;
    let image = egui::ColorImage::from_rgba_unmultiplied([width, height], &rgba);
    let texture = ctx.load_texture("brand.hungtri.logo", image, TextureOptions::LINEAR);
    let cached = (texture, width as f32 / height as f32);
    ctx.data_mut(|d| d.insert_temp(id, cached.clone()));
    Some(cached)
}

fn fitted_icon(width: usize, height: usize, logo: &[u8]) -> Vec<u8> {
    let side = 256usize;
    let inset = 8usize;
    let scale = ((side - inset * 2) as f32 / width as f32)
        .min((side - inset * 2) as f32 / height as f32);
    let out_width = (width as f32 * scale).round().max(1.0) as usize;
    let out_height = (height as f32 * scale).round().max(1.0) as usize;
    let offset_x = (side - out_width) / 2;
    let offset_y = (side - out_height) / 2;
    let mut out = vec![255; side * side * 4];
    for y in 0..out_height {
        for x in 0..out_width {
            let src_x = x * width / out_width;
            let src_y = y * height / out_height;
            let src = (src_y * width + src_x) * 4;
            let dst = ((offset_y + y) * side + offset_x + x) * 4;
            out[dst..dst + 4].copy_from_slice(&logo[src..src + 4]);
        }
    }
    out
}

/// App icon for the window and task bar.
pub fn window_icon() -> egui::IconData {
    match logo_pixels() {
        Some((width, height, rgba)) => egui::IconData {
            rgba: fitted_icon(width, height, &rgba),
            width: 256,
            height: 256,
        },
        None => egui::IconData::default(),
    }
}

fn organization_logo_response(ui: &mut egui::Ui, side: f32) -> Option<egui::Response> {
    let (texture, ratio) = logo_texture(ui.ctx())?;
    Some(ui.add(
        egui::Image::new((texture.id(), Vec2::new(side * ratio, side)))
            .sense(egui::Sense::click()),
    ))
}

fn open_organization(ui: &egui::Ui) {
    ui.ctx().open_url(egui::OpenUrl::new_tab(URL_ORGANIZATION));
}

/// The clickable organization logo at `side` logical px high, for headers.
pub fn organization_logo(ui: &mut egui::Ui, side: f32) {
    if let Some(response) = organization_logo_response(ui, side) {
        let response = response
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text(URL_ORGANIZATION);
        if response.clicked() {
            open_organization(ui);
        }
    }
}

/// Hưng Trí company information; the website opens in the browser.
pub fn organization_block(ui: &mut egui::Ui, th: &Theme, c: &Catalog) {
    ui.label(
        RichText::new(c.t("brand.organization.title"))
            .font(th.font(Role::Section))
            .color(th.c("text.secondary")),
    );
    ui.add_space(space::XS);
    ui.horizontal(|ui| {
        organization_logo(ui, 120.0);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = space::XXS;
            let link = ui.link(RichText::new(c.t("brand.organization.name")).font(th.font(Role::BodyStrong)));
            if link.clicked() {
                open_organization(ui);
            }
            ui.label(
                RichText::new(c.t("brand.organization.open"))
                    .font(th.font(Role::Caption))
                    .color(th.c("text.secondary")),
            );
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn organization_logo_is_clickable() {
        let ctx = egui::Context::default();
        let mut clickable = false;
        let _ = ctx.run(Default::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                clickable = organization_logo_response(ui, 32.0)
                    .is_some_and(|response| response.sense().click);
            });
        });
        assert!(clickable);
    }

    #[test]
    fn organization_link_opens_the_company_site() {
        let ctx = egui::Context::default();
        let output = ctx.run(Default::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| open_organization(ui));
        });
        assert!(output.platform_output.commands.iter().any(|command| {
            matches!(command, egui::OutputCommand::OpenUrl(url) if url.url == URL_ORGANIZATION)
        }));
    }

    #[test]
    fn embedded_company_logo_renders_a_window_icon() {
        let icon = window_icon();
        assert_eq!((icon.width, icon.height), (256, 256));
        assert!(icon.rgba.chunks_exact(4).any(|p| p[0] < 100 && p[1] < 100));
    }
}

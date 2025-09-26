use crate::trade_plug::InShop;
use crate::{WINDOW_HEIGHT, WINDOW_WIDTH};
use bevy::prelude::*;
use bevy_egui::egui::{Align2, Response, Sense, TextureId, Ui, UiBuilder, pos2, vec2};
use bevy_egui::{EguiContexts, EguiUserTextures, egui};

#[derive(Resource)]
pub struct UiTextures {
    shop_bg_texture_id: TextureId,
    button_idle: TextureId,
    button_hover: TextureId,
    button_click: TextureId,
}

pub fn init_textures(
    asset_server: Res<AssetServer>,
    mut commands: Commands,
    mut egui_textures: ResMut<EguiUserTextures>,
) {
    let shop_bg: Handle<Image> = asset_server.load("shopping_bg.png");
    let shop_bg_id = egui_textures.add_image(shop_bg);

    let button_idle = asset_server.load("button/button_idle.png");
    let button_idle_id = egui_textures.add_image(button_idle);

    let button_hover = asset_server.load("button/button_hover.png");
    let button_hover_id = egui_textures.add_image(button_hover);

    let button_click = asset_server.load("button/button_click.png");
    let button_click_id = egui_textures.add_image(button_click);
    let t = UiTextures {
        shop_bg_texture_id: shop_bg_id,
        button_idle: button_idle_id,
        button_hover: button_hover_id,
        button_click: button_click_id,
    };

    commands.insert_resource(t);
}

fn my_button(
    ui: &Ui,
    name: impl std::hash::Hash,
    position: &(f32, f32),
    textures: &Vec<TextureId>,
) -> Response {
    let available = ui.max_rect();
    let button_size = ui.spacing().interact_size.y * vec2(8.0, 4.0);
    let y =
        available.bottom() - available.height() * (1.0 - position.0) - button_size.y * (position.1);
    let x = available.center().x - button_size.x * position.1;
    let rect = egui::Rect::from_min_size(pos2(x, y), button_size);
    let response = ui.interact(rect, ui.id().with(name), Sense::click());
    // let (rect, response) = ui.allocate_exact_size(, egui::Sense::click());
    if ui.is_rect_visible(rect) {
        // info!("{:?}",response);
        ui.painter().image(
            // my_textures.button_idle,
            textures[0],
            rect,
            egui::Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            egui::Color32::WHITE,
        );
        if response.hovered() {
            ui.painter().image(
                // my_textures.button_hover,
                textures[1],
                rect,
                egui::Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                egui::Color32::WHITE,
            );
        }
        if response.is_pointer_button_down_on() {
            ui.painter().image(
                // my_textures.button_click,
                textures[2],
                rect,
                egui::Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                egui::Color32::WHITE,
            );
        }
    }
    response
}
pub fn shopping_egui_ui(
    mut contexts: EguiContexts,
    my_textures: Res<UiTextures>,
    q_shop: Query<Entity, With<InShop>>,
    mut commands: Commands,
) {
    if let Ok(shop_entity) = q_shop.single() {
        let ctx = contexts.ctx_mut().unwrap();
        egui::Window::new("my_area")
            .frame(egui::Frame::new())
            .title_bar(false)
            .collapsible(false)
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            // .fixed_size([1534.0, 858.0])
            .fixed_size([WINDOW_WIDTH, WINDOW_HEIGHT])
            .show(ctx, |ui| {
                let outer_rect_bounds = ui.available_rect_before_wrap();
                let mut content_ui = ui.new_child(UiBuilder::new().max_rect(outer_rect_bounds));
                if ui.is_rect_visible(outer_rect_bounds) {
                    ui.painter().image(
                        my_textures.shop_bg_texture_id,
                        outer_rect_bounds,
                        egui::Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                        egui::Color32::WHITE,
                    );
                }
                content_ui.vertical_centered(|ui| {
                    let b1 = my_button(
                        ui,
                        "b1",
                        &(0.7, 0.5),
                        &vec![
                            my_textures.button_idle,
                            my_textures.button_hover,
                            my_textures.button_click,
                        ],
                    );
                    if b1.clicked() {
                        info!("confirm trade");
                    }
                    let b2 = my_button(
                        ui,
                        "b2",
                        &(0.8, 0.5),
                        &vec![
                            my_textures.button_idle,
                            my_textures.button_hover,
                            my_textures.button_click,
                        ],
                    );
                    if b2.clicked() {
                        info!("quit shopping");
                        commands.entity(shop_entity).despawn();
                    }
                });
                ui.allocate_rect(outer_rect_bounds, Sense::hover());
            });
    }
}

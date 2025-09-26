use std::sync::Arc;

use crate::battle_plug::GameState;
use bevy::prelude::*;
use bevy_egui::{
    egui::{FontData, FontDefinitions, FontFamily, FontId, RichText}, EguiContexts, EguiPrimaryContextPass
};

struct DialogRes {}
pub struct DialogPlug {}

fn dialog_ui(
    // res: Res<Choose3>,
    mut contexts: EguiContexts,
    // mut next_state: ResMut<NextState<GameState>>,
) -> Result {
    let ctx = contexts.ctx_mut()?;
    bevy_egui::egui::Window::new("对话框").show(ctx, |ui| {
        ui.label(RichText::new("威尔博利·欧德")
        .font(FontId{
            size: 15.0,
            family: FontFamily::Name("my_font".into())
        })
    );
        ui.label("克劳德丝·斯达艾");
    });

    Ok(())
}

fn load_font(mut egui_contexts: EguiContexts) -> Result {
    let ctx = egui_contexts.ctx_mut()?;
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        "my_font".to_owned(),
        Arc::new(FontData::from_static(include_bytes!(
            "../../assets/FangZhengHeiTi-GBK/FangZhengHeiTi-GBK-1.ttf"
        ))),
    );
    fonts
        .families
        .get_mut(&FontFamily::Proportional)
        .unwrap()
        .insert(0, "my_font".to_owned());

    fonts
        .families
        .get_mut(&FontFamily::Monospace)
        .unwrap()
        .push("my_font".to_owned());

    ctx.set_fonts(fonts);
    Ok(())
}

impl Plugin for DialogPlug {
    fn build(&self, app: &mut App) {
        // 对话 state时的界面ui
        app.add_systems(
            EguiPrimaryContextPass,
            dialog_ui.run_if(in_state(GameState::Dialog)),
        );
    }
}

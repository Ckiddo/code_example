use bevy::prelude::*;
use bevy::{
    app::Plugin,
    ecs::{resource::Resource, schedule::IntoScheduleConfigs},
    state::condition::in_state,
};
use bevy_egui::egui::Align2;
use bevy_egui::{EguiContexts, EguiPrimaryContextPass, egui};
use rand::Rng;

use crate::battle_plug::GameState;

const CHOOSE_CARD_LEN: usize = 3;
#[derive(Debug)]
pub enum ChoseOption {
    Shop,
    Battle,
    Dialog,
}
#[derive(Resource)]
pub struct Choose3 {
    pub choose: Vec<ChoseOption>,
}
impl Default for Choose3 {
    fn default() -> Self {
        let choose = Self::get_random_choose();
        Self { choose }
    }
}
impl Choose3 {
    fn get_random_choose() -> Vec<ChoseOption> {
        let mut rng = rand::rng();
        let mut choose = vec![];
        for _ in 0..CHOOSE_CARD_LEN {
            let x = rng.random_range(0.0..1.0);
            choose.push(if x < 0.2 {
                ChoseOption::Shop
            } else if x < 0.6 {
                ChoseOption::Battle
            } else {
                ChoseOption::Dialog
            });
        }
        choose
    }
}

fn cal_window_pos(win_w: f32, n: usize, gap: f32) -> Vec<egui::Vec2> {
    // let w = WINDOW_WIDTH;
    let total_w = n as f32 * win_w + (n.saturating_sub(1) as f32) * gap;
    (0..n)
        .map(|i| -total_w / 2.0 + win_w / 2.0 + i as f32 * (win_w + gap))
        .map(|x| [x, 0.0].into())
        .collect::<Vec<egui::Vec2>>()
}

// 根据Choose3的资源，绘画3个按钮
// 每个按钮
fn choose3_ui(
    res: Res<Choose3>,
    mut contexts: EguiContexts,
    mut next_state: ResMut<NextState<GameState>>,
) -> Result {
    let ctx = contexts.ctx_mut()?;
    let windows_pos = cal_window_pos(100.0, CHOOSE_CARD_LEN, 150.0);
    for (idx, c) in res.choose.iter().enumerate() {
        egui::Window::new(format!("choose3_ui_{}", idx))
            .title_bar(false)
            .collapsible(false)
            .anchor(Align2::CENTER_CENTER, windows_pos[idx])
            .show(ctx, |ui| {
                if ui.button(format!("to {:?}", c)).clicked() {
                    match c {
                        ChoseOption::Battle => {
                            next_state.set(GameState::Battle);
                        }
                        ChoseOption::Dialog => {
                            next_state.set(GameState::Dialog);
                        }
                        ChoseOption::Shop => {
                            next_state.set(GameState::Trade);
                        }
                    }
                }
            });
    }

    Ok(())
}

fn update_choose3(mut res_mut: ResMut<Choose3>) {
    res_mut.choose = Choose3::get_random_choose();
}

pub struct PathChoosePlug {}
impl Plugin for PathChoosePlug {
    fn build(&self, app: &mut bevy::app::App) {
        // 初始化选择
        app.init_resource::<Choose3>();

        // 在GameState::Choose3显示选择界面
        app.add_systems(
            EguiPrimaryContextPass,
            choose3_ui.run_if(in_state(GameState::Choose3)),
        );

        // 每次进入Choose3，都要刷新Choose3Res
        app.add_systems(OnEnter(GameState::Choose3), update_choose3);
    }
}

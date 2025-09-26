mod battle_plug;
mod trade_plug;
mod path_choose;
mod dialog_plug;

use crate::battle_plug::{BattlePlug, CursorPos, GameState};
use crate::dialog_plug::DialogPlug;
use crate::trade_plug::TradePlug;
use crate::path_choose::PathChoosePlug;
use bevy::{log::LogPlugin, prelude::*};
use bevy_egui::{EguiContexts, EguiPlugin, EguiPrimaryContextPass, egui};
use std::io::stdout;
use tracing_subscriber::Layer;
use tracing_subscriber::filter::LevelFilter;
use tracing_subscriber::fmt::{FormatEvent, FormatFields};
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::registry::LookupSpan;
use tracing_subscriber::util::SubscriberInitExt;

const WINDOW_WIDTH: f32 = 1280.0;
const WINDOW_HEIGHT: f32 = 720.0;
// const UI_PROPOTION: f32 = 0.80;

const BOARD_SIZE: f32 = WINDOW_HEIGHT - 2.0 * 20.0;
const BOARD_GRID_SPACING: f32 = 15.0;

struct MyFormatter {}
impl<S, N> FormatEvent<S, N> for MyFormatter
where
    S: tracing::Subscriber + for<'a> LookupSpan<'a>,
    N: for<'a> FormatFields<'a> + 'static,
{
    fn format_event(
        &self,
        ctx: &tracing_subscriber::fmt::FmtContext<'_, S, N>,
        mut writer: tracing_subscriber::fmt::format::Writer<'_>,
        event: &tracing::Event<'_>,
    ) -> std::fmt::Result {
        let meta = event.metadata();
        let ts = chrono::Local::now().format("%Y-%m-%d %H:%M:%S%.3f");
        write!(
            writer,
            "[{} {} {}:{}] ",
            ts,
            meta.level(),
            meta.file().unwrap_or("unknown file"),
            meta.line().unwrap_or(0),
        )?;

        // 打印 event 的字段
        ctx.field_format().format_fields(writer.by_ref(), event)?;

        writeln!(writer)
    }
}

const BATTLE_BOARD_SIZE: usize = 5;

const GRID_SIZE: usize = BATTLE_BOARD_SIZE;
const SPACING: f32 = BOARD_GRID_SPACING as f32;
const CELL_SIZE: f32 = (BOARD_SIZE as f32 - (GRID_SIZE as f32 - 1.0) * SPACING) / GRID_SIZE as f32;
const HALF_BOARD: f32 = BOARD_SIZE as f32 / 2.0;

// #[derive(Component)]
// pub struct BattleStateTag {}

pub fn draw_gizmo(mut gizmos: Gizmos) {
    gizmos.ray_2d(
        Vec2::new(0.0, 0.0),
        Vec2::new(1.0, 0.0),
        Color::srgb(0.0, 1.0, 0.0),
    );
}
fn draw_cursor(
    camera_query: Single<(&Camera, &GlobalTransform)>,
    windows: Query<&Window>,
    mut gizmos: Gizmos,
) {
    let (camera, camera_transform) = *camera_query;

    let Ok(window) = windows.single() else {
        return;
    };

    let Some(cursor_position) = window.cursor_position() else {
        return;
    };

    // Calculate a world position based on the cursor's position.
    let Ok(point) = camera.viewport_to_world_2d(camera_transform, cursor_position) else {
        return;
    };

    gizmos.circle_2d(point, 10.,Color::srgb(0.0,1.0,0.0));
}

pub fn display_cursor_pos(
    camera_query: Single<(&Camera, &GlobalTransform)>,
    windows: Query<&Window>,
    mut text: Single<&mut Text, With<CursorPos>>,
) {
    let (camera, camera_transform) = *camera_query;

    let Ok(window) = windows.single() else {
        return;
    };

    let Some(cursor_position) = window.cursor_position() else {
        return;
    };

    // Calculate a world position based on the cursor's position.
    let Ok(point) = camera.viewport_to_world_2d(camera_transform, cursor_position) else {
        return;
    };

    text.0 = format!("world pos: {}, cursor_position: {}", point, cursor_position);
}

pub fn egui_debug(
    mut contexts: EguiContexts,
    mut next_state: ResMut<NextState<GameState>>,
) -> Result {
    let ctx = contexts.ctx_mut()?;
    egui::Window::new("window").open(&mut true).show(ctx, |ui| {
        let button = ui.button("to idle");
        if button.clicked() {
            next_state.set(GameState::Idle);
        }
        let button = ui.button("to battle");
        if button.clicked() {
            next_state.set(GameState::Battle);
        }
        let button = ui.button("to trade");
        if button.clicked() {
            next_state.set(GameState::Trade);
        }
        let button = ui.button("to 3 choose 1");
        if button.clicked() {
            next_state.set(GameState::Choose3);
        }
        let button = ui.button("to dialog");
        if button.clicked() {
            next_state.set(GameState::Dialog);
        }
    });
    Ok(())
}

#[derive(Resource)]
pub struct ForbiddenZones {
    handler: Handle<Image>,
    zones: Vec<Vec<Vec2>>,
}

fn is_black(c: Color) -> bool {
    let data = c.to_srgba();
    let (r, g, b) = (data.red, data.green, data.blue);
    let luminance = 0.299 * r + 0.587 * g + 0.114 * b;
    // info!("r: {}, g: {}, b: {}, l: {}", r, g, b, luminance);
    luminance < 0.5
}

fn get_poly(x: u32, y: u32) -> Vec<Vec2> {
    let offset_x = -1920.0;
    let offset_y = 1080.0;
    let offset = vec2(offset_x, offset_y);
    let poly = vec![
        Vec2::new(x as f32, -(y as f32)) * 2.0 + offset,
        Vec2::new((x + 1) as f32, -(y as f32)) * 2.0 + offset,
        Vec2::new((x + 1) as f32, -((y + 1) as f32)) * 2.0 + offset,
        Vec2::new(x as f32, -((y + 1) as f32)) * 2.0 + offset,
        Vec2::new(x as f32, -(y as f32)) * 2.0 + offset,
    ];
    poly
}

// fn get_poly(x: u32, y: u32) -> Vec<Vec2> {
//     let offset_x = -1920.0;
//     let offset_y = -1080.0;
//     let offset = vec2(offset_x, offset_y);
//     let poly = vec![
//         Vec2::new(x as f32, -(y as f32)) - offset,
//         Vec2::new((x + 1) as f32, -(y as f32)) - offset,
//         Vec2::new((x + 1) as f32, -((y + 1) as f32)) - offset,
//         Vec2::new(x as f32, -((y + 1) as f32)) - offset,
//         Vec2::new(x as f32, -(y as f32)) - offset,
//     ];
//     poly
// }

#[derive(Component)]
pub struct LoadForbiddenZoneMission;

pub fn handle_load_forbidden_zon_mission(
    mut fbzr: ResMut<ForbiddenZones>,
    missions: Query<Entity, With<LoadForbiddenZoneMission>>,
    mut commands: Commands,
    images: Res<Assets<Image>>,
) {
    for e in missions {
        if let Some(image) = images.get(&fbzr.handler) {
            info!("load map_f image success");
            let mut zones = Vec::new();
            let width = image.width();
            let height = image.height();
            for y in 0..height {
                for x in 0..width {
                    let data = image.get_color_at(x, y).unwrap();
                    if is_black(data) {
                        let poly = get_poly(x, y);
                        // info!("{:?}", &poly);
                        zones.push(poly);
                    }
                }
            }
            fbzr.zones = zones;
            commands.entity(e).despawn();
        }else{
            warn!("load forbidden zon mission can't get img");
        }
    }
}

pub fn init_map_collider(mut commands: Commands, asset_server: Res<AssetServer>,
    // mut images: Assets<Image>,
 ) {
    let handle = asset_server.load("boarder/map_f.png");
    commands.spawn(LoadForbiddenZoneMission);
    commands.insert_resource(ForbiddenZones {
        handler: handle,
        zones: vec![],
    });
}
pub fn draw_map_collider(mut gizmos: Gizmos, zones: Res<ForbiddenZones>) {
    for zone in &zones.zones {
        for line in zone.windows(2) {
            gizmos.line_2d(line[0].clone(), line[1].clone(), Color::srgb(0.0, 1.0, 0.0));
        }
    }
}
use wasm_bindgen::prelude::wasm_bindgen;
#[wasm_bindgen]
pub fn run_test() {
    web_sys::console::log_1(&"Hello from Rust!".into());
}
#[cfg(not(target_arch = "wasm32"))]
fn init_tracing(){
    let file_appender = tracing_appender::rolling::hourly("logs", "game_log");

    // 控制台日志
    let console_layer = tracing_subscriber::fmt::Layer::default()
        .with_writer(stdout)
        .event_format(MyFormatter {})
        .with_ansi(true)
        .with_filter(LevelFilter::INFO);
    // 文件日志
    let file_layer = tracing_subscriber::fmt::Layer::default()
        .with_writer(file_appender)
        .event_format(MyFormatter {})
        .with_ansi(false)
        .with_filter(LevelFilter::INFO);

        tracing_subscriber::registry()
        .with(file_layer)
        .with(console_layer)
        .init();
}

#[cfg(target_arch = "wasm32")]
fn init_tracing() {
    // WASM 环境可以只初始化控制台日志或者什么都不做
    // use wasm_bindgen::prelude::*;
    // use tracing_subscriber::fmt::Layer;

    // let console_layer = Layer::default()
    //     .with_ansi(true)
    //     .with_filter(LevelFilter::INFO);

    // tracing_subscriber::registry()
    //     .with(console_layer)
    //     .init();
}

fn main() {

    init_tracing();

    App::new()
        .add_plugins(DefaultPlugins.build().disable::<LogPlugin>())
        .add_plugins(EguiPlugin::default())
        .add_plugins(BattlePlug)
        .add_systems(Update, draw_gizmo)
        .add_systems(Update, draw_cursor)
        .add_systems(Update, display_cursor_pos)
        .add_systems(EguiPrimaryContextPass, egui_debug)
        .add_plugins(TradePlug)
        .add_plugins(PathChoosePlug{})
        .add_plugins(DialogPlug{})
        // 加载碰撞资源
        // .add_systems(Startup, init_map_collider)
        // 资源加载好后制作碰撞
        // .add_systems(Update, handle_load_forbidden_zon_mission)
        // debug 地图的碰撞
        // .add_systems(Update, draw_map_collider)
        .run();
}

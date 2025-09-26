use bevy::prelude::*;
use std::ops::DerefMut;

use crate::battle_plug::{
    BattleBoard, BattleEnd, BattleEndState, DeSpawnShipChooseComponentEvent, Direction, GameState,
    GetChoosingShipRsp, GridCellButton, Turn, cal_pos_by_idx, get_occupied_place,
    spawn_choosing_ships,
};
use crate::{CELL_SIZE, GRID_SIZE, SPACING};
use bevy::asset::AssetServer;
use bevy::color::Color;
use bevy::ecs::entity::Entity;
use bevy::math::Vec2;
use bevy::prelude::{
    Click, Commands, ContainsEntity, NextState, Pointer, Query, ResMut, Sprite, StateScoped,
    Transform, Trigger, default,
};
use tracing::{info, warn};

// 删除船身对应的那些GridCellButton
fn despawn_grid_cell_in_ship(
    commands: &mut Commands,
    ship: &GetChoosingShipRsp,
    cell_button: &Vec<(Entity, &GridCellButton)>,
) {
    (0..ship.length)
        .filter_map(|idx| match ship.direction {
            Direction::East => {
                if ship.pos_x + idx < GRID_SIZE {
                    return Some((ship.pos_x + idx, ship.pos_y));
                }
                None
            }
            Direction::South => {
                if ship.pos_y >= idx {
                    return Some((ship.pos_x, ship.pos_y - idx));
                }
                None
            }
            Direction::West => {
                if ship.pos_x >= idx {
                    return Some((ship.pos_x - idx, ship.pos_y));
                }
                None
            }
            Direction::North => {
                if ship.pos_y + idx < GRID_SIZE {
                    return Some((ship.pos_x, ship.pos_y + idx));
                }
                None
            }
        })
        .for_each(|(x, y)| {
            for (e, cell) in cell_button {
                if cell.x == x && cell.y == y {
                    commands.entity(*e).despawn();
                }
            }
        });
}

// 布阵的时候的删除格子之后的画船
fn spawn_boat(
    commands: &mut Commands,
    ship: &GetChoosingShipRsp,
    assert_server: &Res<AssetServer>,
) {
    info!("spawn_boat");
    let pos_center = get_occupied_place(ship.pos_x, ship.pos_y, ship.length, ship.direction)
        .iter()
        .map(|pos| cal_pos_by_idx(pos.0, pos.1))
        .fold((0.0, 0.0), |(accx, accy), (x, y)| (accx + x, accy + y));
    let (x, y) = (
        pos_center.0 / ship.length as f32,
        pos_center.1 / ship.length as f32,
    );
    let (w, h) = match ship.direction {
        Direction::East | Direction::West => (
            CELL_SIZE * ship.length as f32 + SPACING * (ship.length - 1) as f32,
            CELL_SIZE,
        ),
        Direction::North | Direction::South => (
            CELL_SIZE,
            CELL_SIZE * ship.length as f32 + SPACING * (ship.length - 1) as f32,
        ),
    };

    commands.spawn((
        Sprite {
            image: assert_server.load("ship.png"),
            // color: Color::srgb(0.5, 0.5, 0.5),
            custom_size: Some(vec2(w, h)),
            ..default()
        },
        Transform::from_translation(vec3(x, y, 0.0)),
        StateScoped(Turn::SetupShip),
    ));
}

// 点击那些可选的格子
// 严格校验是否能放
// 销毁覆盖的格子, 绘制船的Component
// 放完之后更新后端棋盘状态
// 选满之后 spawn 下一阶段的按钮
pub fn on_click_put_ship(
    click: Trigger<Pointer<Click>>,
    query: Query<(Entity, &GridCellButton)>,
    // mut counter: Single<&mut SpawnMyShipCounter>,
    mut commands: Commands,
    mut battle_board: ResMut<BattleBoard>,
    assert_server: Res<AssetServer>,
) {
    info!("click to put ship: {:?}", &click);
    let grid = query.get(click.target());
    if let Ok((_e, g)) = grid {
        info!("successful: {} {}", g.x, g.y);
        // 先存一份当前的 id x,y, len ,dir ，如果成功删除了，要做前端Component的更新
        let choosing = battle_board.get_choosing_ship_req();
        info!("temp save choosing: {:?}", &choosing);
        let succe = battle_board.put_ship_on_req();
        if succe {
            let choosing = choosing.unwrap();
            // for all grid in th choosing, del
            despawn_grid_cell_in_ship(&mut commands, &choosing, &query.iter().collect::<Vec<_>>());
            // draw a boad
            spawn_boat(&mut commands, &choosing, &assert_server);
            // 删掉其他的ShipChosseComponnet
            commands.trigger(DeSpawnShipChooseComponentEvent);
            // 绘制，所有的 ShipChooseComponnet
            spawn_choosing_ships(&mut commands, &mut battle_board.deref_mut());
            // 如果放完，就生成下一回合的按钮 todo
            if battle_board.put_all() {
                spawn_me_state_button(&mut commands);
            }
        }
    } else {
        warn!("click success but not get grid cell");
    }
}

// 生成一个通往Me State的 按钮
pub fn spawn_me_state_button(commands: &mut Commands) {
    // spawn next state button
    commands
        .spawn((
            StateScoped(GameState::Battle),
            // BattleStateTag {},
            Sprite {
                color: Color::srgb(0.0, 1.0, 0.0),
                custom_size: Some(Vec2::splat(80.0)),
                ..default()
            },
            Transform::from_xyz(410.0, -280.0, 0.0),
            Pickable::default(),
        ))
        .observe(
            // 点击之后切换状态
            // 检查Battle结束状态
            // 切换Turn状态，并且按钮删除
            |click: Trigger<Pointer<Click>>,
             mut next_state: ResMut<NextState<Turn>>,
             board: Res<BattleBoard>,
             mut commands: Commands| {
                if board.end_state == BattleEndState::YouLose {
                    commands.spawn((
                        BattleEnd {
                            state: board.end_state.clone(),
                        },
                        StateScoped(GameState::Battle),
                    ));
                } else {
                    next_state.set(Turn::Me);
                }
                commands.entity(click.target.entity()).despawn();
            },
        );
}

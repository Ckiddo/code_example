mod put_ship;
mod ship_state;
mod shoot;
mod state_ai;

use std::ops::DerefMut;

use crate::{BATTLE_BOARD_SIZE, CELL_SIZE, GRID_SIZE, HALF_BOARD, SPACING};
use bevy::prelude::*;
use bevy_egui::EguiContexts;
use bevy_egui::EguiPrimaryContextPass;
use bevy_egui::egui;
use bevy_egui::egui::Align2;
use rand::Rng;

use crate::battle_plug::put_ship::on_click_put_ship;
use crate::battle_plug::shoot::{
    ShipGun, ShootReq, fire_animation_system, handle_shoot_req, ship_state_after_shoot,
};
use ship_state::ShipState;
use shoot::init_gun_component;
use state_ai::make_ai_shoot;

#[derive(Component)]
pub struct TurnDisplayTag {}

#[derive(Component, Debug)]
pub struct GridCellButton {
    x: usize,
    y: usize,
}

#[derive(Component)]
pub struct CursorPos;

#[allow(dead_code)]
#[derive(Clone, Copy, Debug)]
pub enum Direction {
    // 船头指向船尾的方向
    East,
    South,
    West,
    North,
}
#[derive(Debug)]
pub struct BoardShip {
    id: usize,
    length: usize,
    put: Option<(usize, usize, Direction)>,
}
impl BoardShip {
    pub fn new(id: usize, length: usize) -> Self {
        Self {
            id,
            length,
            put: None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct ShoosingPos {
    // 选择期间用于显示鼠标放在 choosing上的展示
    pub pos_x: usize,
    pub pos_y: usize,
}
#[derive(Clone, Debug)]
pub struct ShoosingShip {
    // 用于记录一种正在选择的状态
    pub id: usize,
    pub ppd: Option<ShoosingPos>,
}

#[derive(Debug, PartialEq, Clone)]
pub enum BattleEndState {
    Idle,
    YouWin,
    YouLose,
}

#[derive(Resource)]
pub struct BattleBoard {
    my_ship: Vec<BoardShip>, // 船的 id 长度 放置的位置

    shoosing: Option<ShoosingShip>, // 记录正在进行布阵的船
    direction: Direction,           // 正在布阵的船的方向

    boom_record: Vec<(usize, usize)>, // 轰炸记录

    pub enemy_ship_board: Vec<Vec<ShipState>>, // 放敌人的船
    pub end_state: BattleEndState,
}
fn get_occupied_place(x: usize, y: usize, len: usize, dir: Direction) -> Vec<(usize, usize)> {
    let mut ret = vec![];
    for idx in 0..len {
        match dir {
            Direction::East => {
                if x + idx >= GRID_SIZE {
                    break;
                } else {
                    ret.push((x + idx, y));
                }
            }
            Direction::North => {
                if y + idx >= GRID_SIZE {
                    break;
                } else {
                    ret.push((x, y + idx));
                }
            }
            Direction::South => {
                if x < idx {
                    break;
                } else {
                    ret.push((x - idx, y));
                }
            }
            Direction::West => {
                if y < idx {
                    break;
                } else {
                    ret.push((x, y - idx));
                }
            }
        }
    }
    ret
}
impl Default for BattleBoard {
    fn default() -> Self {
        Self {
            my_ship: vec![
                BoardShip::new(0, 5),
                BoardShip::new(1, 4),
                BoardShip::new(2, 3),
                BoardShip::new(3, 3),
                BoardShip::new(4, 2),
            ],
            direction: Direction::East,
            boom_record: vec![],
            // my_ship_board: vec![],
            shoosing: None,
            enemy_ship_board: vec![vec![ShipState::None; BATTLE_BOARD_SIZE]; BATTLE_BOARD_SIZE],
            // enemy_board: vec![vec![ShipState::None; BATTLE_BOARD_SIZE]; BATTLE_BOARD_SIZE],
            // enemy_ship_board: vec![],
            // finish_set: false,
            end_state: BattleEndState::Idle,
        }
    }
}
pub const ENEMY_SHIP_NUM: usize = 3;

#[derive(Debug)]
pub struct GetChoosingShipRsp {
    // id: usize,
    length: usize,
    pos_x: usize,
    pos_y: usize,
    direction: Direction,
}
impl BattleBoard {
    pub fn put_all(&self) -> bool {
        self.my_ship.iter().all(|ship| ship.put.is_some())
    }
    pub fn set_choosing_pos(
        &mut self,
        x: usize,
        y: usize, // , id: usize
    ) {
        info!(
            "set_choosing_pos req x:{}, y: {}",
            x,
            y,
            //  id
        );
        match &mut self.shoosing {
            Some(s) => {
                s.ppd = Some(ShoosingPos { pos_x: x, pos_y: y });
            }
            None => {}
        }
    }
    pub fn check_put_ship_validation(&self, x: usize, y: usize, id: usize) -> bool {
        let target_ship = self.my_ship.iter().find(|ship| ship.id == id).unwrap();
        let len = target_ship.length;
        let direction = self.direction;
        for idx in 0..len {
            match direction {
                Direction::East => {
                    if x + idx >= GRID_SIZE {
                        return false;
                    }
                }
                Direction::North => {
                    if y + idx >= GRID_SIZE {
                        return false;
                    }
                }
                Direction::South => {
                    if x < idx {
                        return false;
                    }
                }
                Direction::West => {
                    if y < idx {
                        return false;
                    }
                }
            }
        }
        true
    }
    // 设置正在选船的id
    pub fn choose_ship_req(&mut self, idx: usize) {
        info!("choose_ship_req: {}", idx);
        self.shoosing = Some(ShoosingShip { id: idx, ppd: None });
    }
    pub fn get_my_ship_choosing_req(&self) -> (&Vec<BoardShip>, &Option<ShoosingShip>) {
        (&self.my_ship, &self.shoosing)
    }
    pub fn generate_enemy_ship_req(
        &mut self,
        // battle_board: &mut ResMut<BattleBoard>
    ) {
        // init enemy ship
        let mut rng = rand::rng();
        let mut used_pos = Vec::new();

        for _ in 0..ENEMY_SHIP_NUM {
            let mut x;
            let mut y;

            loop {
                x = rng.random_range(0..BATTLE_BOARD_SIZE);
                y = rng.random_range(0..BATTLE_BOARD_SIZE);
                if !used_pos.contains(&(x, y)) {
                    used_pos.push((x, y));
                    break;
                }
            }

            info!("generate enemy ship: {} {}", x, y);
            self.add_enemy_ship((x, y));
        }
    }
    pub fn get_choosing_ship_req(&self) -> Option<GetChoosingShipRsp> {
        if let Some(choosing) = &self.shoosing {
            let len = self
                .my_ship
                .iter()
                .find_map(|ship| {
                    if ship.id == choosing.id {
                        return Some(ship.length);
                    }
                    None
                })
                .unwrap();
            if choosing.ppd.is_none() {
                return None;
            }
            let r = GetChoosingShipRsp {
                // id: choosing.id,
                length: len,
                pos_x: choosing.ppd.as_ref().unwrap().pos_x,
                pos_y: choosing.ppd.as_ref().unwrap().pos_y,
                direction: self.direction,
            };
            return Some(r);
        }
        None
    }
    fn cross_with_other_ship(
        other_ship: Vec<&BoardShip>,
        // id: usize,
        x: usize,
        y: usize,
        len: usize,
        direction: Direction,
    ) -> bool {
        let my_occ = get_occupied_place(x, y, len, direction);
        for ship in other_ship {
            if let Some(put_pos) = ship.put {
                let ocp = get_occupied_place(put_pos.0, put_pos.1, ship.length, put_pos.2);
                for my_occ_point in my_occ.iter() {
                    for his_occ_point in ocp.iter() {
                        if my_occ_point.0 == his_occ_point.0 && my_occ_point.1 == his_occ_point.1 {
                            return true;
                        }
                    }
                }
            }
        }
        false
    }
    pub fn put_ship_on_req(&mut self) -> bool {
        match &self.shoosing {
            Some(ShoosingShip { id, ppd }) => {
                match ppd {
                    Some(pos) => {
                        // 要放的船的idx
                        let idx = self
                            .my_ship
                            .iter()
                            .enumerate()
                            .find_map(|(idx, ship)| {
                                if ship.id == *id {
                                    return Some(idx);
                                }
                                None
                            })
                            .unwrap();

                        // 检查是否已经放过
                        if self.my_ship[idx].put.is_some() {
                            warn!("already put this ship {:?}", &self.my_ship[idx].put);
                            return false;
                        }

                        // 检查是否和其他船交叉
                        let len = self.my_ship[idx].length;
                        let dir = self.direction;
                        let other_ship = self
                            .my_ship
                            .iter()
                            .filter(|ship| ship.id != *id)
                            .collect::<Vec<_>>();
                        if Self::cross_with_other_ship(
                            other_ship, // to_put_ship.id,
                            pos.pos_x, pos.pos_y, len, dir,
                        ) {
                            warn!(
                                "x:{} y:{} len:{} dir:{:?}, cross with other ship",
                                pos.pos_x, pos.pos_y, len, dir
                            );
                            return false;
                        }
                        
                        // 检查是否在边界内
                        if !self.check_put_ship_validation(pos.pos_x, pos.pos_y, *id){
                            warn!("not in boundary {} {} id: {}", pos.pos_x, pos.pos_y, *id);
                            return false;
                        }

                        // 放置这个船
                        self.my_ship[idx].put = Some((pos.pos_x, pos.pos_y, self.direction));

                        self.shoosing = None;
                        true
                    }
                    None => {
                        warn!("put ship req, but don't have self.shoosing.ppd");
                        false
                    }
                }
            }
            None => {
                // warn!("put ship req, but don't have self.shoosing");
                false
            }
        }
    }
    // 随便给一个没被炸过的位置
    pub fn get_valid_pos(&self, turn: Turn) -> Option<(usize, usize)> {
        assert_ne!(turn, Turn::SetupShip);
        match turn {
            Turn::SetupShip => None,
            Turn::Me => {
                let board = &self.enemy_ship_board;
                let valid_lis = (0..board.len())
                    .map(|i| {
                        (0..board[i].len())
                            .map(|j| (i, j, &board[i][j]))
                            .filter(|(_i, _j, s)| {
                                **s == ShipState::HasShip || **s == ShipState::None
                            })
                            .collect::<Vec<_>>()
                    })
                    .flatten()
                    .collect::<Vec<_>>();
                if valid_lis.is_empty() {
                    return None;
                }
                let mut rng = rand::rng();
                let idx = rng.random_range(0..valid_lis.len());
                let (x, y, _s) = valid_lis[idx];
                Some((x, y))
            }
            Turn::Other => {
                let mut valid_pos = vec![];
                for i in 0..GRID_SIZE {
                    for j in 0..GRID_SIZE {
                        if !self.boom_record.contains(&(i, j)) {
                            valid_pos.push((i, j));
                        }
                    }
                }
                if valid_pos.is_empty() {
                    return None;
                }
                let mut rng = rand::rng();
                let idx = rng.random_range(0..valid_pos.len());
                Some(valid_pos[idx])
            }
        }
    }
    pub fn get_ship_state(&self, turn: Turn, x: usize, y: usize) -> ShipState {
        match turn {
            Turn::SetupShip => {
                warn!("not allow setup ship turn to shoot");
                assert!(false);
                ShipState::None
            }
            Turn::Me => {
                let old = self.enemy_ship_board[x][y].clone();
                old
            }
            Turn::Other => {
                // 检查每艘船的位置是否有重叠
                for (gx, gy) in self
                    .my_ship
                    .iter()
                    .map(|ship| {
                        let (x, y, dir) = ship.put.unwrap();
                        get_occupied_place(x, y, ship.length, dir)
                    })
                    .flatten()
                {
                    if gx == x && gy == y {
                        if self.boom_record.contains(&(x, y)) {
                            return ShipState::Boomed;
                        } else {
                            return ShipState::HasShip;
                        }
                    }
                }

                if self.boom_record.contains(&(x, y)) {
                    return ShipState::Attacked;
                } else {
                    return ShipState::None;
                }
            }
        }
    }
    fn fresh_end_state(&mut self, turn: Turn) {
        match turn {
            Turn::SetupShip => {}
            Turn::Me => {
                // 检查敌船
                let mut count = 0;
                for i in 0..self.enemy_ship_board.len() {
                    for j in 0..self.enemy_ship_board[i].len() {
                        if self.enemy_ship_board[i][j] == ShipState::Boomed {
                            count += 1;
                        }
                    }
                }
                if count == ENEMY_SHIP_NUM {
                    self.end_state = BattleEndState::YouWin;
                }
            }
            Turn::Other => {
                if self
                    .my_ship
                    .iter()
                    .map(|ship| {
                        let (x, y, dir) = ship.put.unwrap();
                        get_occupied_place(x, y, ship.length, dir)
                    })
                    .flatten()
                    .all(|pos| self.boom_record.contains(&pos))
                {
                    self.end_state = BattleEndState::YouLose
                }
            }
        }
    }
    pub fn shoot(&mut self, turn: Turn, x: usize, y: usize) {
        match turn {
            Turn::SetupShip => {
                warn!("not allow setup ship turn to shoot");
                assert!(false);
            }
            Turn::Me => {
                let old = self.enemy_ship_board[x][y].clone();
                let new = ship_state_after_shoot(old);
                self.enemy_ship_board[x][y] = new.unwrap();
                self.fresh_end_state(turn);
            }
            Turn::Other => {
                self.boom_record.push((x, y));
                // let old = self.enemy_board[x][y].clone();
                // let new = ship_state_after_shoot(old);
                // self.enemy_board[x][y] = new.unwrap();
                self.fresh_end_state(turn);
            }
        }
    }
    fn add_enemy_ship(&mut self, pos: (usize, usize)) {
        self.enemy_ship_board[pos.0][pos.1] = ShipState::HasShip;
    }
}
fn cal_pos_by_idx(x: usize, y: usize) -> (f32, f32) {
    let pos_x = -HALF_BOARD + CELL_SIZE / 2.0 + x as f32 * (CELL_SIZE + SPACING);
    let pos_y = -HALF_BOARD + CELL_SIZE / 2.0 + y as f32 * (CELL_SIZE + SPACING);
    (pos_x, pos_y)
}

fn spawn_chose_grid(commands: &mut Commands) {
    // 可选的格子
    for y in 0..GRID_SIZE {
        for x in 0..GRID_SIZE {
            let (pos_x, pos_y) = cal_pos_by_idx(x, y);
            commands
                .spawn((
                    // StateScoped(GameState::Battle),
                    // BattleStateTag {},
                    StateScoped(Turn::SetupShip),
                    GridCellButton { x, y },
                    Sprite {
                        color: Color::srgb(0.8, 0.8, 0.8),
                        custom_size: Some(Vec2::splat(CELL_SIZE)),
                        ..default()
                    },
                    Transform::from_xyz(pos_x, pos_y, 0.0),
                    Pickable::default(),
                ))
                .observe(on_hover_grid_cell_button)
                .observe(on_click_put_ship);
        }
    }
}

// 在Cell之上时，校验是否可以放，然后设置shoosing
fn on_hover_grid_cell_button(
    trigger: Trigger<Pointer<Over>>,
    query: Query<(Entity, &GridCellButton)>,
    mut battle_board: ResMut<BattleBoard>,
) {
    let grid = query.get(trigger.target());
    if let Ok((_e, g)) = grid {
        info!("on hover grid cell {:?}", g);
        // 只要hover，就设置，校验留给别人
        battle_board.set_choosing_pos(g.x, g.y);
        // let (_, choosing) = battle_board.get_my_ship_choosing_req();
        // match choosing {
        //     Some(ship) => {
        //         // 说明选中了要摆放的船，想摆放在这个位置
        //         // 要校验当前位置是否合法，方向是battle_board内部自己的变量
        //         if battle_board.check_put_ship_validation(g.x, g.y, ship.id) {
        //             // 如果合法，就设置当前的 正在选择的船的位置
        //             let id = ship.id;
        //             battle_board.set_choosing_pos(g.x, g.y, id);
        //         } else {
        //             // 如果不合法 就不设置
        //         }
        //     }
        //     None => {
        //         // 没有说明没选呢，正常的
        //     }
        // }
    } else {
        warn!("on hover grid cell fail: {:?}", grid);
    }
}

#[derive(Debug, Clone, Copy, Default, Eq, PartialEq, Hash, SubStates)]
#[source(GameState= GameState::Battle)]
pub enum Turn {
    #[default]
    SetupShip,
    Me,
    Other,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, States)]
pub enum GameState {
    #[default]
    Idle,
    Battle,
    Trade,
    Choose3,
    Dialog,
}
pub struct BattlePlug;

pub fn setup_cameras(mut commands: Commands) {
    commands.spawn(Camera2d);
}

pub fn setup_position_text_dbg(mut commands: Commands) {
    commands.spawn((
        CursorPos,
        Text::default(),
        Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(12.0),
            left: Val::Px(12.0),
            ..default()
        },
    ));
}

pub fn setup_display_turn(mut commands: Commands) {
    // spawn Turn display
    commands.spawn((
        StateScoped(GameState::Battle),
        // BattleStateTag {},
        Text::default(),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(12.0),
            top: Val::Px(12.0),
            ..default()
        },
        TurnDisplayTag {},
    ));
}

pub fn setup_board_resource(mut commands: Commands) {
    commands.init_resource::<BattleBoard>();
}

pub fn del_board_resource(mut commands: Commands) {
    commands.remove_resource::<BattleBoard>();
}

// pub fn spawn_counter(commands: &mut Commands) {
//     commands.spawn(());
// }
const LEN_UNIT: f32 = 13.0;
pub fn spawn_choosing_ships(commands: &mut Commands, battle_board: &mut BattleBoard) {
    // 对board_ship绘制，高亮choosing_ship
    // x 400 y 270
    // x 400 y 220
    // x 400 y 170
    // x 400 y 120
    // x 400 y 070
    let ship_pos = vec![
        (400.0, 270.0),
        (400.0, 220.0),
        (400.0, 170.0),
        (400.0, 120.0),
        (400.0, 070.0),
    ];
    let (board_ship, choosing_ship) = battle_board.get_my_ship_choosing_req();
    info!(
        "spawn_choosing_ships: {:?}; {:?}",
        board_ship, choosing_ship
    );
    // 画 选择的船 可选就画黄色，正在选择就画蓝色，选择过的画灰色
    for (_i, ship) in board_ship.iter().enumerate() {
        match ship.put {
            Some(_) => {
                // 已经放置了
                commands.spawn((
                    StateScoped(Turn::SetupShip),
                    ShipChooseComponent { idx: ship.id },
                    Sprite {
                        color: Color::srgb(1.0, 0.0, 1.0),
                        custom_size: Some(vec2(ship.length as f32 * LEN_UNIT, LEN_UNIT)),
                        ..default()
                    },
                    Transform::from_xyz(ship_pos[ship.id].0, ship_pos[ship.id].1, 0.0),
                ));
            }
            None => {
                match choosing_ship {
                    Some(s) if s.id == ship.id =>{

                    // 正在选
                    commands.spawn((
                        StateScoped(Turn::SetupShip),
                        ShipChooseComponent { idx: ship.id },
                        Sprite {
                            color: Color::srgb(0.0, 0.0, 1.0),
                            custom_size: Some(vec2(ship.length as f32 * LEN_UNIT, LEN_UNIT)),
                            ..default()
                        },
                        Transform::from_xyz(ship_pos[ship.id].0, ship_pos[ship.id].1, 0.0),
                    ));
                    }
                    _ => {

                    // 没选呢
                    commands
                        .spawn((
                            StateScoped(Turn::SetupShip),
                            ShipChooseComponent { idx: ship.id },
                            Sprite {
                                color: Color::srgb(0.8, 0.8, 0.8),
                                custom_size: Some(vec2(ship.length as f32 * LEN_UNIT, LEN_UNIT)),
                                ..default()
                            },
                            Transform::from_xyz(ship_pos[ship.id].0, ship_pos[ship.id].1, 0.0),
                            Pickable::default(),
                        ))
                        .observe(
                            |click: Trigger<Pointer<Click>>,
                             query: Query<&ShipChooseComponent>,
                             mut battle_board: ResMut<BattleBoard>,
                             mut commands: Commands| {
                                info!("observer click: {:?}", &click);
                                // 校验是否可以点击。
                                if let Ok(scc) = query.get(click.target.entity()) {
                                    // 更新后端
                                    battle_board.choose_ship_req(scc.idx);

                                    // 删掉其他的ShipChosseComponnet
                                    commands.trigger(DeSpawnShipChooseComponentEvent);
                                    // 绘制，所有的 ShipChooseComponnet
                                    spawn_choosing_ships(
                                        &mut commands,
                                        &mut battle_board.deref_mut(),
                                    );
                                } else {
                                    warn!("clicked ship choose componet but not found entity");
                                }
                            },
                        );
                }
                    }
                }
            }
        }
    }

#[derive(Event)]
struct DeSpawnShipChooseComponentEvent;

pub fn init_chose_my_ship(mut commands: Commands, mut battle_board: ResMut<BattleBoard>) {
    info!("init_chose_my_ship");

    // generate_enemy_ship_req(&mut battle_board);
    battle_board.generate_enemy_ship_req();

    // 右侧的放船选择
    spawn_choosing_ships(&mut commands, &mut battle_board.deref_mut());

    // spawn click button to let
    spawn_chose_grid(&mut commands);
}

#[derive(Component)]
struct ShipChooseComponent {
    idx: usize,
} // 点选时候，设定正在选择的ship

fn get_board_pos_x(x: usize) -> f32 {
    let pos_x = -HALF_BOARD + CELL_SIZE / 2.0 + x as f32 * (CELL_SIZE + SPACING);
    pos_x
}

fn get_board_pos_y(y: usize) -> f32 {
    let pos_y = -HALF_BOARD + CELL_SIZE / 2.0 + y as f32 * (CELL_SIZE + SPACING);
    pos_y
}
#[derive(Component)]
pub struct BattleEnd {
    pub state: BattleEndState,
}
pub fn next_round_ui(
    mut contexts: EguiContexts,
    // my_textures: Res<UiTextures>,
    q_game_end: Query<(Entity, &BattleEnd)>,
    mut commands: Commands,
    mut next_state: ResMut<NextState<GameState>>,
    // board: Res<BattleBoard>,
) {
    if let Ok((e, be)) = q_game_end.single() {
        let ctx = contexts.ctx_mut().unwrap();
        egui::Window::new("game_end")
            // .frame(egui::Frame::new())
            .title_bar(false)
            .collapsible(false)
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            // .fixed_size([1534.0, 858.0])
            // .fixed_size([WINDOW_WIDTH, WINDOW_HEIGHT])
            .show(ctx, |ui| {
                ui.vertical(|ui| {
                    ui.label(format!("{:?}", be.state));
                    if ui.button("end_battle").clicked() {
                        next_state.set(GameState::Idle);
                        commands.entity(e).despawn();
                    }
                });
                // let outer_rect_bounds = ui.available_rect_before_wrap();
                // let mut content_ui = ui.new_child(UiBuilder::new().max_rect(outer_rect_bounds));
                // if ui.is_rect_visible(outer_rect_bounds) {
                //     ui.painter().image(
                //         my_textures.shop_bg_texture_id,
                //         outer_rect_bounds,
                //         egui::Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                //         egui::Color32::WHITE,
                //     );
                // }
                // content_ui.vertical_centered(|ui| {
                //     let b1 = my_button(
                //         ui,
                //         "b1",
                //         &(0.7, 0.5),
                //         &vec![
                //             my_textures.button_idle,
                //             my_textures.button_hover,
                //             my_textures.button_click,
                //         ],
                //     );
                //     if b1.clicked() {
                //         info!("confirm trade");
                //     }
                //     let b2 = my_button(
                //         ui,
                //         "b2",
                //         &(0.8, 0.5),
                //         &vec![
                //             my_textures.button_idle,
                //             my_textures.button_hover,
                //             my_textures.button_click,
                //         ],
                //     );
                //     if b2.clicked() {
                //         info!("quit shopping");
                //         commands.entity(shop_entity).despawn();
                //     }
                // });
                // ui.allocate_rect(outer_rect_bounds, Sense::hover());
            });
    }
}
// 根据 res 画 grid
pub fn init_board_grid(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    battle_board: Res<BattleBoard>,
    turn: Res<State<Turn>>,
) {
    // 可选的格子
    for y in 0..GRID_SIZE {
        for x in 0..GRID_SIZE {
            let entity = commands.spawn_empty().id();
            let ship_state = battle_board.get_ship_state(**turn, x, y);
            redraw_ship_grid_sprite(
                entity,
                ship_state,
                &mut commands,
                &mut meshes,
                &mut materials,
                x,
                y,
                **turn,
            );
        }
    }
}

pub fn display_turn(mut text: Single<&mut Text, With<TurnDisplayTag>>, turn: Res<State<Turn>>) {
    text.0 = format!("{:?}", *turn);
}

fn draw_dot(
    commands: &mut Commands,
    entity: Entity,
    x: usize,
    y: usize,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<ColorMaterial>>,
    turn: Turn,
) {
    let pos_x = get_board_pos_x(x);
    let pos_y = get_board_pos_y(y);
    commands.entity(entity).clear().insert((
        StateScoped(turn),
        GridCellButton { x, y },
        Mesh2d(meshes.add(Circle::default())),
        MeshMaterial2d(materials.add(Color::srgb(0.0, 1.0, 0.0))),
        Transform::from_xyz(pos_x, pos_y, 0.0).with_scale(Vec2::splat(CELL_SIZE / 2.).extend(1.)),
    ));
}

fn draw_circle(
    commands: &mut Commands,
    entity: Entity,
    x: usize,
    y: usize,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<ColorMaterial>>,
    turn: Turn,
) {
    let pos_x = get_board_pos_x(x);
    let pos_y = get_board_pos_y(y);
    commands.entity(entity).clear().insert((
        StateScoped(turn),
        GridCellButton { x, y },
        Mesh2d(meshes.add(Circle::default())),
        MeshMaterial2d(materials.add(Color::srgb(1.0, 0.0, 0.0))),
        Transform::from_xyz(pos_x, pos_y, 0.0).with_scale(Vec2::splat(CELL_SIZE).extend(1.)),
    ));
}
// 生成一个通往Enemy State的 按钮
fn spawn_enemy_state_button(commands: &mut Commands) {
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
            // 点击之后
            // 检查Battle结束状态
            // 切换状态，并且按钮删除
            |click: Trigger<Pointer<Click>>,
             mut next_state: ResMut<NextState<Turn>>,
             board: Res<BattleBoard>,
             mut commands: Commands| {
                if board.end_state == BattleEndState::YouWin {
                    commands.spawn((
                        BattleEnd {
                            state: board.end_state.clone(),
                        },
                        StateScoped(GameState::Battle),
                    ));
                } else {
                    next_state.set(Turn::Other);
                }
                commands.entity(click.target.entity()).despawn();
            },
        );
}
fn handle_click_shoot_brick(
    click: Trigger<Pointer<Click>>,
    query: Query<&GridCellButton>,
    mut commands: Commands,
    mut battle_board: ResMut<BattleBoard>,
    mut gun: Single<&mut ShipGun>,
    turn: Res<State<Turn>>,
) {
    info!("handle_click_shoot_brick");
    // if let Ok(grid) = query.get(click.entity()) {
    if let Ok(grid) = query.get(click.target.entity()) {
        if !gun.has_bullet() {
            info!("gun has no bullet, shoot fail");
            return;
        }
        // 改变自身状态
        battle_board.shoot(**turn, grid.x, grid.y);
        // 修改炮弹数量
        gun.del_bullet();
        // 开启下一回合的按钮
        spawn_enemy_state_button(&mut commands);

        // ，再去申请发射炮弹
        info!("shoot req: {:?}", &grid);
        commands.spawn(ShootReq {
            board_x: grid.x,
            board_y: grid.y,
            entity: click.target.entity(),
        });
    } else {
        warn!("shoot brick fail: {:?}, not found grid", &click);
    }
}

fn _draw_brick(
    commands: &mut Commands,
    entity: Entity,
    x: usize,
    y: usize,
    _meshes: &mut ResMut<Assets<Mesh>>,
    _materials: &mut ResMut<Assets<ColorMaterial>>,
    turn: Turn,
) {
    let pos_x = get_board_pos_x(x);
    let pos_y = get_board_pos_y(y);
    commands
        .entity(entity)
        .clear()
        .insert((
            StateScoped(turn),
            GridCellButton { x, y },
            Sprite {
                color: Color::srgb(0.1, 0.1, 0.1),
                custom_size: Some(Vec2::splat(CELL_SIZE)),
                ..default()
            },
            Transform::from_xyz(pos_x, pos_y, 0.0),
            Pickable::default(),
        ))
        .observe(handle_click_shoot_brick);
}
fn draw_ship_beneath(
    commands: &mut Commands,
    entity: Entity,
    x: usize,
    y: usize,
    _meshes: &mut ResMut<Assets<Mesh>>,
    _materials: &mut ResMut<Assets<ColorMaterial>>,
    turn: Turn,
) {
    _draw_brick(commands, entity, x, y, _meshes, _materials, turn);
}

fn draw_ordinary_water(
    commands: &mut Commands,
    entity: Entity,
    x: usize,
    y: usize,
    _meshes: &mut ResMut<Assets<Mesh>>,
    _materials: &mut ResMut<Assets<ColorMaterial>>,
    turn: Turn,
) {
    _draw_brick(commands, entity, x, y, _meshes, _materials, turn);
}

fn redraw_ship_grid_sprite(
    entity: Entity,
    ship_state: ShipState,
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<ColorMaterial>>,
    x: usize,
    y: usize,
    turn: Turn,
) {
    match ship_state {
        ShipState::Attacked => {
            // 画个点 暂时用圆形
            draw_dot(commands, entity, x, y, meshes, materials, turn);
        }
        ShipState::Boomed => {
            // 画个爆炸的船 暂时用圆形
            draw_circle(commands, entity, x, y, meshes, materials, turn);
        }
        ShipState::HasShip => {
            // 不暴露敌方船
            draw_ship_beneath(commands, entity, x, y, meshes, materials, turn);
        }
        ShipState::None => {
            // 普通砖
            draw_ordinary_water(commands, entity, x, y, meshes, materials, turn);
        }
    }
}

pub fn setup_cameras_pos(mut camera: Single<&mut Transform, With<Camera2d>>) {
    info!(
        "old camera trans set to default: {:?} -> {:?}",
        &**camera,
        &Transform::default()
    );
    **camera = Transform::default();
}

fn observe_despawn_ship_choose_componnet_event(
    _event: Trigger<DeSpawnShipChooseComponentEvent>,
    mut commands: Commands,
    query: Query<Entity, With<ShipChooseComponent>>,
) {
    info!("observe_despawn_ship_chosose_component_event");
    for e in query {
        info!("despawn ship choose component: {:?}", e);
        commands.entity(e).despawn();
    }
}

impl Plugin for BattlePlug {
    fn build(&self, app: &mut App) {
        app.init_state::<GameState>();
        app.add_sub_state::<Turn>();
        app.enable_state_scoped_entities::<GameState>();
        app.enable_state_scoped_entities::<Turn>();
        app.add_systems(Startup, setup_cameras);
        app.add_systems(Startup, setup_position_text_dbg);

        // Battle的初始化
        // 左上角显示回合
        // 初始化棋盘Resource
        // 重新初始化相机位置
        app.add_systems(
            OnEnter(GameState::Battle),
            (setup_display_turn, setup_board_resource, setup_cameras_pos),
        );

        // 删除棋盘Resource
        app.add_systems(OnExit(GameState::Battle), del_board_resource);

        // 初始化 布阵的 Component
        app.add_systems(OnEnter(Turn::SetupShip), init_chose_my_ship);

        // 监听删除DeSpawnShipChooseComponentEvent
        app.add_observer(observe_despawn_ship_choose_componnet_event);

        // 初始化 己方回合 的 Component 和子弹
        app.add_systems(
            OnEnter(Turn::Me),
            (
                init_board_grid,
                init_gun_component,
                //  check_enemy_win
            ),
        );

        // 战斗结束的UI
        app.add_systems(
            EguiPrimaryContextPass,
            next_round_ui.run_if(in_state(Turn::Me).or(in_state(Turn::Other))),
        );

        // 打击任务的处理
        app.add_systems(
            Update,
            handle_shoot_req.run_if(in_state(Turn::Me).or(in_state(Turn::Other))),
        );

        // 炮弹绘制
        app.add_systems(
            Update,
            fire_animation_system.run_if(in_state(Turn::Me).or(in_state(Turn::Other))),
        );

        // ai
        app.add_systems(
            OnEnter(Turn::Other),
            (
                init_gun_component,
                init_board_grid,
                //  check_my_self_win
            )
                .before(make_ai_shoot),
        );
        app.add_systems(OnEnter(Turn::Other), make_ai_shoot);

        // 文字显示的ui
        app.add_systems(Update, display_turn.run_if(in_state(GameState::Battle)));
    }
}

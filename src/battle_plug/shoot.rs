use crate::battle_plug::{
    BattleBoard, ShipState, Turn, get_board_pos_x, get_board_pos_y, redraw_ship_grid_sprite,
};
use bevy::prelude::*;

#[derive(Component)]
pub struct FireTarget {
    // 轨迹的
    start: Vec3,
    target: Vec3,
    duration: f32,
    elapsed: f32,

    // 爆炸后需要的信息
    entity: Entity,
    // new_ship_state: ShipState,
    x: usize,
    y: usize,
}

pub fn ship_state_after_shoot(before: ShipState) -> Option<ShipState> {
    match before {
        ShipState::None => Some(ShipState::Attacked),
        ShipState::Boomed => None,
        ShipState::HasShip => Some(ShipState::Boomed),
        ShipState::Attacked => None,
    }
}

// 执行炮弹的运动, 炮弹的销毁
pub fn fire_animation_system(
    time: Res<Time>,
    mut commands: Commands,
    mut query: Query<(Entity, &mut Transform, &mut FireTarget)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    battle_board: ResMut<BattleBoard>,
    turn: Res<State<Turn>>,
) {
    for (entity, mut transform, mut fire) in query.iter_mut() {
        fire.elapsed += time.delta_secs();
        let t = (fire.elapsed / fire.duration).min(1.0);
        transform.translation = fire.start.lerp(fire.target, t);
        if t >= 1.0 {
            // 目标被炸后的重新绘制
            redraw_ship_grid_sprite(
                fire.entity,
                battle_board.get_ship_state(**turn, fire.x, fire.y),
                &mut commands,
                &mut meshes,
                &mut materials,
                fire.x,
                fire.y,
                **turn,
            );

            // 炮弹销毁
            commands.entity(entity).despawn();
        }
    }
}

pub fn draw_ship_bullet(commands: &mut Commands, start_pos: Vec3, end_pos: Vec3, req: &ShootReq, turn: &Turn) {
    commands.spawn((
        Sprite {
            color: Color::srgb(1.0, 1.0, 1.0),
            custom_size: Some(Vec2::splat(30.0)),
            ..default()
        },
        Transform::from_xyz(start_pos.x, start_pos.y, start_pos.z),
        FireTarget {
            start: start_pos,
            target: end_pos,
            duration: 1.0,
            elapsed: 0.0,
            x: req.board_x,
            y: req.board_y,
            entity: req.entity,
        },
        StateScoped(*turn),
    ));
}
pub fn shoot_fire(start_pos: Vec3, req: &ShootReq, commands: &mut Commands, turn: &Turn) {
    let end_pos = Vec3::new(
        get_board_pos_x(req.board_x),
        get_board_pos_y(req.board_y),
        1.0,
    );
    draw_ship_bullet(commands, start_pos, end_pos, req, turn);
}

#[derive(Component)]
pub struct ShipGun {
    bullet: usize,
    pos: (f32, f32),
}

impl ShipGun {
    pub fn has_bullet(&self) -> bool {
        self.bullet > 0
    }
    pub fn del_bullet(&mut self) {
        self.bullet -= 1;
    }
}

#[derive(Component)]
pub struct ShootReq {
    pub(crate) board_x: usize,
    pub(crate) board_y: usize,
    pub entity: Entity,
}

pub fn init_gun_component(mut commands: Commands,
                          turn: Res<State<Turn>>,
) {
    info!("init_gun_component: now turn: {:?}", &**turn);
    match **turn {
        Turn::Me => {
            commands.spawn((
                ShipGun {
                    bullet: 1,
                    pos: (-500.0, 0.0),
                },
                StateScoped(Turn::Me),
            ));
        }
        Turn::Other => {
            commands.spawn((
                ShipGun {
                    bullet: 1,
                    pos: (500.0, 0.0),
                },
                StateScoped(Turn::Other),
            ));
        }
        Turn::SetupShip => {
            warn!("not allow init my gun component in setup ship state");
        }
    }
}

pub fn handle_shoot_req(
    gun: Single<&ShipGun>,
    mut req: Query<(Entity, &ShootReq)>,
    mut commands: Commands,
    turn: Res<State<Turn>>, // #spawn的东西要有turn的周期
) {
    let req_iter = req.iter_mut();
    for (req_entity, req) in req_iter {
        let start_pos = Vec3::new(gun.pos.0, gun.pos.1, 1.0);
        shoot_fire(start_pos, req, &mut commands, &turn);

        // del req
        commands.entity(req_entity).despawn();
    }
}

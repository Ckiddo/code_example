mod enter_docker;
use crate::battle_plug::GameState;
use crate::trade_plug::enter_docker::{init_textures, shopping_egui_ui};
use bevy::prelude::*;
use std::ops::DerefMut;
use bevy_egui::EguiPrimaryContextPass;

#[derive(Component)]
pub struct DockerTag;
fn setup_map_resource(
    assert_server: Res<AssetServer>,
    mut commands: Commands,
    trade_resource: Res<TradeResource>,
) {
    info!("init map");
    commands.spawn((
        Sprite {
            image: assert_server.load("boarder/map.png"),
            custom_size: Some(Vec2::new(1920.0 * 2.0, 1080.0 * 2.0)),
            ..default()
        },
        StateScoped(GameState::Trade),
    ));

    // init docker
    let docker_position = vec![
        Vec3::new(120.0, -237.0, 1.0) * 2.0,
        Vec3::new(-400.0, 100.0, 1.0) * 2.0,
        Vec3::new(280.0, 250.0, 1.0) * 2.0,
        Vec3::new(0.0, 0.0, 1.0) * 2.0,
    ];
    let docker_img = vec![
        assert_server.load("boarder/docker.png"),
        assert_server.load("boarder/docker2.png"),
        assert_server.load("boarder/docker3.png"),
        assert_server.load("boarder/docker.png"),
    ];
    for idx in 0..docker_position.len() {
        let son = commands
            .spawn((
                Text2d::new("F"),
                Transform::from_xyz(0.0, 50.0, 0.0),
                Visibility::Hidden,
            ))
            .id();

        commands
            .spawn((
                Sprite {
                    image: docker_img[idx].clone(),
                    custom_size: Some(Vec2::new(50.0, 50.0)),
                    ..default()
                },
                StateScoped(GameState::Trade),
                Transform::from_translation(docker_position[idx]),
                DockerTag,
            ))
            .add_child(son);
    }

    // init boat
    let pos_transform = Transform::from_translation(trade_resource.ship_pos);
    commands.spawn((
        Sprite {
            image: assert_server.load("ship.png"),
            // color: Color::srgb(0.5, 0.5, 0.5),
            custom_size: Some(Vec2::splat(30.0)),
            ..default()
        },
        // StateScoped(GameState::Trade),
        // 手动通过ShipTag管理析构
        Controller,
        MyPhysicsPos {
            pre_transform: pos_transform,
            transform: pos_transform,
            velocity: Default::default(),
            speed: 210.0,
        },
        AccumulatedInput(Vec2::new(0.0, 0.0)),
        ShipTag,
    ));
}
#[derive(Component)]
pub struct ShipTag;

#[derive(Debug, Component, Clone, Copy, PartialEq, Default, Deref, DerefMut)]
struct AccumulatedInput(Vec2);

fn interpolate_rendered_transform(
    fixed_time: Res<Time<Fixed>>,
    mut boat: Single<(&mut Transform, &MyPhysicsPos), With<Controller>>,
) {
    let (trans, my_physics_pos) = boat.deref_mut();

    let pre = my_physics_pos.pre_transform;
    let cur = my_physics_pos.transform;

    let alpha = fixed_time.overstep_fraction();

    let rendered_translation = pre.translation.lerp(cur.translation, alpha);
    trans.translation = rendered_translation;
}

fn handle_input(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut query: Query<(&mut AccumulatedInput, &mut MyPhysicsPos)>,
    q_shop: Query<(), With<InShop>>,
) {
    if let Ok(()) = q_shop.single() {
        // 有商店，不接受用户输入
        return;
    }
    for (mut input, mut physics_pos) in query.iter_mut() {
        if keyboard_input.pressed(KeyCode::KeyW) {
            input.y += 1.0;
        }
        if keyboard_input.pressed(KeyCode::KeyS) {
            input.y -= 1.0;
        }
        if keyboard_input.pressed(KeyCode::KeyA) {
            input.x -= 1.0;
        }
        if keyboard_input.pressed(KeyCode::KeyD) {
            input.x += 1.0;
        }
        physics_pos.velocity = input.normalize_or_zero() * physics_pos.speed;
    }
}

#[derive(Component)]
pub struct MyPhysicsPos {
    pre_transform: Transform,
    transform: Transform,

    speed: f32,
    velocity: Vec2,
}
#[derive(Component)]
pub struct Controller;

pub struct TradePlug;

fn advance_physics(
    fixed_time: Res<Time<Fixed>>,
    mut query: Query<(&mut MyPhysicsPos, &mut AccumulatedInput)>,
) {
    for (mut physics_pos, mut input) in query.iter_mut() {
        physics_pos.pre_transform = physics_pos.transform;

        let v = physics_pos.velocity;
        physics_pos.transform.translation =
            (v * fixed_time.delta_secs() + physics_pos.transform.translation.xy()).extend(2.0);
        input.0 = Vec2::ZERO;
    }
}

#[derive(Resource)]
pub struct TradeResource {
    ship_pos: Vec3,
}
impl Default for TradeResource {
    fn default() -> Self {
        Self {
            ship_pos: Vec3::new(0.0, 0.0, 2.0),
        }
    }
}

pub fn save_ship_pos(
    mut trade_resource: ResMut<TradeResource>,
    ship: Single<(Entity, &Transform), With<ShipTag>>,
    mut commands: Commands,
) {
    let (e, t) = *ship;
    info!("ship pos save to: {:?}", &t.translation);
    trade_resource.ship_pos = t.translation.clone();
    commands.entity(e).despawn();
}

pub fn follow_ship(
    mut camera: Single<&mut Transform, (With<Camera2d>, Without<ShipTag>)>,
    boat: Single<&Transform, With<ShipTag>>,
) {
    camera.translation = boat.translation.xy().extend(camera.translation.z);
}

fn v2_distance(v1: &Transform, v2: &Transform) -> f32 {
    let v1 = v1.translation.xy();
    let v2 = v2.translation.xy();
    v1.distance(v2)
}

fn find_closest_docker<'a, 'b>(
    dockers: &'a Vec<(Entity, &Transform)>,
    ship: &'b Single<&Transform, With<ShipTag>>,
) -> (Entity, &'a Transform) {
    let min_docker = dockers
        .iter()
        .min_by(|(_e1, pos1), (_e2, pos2)| {
            let d1 = v2_distance(*pos1, **ship);
            let d2 = v2_distance(*pos2, **ship);
            d1.total_cmp(&d2)
        })
        .unwrap();
    *min_docker
}

fn find_closest_docker_inrange<'a, 'b>(
    dockers: &'a Vec<(Entity, &Transform)>,
    ship: &'b Single<&Transform, With<ShipTag>>,
    range: f32,
) -> Option<Entity> {
    let (e, docker) = find_closest_docker(dockers, ship);
    let now_docker = if v2_distance(docker, ship) <= range {
        Some(e)
    } else {
        None
    };
    now_docker
}

#[derive(Component)]
pub struct InShop;

// 进入商店的状态不做resource持久
// 检测到按下就创建一个Component
// 再用另一个system做update显示商店
pub fn enter_shopping(
    mut commands: Commands,
    dockers: Query<(Entity, &Transform, &Children), With<DockerTag>>,
    ship: Single<&Transform, With<ShipTag>>,
    keys: Res<ButtonInput<KeyCode>>,
    q_ship: Query<(), With<InShop>>,
) {
    if keys.just_pressed(KeyCode::KeyF) && q_ship.is_empty() {
        let td = dockers.iter().map(|(e, t, _c)| (e, t)).collect::<Vec<_>>();
        let now_docker = find_closest_docker_inrange(&td, &ship, 60.0);
        if now_docker.is_some() {
            commands.spawn((InShop, StateScoped(GameState::Trade)));
        }
    }
}
pub fn update_f_visibility(
    dockers: Query<(Entity, &Transform, &Children), With<DockerTag>>,
    ship: Single<&Transform, With<ShipTag>>,
    mut visibility: Query<&mut Visibility>,
) {
    let td = dockers.iter().map(|(e, t, _c)| (e, t)).collect::<Vec<_>>();
    let now_docker = find_closest_docker_inrange(&td, &ship, 60.0);
    for (docker_entity, _docker_trans, docker_children) in dockers.iter() {
        if let Some(nd) = now_docker {
            if docker_entity == nd {
                for &child in docker_children {
                    if let Ok(mut vis) = visibility.get_mut(child) {
                        *vis = Visibility::Visible;
                    }
                }
            }
        } else {
            for &child in docker_children {
                if let Ok(mut vis) = visibility.get_mut(child) {
                    *vis = Visibility::Hidden;
                }
            }
        }
    }
}

impl Plugin for TradePlug {
    fn build(&self, app: &mut App) {
        app.init_resource::<TradeResource>();

        // init map
        app.add_systems(OnEnter(GameState::Trade), setup_map_resource);
        app.add_systems(OnExit(GameState::Trade), save_ship_pos);

        // 输入
        app.add_systems(
            FixedUpdate,
            advance_physics.run_if(in_state(GameState::Trade)),
        );

        // wasd移动和运动的插值
        app.add_systems(
            RunFixedMainLoop,
            (
                handle_input
                    .in_set(RunFixedMainLoopSystem::BeforeFixedMainLoop)
                    .run_if(in_state(GameState::Trade)),
                interpolate_rendered_transform
                    .in_set(RunFixedMainLoopSystem::AfterFixedMainLoop)
                    .run_if(in_state(GameState::Trade)),
            ),
        );

        app.add_systems(Update, follow_ship.run_if(in_state(GameState::Trade)));

        // 显示F
        app.add_systems(
            Update,
            update_f_visibility.run_if(in_state(GameState::Trade)),
        );
        app.add_systems(Update, enter_shopping.run_if(in_state(GameState::Trade)));

        // 商店ui
        app.add_systems(EguiPrimaryContextPass, shopping_egui_ui.run_if(in_state(GameState::Trade)));

        // 商店贴图
        app.add_systems(Startup, init_textures);
    }
}

use bevy::prelude::Query;
use tracing::{info};
use crate::battle_plug::shoot::{ShipGun, ShootReq};
use crate::battle_plug::{BattleBoard, GridCellButton, Turn};
use bevy::prelude::*;
use crate::battle_plug::put_ship::spawn_me_state_button;

// system
pub fn make_ai_shoot(
    mut gun: Single<&mut ShipGun>,
    mut commands: Commands,
    mut battle_board: ResMut<BattleBoard>,
    query: Query<(Entity ,&GridCellButton)>,
) {
    let turn = Turn::Other;
    info!("ai shooting");
    assert!(gun.has_bullet());

    if let Some((x, y)) = battle_board.get_valid_pos(turn){
        let entity = query.iter().find(|(_e, b)|{
            b.x == x && b.y == y
        }).unwrap();

        // 改变自身状态
        battle_board.shoot(turn, x, y);
        // 修改炮弹数量
        gun.del_bullet();
        // 开启下一回合的按钮
        spawn_me_state_button(&mut commands);

        // 播放炮弹动画
        info!("shoot req: {} {}", x, y);
        commands.spawn(ShootReq {
            board_x: x,
            board_y: y,
            entity: entity.0,
        });
    }else{
        // player win
        // info!("player win");
    }
}

#[derive(Clone, PartialEq)]
pub enum ShipState {
    None,     // 没船 没炸
    Boomed,   // 有船 炸掉
    HasShip,  // 有船 没炸
    Attacked, // 没船 炸过
}
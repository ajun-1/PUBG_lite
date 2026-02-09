//! # 插件模块
//! 
//! 游戏各功能模块的插件定义

pub mod game;
pub mod player;
pub mod ai;
pub mod weapon;
pub mod world;

pub use game::GamePlugin;
pub use player::PlayerPlugin;
pub use ai::AIPlugin;
pub use weapon::WeaponPlugin;
pub use world::WorldPlugin;

//! # 核心组件模块
//! 
//! 定义游戏所需的所有 ECS 组件

pub mod health;
pub mod inventory;
pub mod weapon;
pub mod player;
pub mod ai;
pub mod physics;
pub mod world;

pub use health::*;
pub use inventory::*;
pub use weapon::*;
pub use player::*;
pub use ai::*;
pub use physics::*;
pub use world::*;

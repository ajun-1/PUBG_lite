//! # 世界插件
//! 
//! 世界生成与管理

use bevy::prelude::*;
use crate::systems::world::WorldSystemPlugin;

/// 世界插件
pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(WorldSystemPlugin);
    }
}

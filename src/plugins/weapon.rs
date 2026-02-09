//! # 武器插件
//! 
//! 武器系统

use bevy::prelude::*;
use crate::systems::weapon::WeaponSystemPlugin;
use crate::systems::physics::PhysicsSystemPlugin;

/// 武器插件
pub struct WeaponPlugin;

impl Plugin for WeaponPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_plugins(WeaponSystemPlugin)
            .add_plugins(PhysicsSystemPlugin);
    }
}

//! # 玩家插件
//! 
//! 玩家相关的所有系统和设置

use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use crate::components::player::*;
use crate::components::health::*;
use crate::components::inventory::*;
use crate::components::weapon::*;
use crate::components::physics::*;
use crate::systems::player::PlayerSystemPlugin;
use crate::GameState;

/// 玩家插件
pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_plugins(PlayerSystemPlugin)
            .add_systems(OnEnter(GameState::Playing), spawn_player);
    }
}

/// 生成玩家实体
fn spawn_player(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    info!("Spawning player...");
    
    let spawn_position = Vec3::new(0.0, 10.0, 0.0);
    
    // 玩家实体
    let player_entity = commands.spawn((
        // 玩家组件
        PlayerBundle::default(),
        
        // 健康系统
        BodyHealth::new(),
        
        // 背包系统
        InventorySystem::new(),
        QuickBar::new(),
        
        // 物理组件
        CharacterController::default(),
        LeanState::new(),
        CameraController::default(),
        
        // 变换
        Transform::from_translation(spawn_position),
        
        // 碰撞体
        Collider::capsule_y(0.8, 0.3),
        RigidBody::KinematicPositionBased,
        
        // 可见性
        Visibility::default(),
    )).id();
    
    // 给玩家装备背包
    if let Some(mut entity_commands) = commands.get_entity(player_entity) {
        // 初始化背包
        entity_commands.insert(create_initial_inventory());
    }
    
    // 生成初始武器
    let weapon_entity = commands.spawn((
        WeaponBundle::akm(),
        EquippedWeapon,
        Transform::default(),
    )).id();
    
    // 将武器设为玩家的子实体
    commands.entity(player_entity).add_child(weapon_entity);
    
    // 生成第一人称相机
    commands.spawn((
        Camera3d::default(),
        Transform::from_translation(spawn_position + Vec3::Y * 1.6)
            .looking_at(spawn_position + Vec3::new(0.0, 1.6, -1.0), Vec3::Y),
        Projection::Perspective(PerspectiveProjection {
            fov: 90.0_f32.to_radians(),
            near: 0.1,
            far: 2000.0,
            ..default()
        }),
    ));
    
    // 添加方向光
    commands.spawn((
        DirectionalLight {
            color: Color::srgb(1.0, 0.95, 0.85),
            illuminance: 50000.0,
            shadows_enabled: true,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(
            EulerRot::XYZ,
            -45.0_f32.to_radians(),
            30.0_f32.to_radians(),
            0.0,
        )),
    ));
    
    info!("Player spawned at {:?}", spawn_position);
}

/// 创建初始背包配置
fn create_initial_inventory() -> InventorySystem {
    let mut inventory = InventorySystem::new();
    
    // 装备一个中型背包
    inventory.equip_backpack(crate::components::inventory::ItemSize::new(8, 6));
    
    // 装备战术背心
    inventory.equip_rig(crate::components::inventory::ItemSize::new(4, 4));
    
    inventory
}

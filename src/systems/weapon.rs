//! # 武器系统
//! 
//! 武器射击、换弹、后坐力处理

use bevy::prelude::*;
use crate::components::weapon::*;
use crate::components::player::*;
use crate::components::physics::*;
use crate::components::health::*;
use crate::GameState;

/// 射击事件
#[derive(Event, Debug)]
pub struct ShootEvent {
    pub shooter: Entity,
    pub weapon_entity: Entity,
}

/// 处理玩家射击输入
pub fn handle_shoot_input(
    player_query: Query<(Entity, &PlayerInput), With<Player>>,
    mut weapon_query: Query<(Entity, &Parent, &WeaponData, &mut WeaponState), With<EquippedWeapon>>,
    time: Res<Time>,
    mut shoot_events: EventWriter<ShootEvent>,
) {
    let current_time = time.elapsed_secs_f64();
    
    for (player_entity, input) in player_query.iter() {
        // 寻找玩家持有的武器
        for (weapon_entity, parent, weapon_data, mut weapon_state) in weapon_query.iter_mut() {
            if parent.get() != player_entity {
                continue;
            }
            
            // 检查换弹
            weapon_state.check_reload_complete(current_time);
            
            // 根据射击模式处理输入
            let should_fire = match weapon_data.current_fire_mode {
                FireMode::FullAuto => input.fire,
                FireMode::SemiAuto | FireMode::BoltAction | FireMode::PumpAction => {
                    // 需要检测按下瞬间（这里简化处理）
                    input.fire && weapon_state.can_fire(current_time, weapon_data.fire_interval())
                }
                FireMode::Burst2 | FireMode::Burst3 => input.fire,
            };
            
            if should_fire && weapon_state.can_fire(current_time, weapon_data.fire_interval()) {
                shoot_events.send(ShootEvent {
                    shooter: player_entity,
                    weapon_entity,
                });
                
                weapon_state.last_fire_time = current_time;
            }
        }
    }
}

/// 处理换弹输入
pub fn handle_reload_input(
    player_query: Query<(Entity, &PlayerInput), With<Player>>,
    mut weapon_query: Query<(&Parent, &mut WeaponState), With<EquippedWeapon>>,
    time: Res<Time>,
) {
    let current_time = time.elapsed_secs_f64();
    
    for (player_entity, input) in player_query.iter() {
        if !input.reload {
            continue;
        }
        
        for (parent, mut weapon_state) in weapon_query.iter_mut() {
            if parent.get() != player_entity {
                continue;
            }
            
            // 开始换弹（2.5秒换弹时间）
            weapon_state.start_reload(current_time, 2.5);
        }
    }
}

/// 执行射击
pub fn execute_shooting(
    mut events: EventReader<ShootEvent>,
    mut weapon_query: Query<(&WeaponData, &WeaponAttachments, &mut WeaponState)>,
    shooter_query: Query<(&Transform, &CameraController)>,
    health_query: Query<&BodyHealth>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for event in events.read() {
        let Ok((weapon_data, attachments, mut weapon_state)) = weapon_query.get_mut(event.weapon_entity) else {
            continue;
        };
        
        let Ok((shooter_transform, camera)) = shooter_query.get(event.shooter) else {
            continue;
        };
        
        // 消耗弹药
        if !weapon_state.consume_ammo() {
            continue;
        }
        
        // 计算射击方向
        let muzzle_position = shooter_transform.translation + Vec3::Y * 1.5;
        let base_direction = camera.forward();
        
        // 应用精度偏差
        let accuracy = weapon_data.base_accuracy + attachments.total_accuracy_modifier();
        let spread = calculate_spread(
            accuracy,
            weapon_state.is_aiming,
            health_query.get(event.shooter).ok(),
        );
        
        let spread_rotation = Quat::from_euler(
            EulerRot::XYZ,
            (rand::random::<f32>() - 0.5) * spread,
            (rand::random::<f32>() - 0.5) * spread,
            0.0,
        );
        
        let fire_direction = (spread_rotation * base_direction).normalize();
        
        // 计算子弹参数
        let ammo = &weapon_data.ammo_type;
        let velocity = fire_direction * ammo.muzzle_velocity();
        
        // 生成子弹实体
        commands.spawn((
            Mesh3d(meshes.add(Sphere::new(0.005))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::srgb(1.0, 0.9, 0.3),
                emissive: LinearRgba::new(10.0, 8.0, 2.0, 1.0),
                ..default()
            })),
            Transform::from_translation(muzzle_position),
            Projectile::rifle_bullet(
                velocity,
                ammo.base_damage(),
                ammo.base_penetration(),
                Some(event.shooter),
            ),
        ));
        
        // 应用后坐力
        apply_recoil(
            &mut weapon_state,
            weapon_data.base_recoil,
            weapon_data.horizontal_recoil,
            &attachments,
        );
        
        info!("Shot fired! Ammo: {}/{}", weapon_state.current_ammo, weapon_state.magazine_capacity);
    }
}

/// 计算散布
fn calculate_spread(base_accuracy: f32, is_aiming: bool, health: Option<&BodyHealth>) -> f32 {
    let mut spread = base_accuracy.to_radians() / 60.0; // MOA 转弧度
    
    // 瞄准减少散布
    if is_aiming {
        spread *= 0.3;
    }
    
    // 健康状态影响
    if let Some(health) = health {
        spread /= health.aim_stability();
    }
    
    spread
}

/// 应用后坐力
fn apply_recoil(
    weapon_state: &mut WeaponState,
    base_recoil: f32,
    horizontal_recoil: f32,
    attachments: &WeaponAttachments,
) {
    let recoil_modifier = 1.0 + attachments.total_recoil_modifier() / 100.0;
    
    // 垂直后坐力
    let vertical = base_recoil * recoil_modifier * 0.01;
    
    // 水平后坐力（随机左右）
    let horizontal = (rand::random::<f32>() - 0.5) * horizontal_recoil * recoil_modifier * 0.01;
    
    weapon_state.recoil_accumulated += Vec2::new(horizontal, vertical);
}

/// 后坐力恢复
pub fn recoil_recovery(
    mut weapon_query: Query<&mut WeaponState>,
    time: Res<Time>,
) {
    let delta = time.delta_secs();
    let recovery_rate = 5.0; // 每秒恢复速度
    
    for mut state in weapon_query.iter_mut() {
        // 平滑恢复后坐力
        let recovery = recovery_rate * delta;
        
        if state.recoil_accumulated.length() < recovery {
            state.recoil_accumulated = Vec2::ZERO;
        } else {
            let normalized = state.recoil_accumulated.normalize();
            state.recoil_accumulated -= normalized * recovery;
        }
    }
}

/// 应用后坐力到相机
pub fn apply_recoil_to_camera(
    weapon_query: Query<(&Parent, &WeaponState), With<EquippedWeapon>>,
    mut player_query: Query<&mut CameraController, With<Player>>,
) {
    for (parent, weapon_state) in weapon_query.iter() {
        if let Ok(mut camera) = player_query.get_mut(parent.get()) {
            // 应用累积的后坐力
            camera.pitch += weapon_state.recoil_accumulated.y * 0.01;
            camera.yaw += weapon_state.recoil_accumulated.x * 0.01;
            
            // 限制俯仰角
            camera.pitch = camera.pitch.clamp(camera.min_pitch, camera.max_pitch);
        }
    }
}

/// 切换射击模式
pub fn switch_fire_mode(
    keyboard: Res<ButtonInput<KeyCode>>,
    player_query: Query<Entity, With<Player>>,
    mut weapon_query: Query<(&Parent, &mut WeaponData), With<EquippedWeapon>>,
) {
    if !keyboard.just_pressed(KeyCode::KeyB) {
        return;
    }
    
    for player_entity in player_query.iter() {
        for (parent, mut weapon_data) in weapon_query.iter_mut() {
            if parent.get() != player_entity {
                continue;
            }
            
            weapon_data.cycle_fire_mode();
            info!("Fire mode: {:?}", weapon_data.current_fire_mode);
        }
    }
}

/// 瞄准状态更新
pub fn update_aim_state(
    player_query: Query<(Entity, &PlayerInput), With<Player>>,
    mut weapon_query: Query<(&Parent, &mut WeaponState), With<EquippedWeapon>>,
) {
    for (player_entity, input) in player_query.iter() {
        for (parent, mut weapon_state) in weapon_query.iter_mut() {
            if parent.get() != player_entity {
                continue;
            }
            
            weapon_state.is_aiming = input.aim;
        }
    }
}

/// 武器系统插件
pub struct WeaponSystemPlugin;

impl Plugin for WeaponSystemPlugin {
    fn build(&self, app: &mut App) {
        app.add_event::<ShootEvent>()
            .add_systems(
                Update,
                (
                    handle_shoot_input,
                    handle_reload_input,
                    execute_shooting,
                    switch_fire_mode,
                    update_aim_state,
                    recoil_recovery,
                    apply_recoil_to_camera,
                )
                .chain()
                .run_if(in_state(GameState::Playing))
            );
    }
}

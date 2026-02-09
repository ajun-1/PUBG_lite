//! # 物理系统
//! 
//! 子弹飞行、穿透计算、角色控制器更新

use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use crate::components::physics::*;
use crate::components::health::*;
use crate::GameState;

/// 更新子弹物理
/// 
/// ## 弹道模型
/// 
/// ```text
/// 子弹飞行 → 重力影响 → 空气阻力 → 位置更新 → 碰撞检测
///                                      ↓
///                              击中物体 → 穿透计算 → 伤害分配
/// ```
pub fn update_projectiles(
    mut commands: Commands,
    mut projectile_query: Query<(Entity, &mut Transform, &mut Projectile)>,
    time: Res<Time>,
) {
    let delta = time.delta_secs();
    let gravity = 9.8;
    
    for (entity, mut transform, mut projectile) in projectile_query.iter_mut() {
        // 更新物理
        projectile.update_physics(delta, gravity);
        
        // 更新位置
        transform.translation += projectile.velocity * delta;
        
        // 更新朝向（子弹朝向速度方向）
        if projectile.velocity.length_squared() > 0.01 {
            let forward = projectile.velocity.normalize();
            transform.look_to(forward, Vec3::Y);
        }
        
        // 检查是否应该销毁
        if !projectile.is_alive() {
            commands.entity(entity).despawn();
        }
    }
}

/// 子弹碰撞检测
pub fn projectile_collision(
    mut commands: Commands,
    projectile_query: Query<(Entity, &Transform, &Projectile)>,
    rapier_context: Query<&RapierContext>,
    penetrable_query: Query<&Penetrable>,
    body_health_query: Query<(Entity, &Transform), With<BodyHealth>>,
    mut damage_events: EventWriter<DamageEvent>,
) {
    let Ok(context) = rapier_context.get_single() else {
        return;
    };
    
    for (bullet_entity, bullet_transform, projectile) in projectile_query.iter() {
        let ray_origin = bullet_transform.translation;
        let ray_direction = projectile.velocity.normalize();
        let max_distance = projectile.velocity.length() * (1.0 / 60.0); // 一帧的飞行距离
        
        // 射线检测
        if let Some((hit_entity, distance)) = context.cast_ray(
            ray_origin,
            ray_direction,
            max_distance,
            false,
            QueryFilter::default()
                .exclude_collider(bullet_entity)
                .exclude_collider(projectile.shooter.unwrap_or(Entity::PLACEHOLDER)),
        ) {
            let hit_point = ray_origin + ray_direction * distance;
            
            // 检查是否击中可穿透物体
            if let Ok(penetrable) = penetrable_query.get(hit_entity) {
                // 计算入射角
                let impact_angle = 0.0; // 简化：假设垂直入射
                let normal = -ray_direction; // 简化
                
                let result = calculate_penetration(
                    projectile,
                    penetrable,
                    impact_angle,
                    normal,
                );
                
                if result.penetrated {
                    // 穿透成功 - 子弹继续飞行但减少伤害
                    // TODO: 更新子弹参数
                    info!("Bullet penetrated {:?}", penetrable.material);
                } else if result.ricocheted {
                    // 跳弹
                    info!("Bullet ricocheted!");
                    commands.entity(bullet_entity).despawn();
                } else {
                    // 被挡住
                    commands.entity(bullet_entity).despawn();
                }
            }
            
            // 检查是否击中有生命值的实体
            for (health_entity, health_transform) in body_health_query.iter() {
                let distance_to_target = hit_point.distance(health_transform.translation);
                
                if distance_to_target < 1.0 && health_entity == hit_entity {
                    // 确定击中的身体部位
                    let body_part = determine_body_part(
                        hit_point,
                        health_transform.translation,
                    );
                    
                    // 发送伤害事件
                    damage_events.send(DamageEvent::bullet(
                        health_entity,
                        body_part,
                        projectile.current_damage(),
                        projectile.shooter,
                    ));
                    
                    info!(
                        "Hit {:?} in {:?} for {} damage",
                        health_entity, body_part, projectile.current_damage()
                    );
                    
                    // 销毁子弹（或减少穿透次数）
                    commands.entity(bullet_entity).despawn();
                    break;
                }
            }
        }
    }
}

/// 根据击中位置确定身体部位
fn determine_body_part(hit_point: Vec3, target_position: Vec3) -> BodyPart {
    let relative_height = hit_point.y - target_position.y;
    
    // 简化的身体部位判定
    if relative_height > 1.5 {
        BodyPart::Head
    } else if relative_height > 1.0 {
        BodyPart::Thorax
    } else if relative_height > 0.7 {
        BodyPart::Stomach
    } else if relative_height > 0.3 {
        // 判断左右
        let relative_x = hit_point.x - target_position.x;
        if relative_x > 0.0 {
            BodyPart::RightLeg
        } else {
            BodyPart::LeftLeg
        }
    } else {
        BodyPart::LeftLeg
    }
}

/// 角色控制器物理更新
pub fn update_character_controllers(
    mut query: Query<(&mut CharacterController, &mut Transform)>,
    rapier_context: Query<&RapierContext>,
    time: Res<Time>,
) {
    let delta = time.delta_secs();
    let _gravity = 9.8;
    
    let Ok(context) = rapier_context.get_single() else {
        return;
    };
    
    for (mut controller, mut transform) in query.iter_mut() {
        let position = transform.translation;
        
        // 地面检测
        let ground_ray_origin = position + Vec3::Y * 0.1;
        let ground_ray_dir = Vec3::NEG_Y;
        let ground_ray_length = 0.2;
        
        if let Some((_entity, distance)) = context.cast_ray(
            ground_ray_origin,
            ground_ray_dir,
            ground_ray_length,
            false,
            QueryFilter::default(),
        ) {
            controller.grounded = distance < 0.15;
            
            // 吸附地面
            if controller.grounded && controller.current_velocity.y < 0.0 {
                controller.current_velocity.y = 0.0;
                transform.translation.y = position.y - distance + 0.05;
            }
        } else {
            controller.grounded = false;
        }
        
        // 应用重力
        if !controller.grounded {
            controller.current_velocity.y -= 9.8 * delta;
        }
        
        // 应用水平移动
        let horizontal_movement = Vec3::new(
            controller.current_velocity.x,
            0.0,
            controller.current_velocity.z,
        ) * delta;
        
        // 简化的碰撞检测
        let capsule_height = 1.8;
        let capsule_radius = 0.3;
        
        // 前方碰撞检测
        if horizontal_movement.length() > 0.001 {
            let move_dir = horizontal_movement.normalize();
            
            if let Some((_entity, distance)) = context.cast_ray(
                position + Vec3::Y * capsule_height * 0.5,
                move_dir,
                horizontal_movement.length() + capsule_radius,
                false,
                QueryFilter::default(),
            ) {
                // 有碰撞，尝试滑动
                if distance < capsule_radius * 1.5 {
                    // 阻止移动
                    controller.current_velocity.x = 0.0;
                    controller.current_velocity.z = 0.0;
                }
            }
        }
        
        // 应用垂直移动
        transform.translation.y += controller.current_velocity.y * delta;
        
        // 防止掉入地下
        if transform.translation.y < 0.0 {
            transform.translation.y = 0.0;
            controller.current_velocity.y = 0.0;
            controller.grounded = true;
        }
    }
}

/// 跌落伤害计算
pub fn calculate_fall_damage(
    mut query: Query<(Entity, &CharacterController, &mut Transform)>,
    mut damage_events: EventWriter<DamageEvent>,
    mut fall_state: Local<std::collections::HashMap<Entity, f32>>,
) {
    for (entity, controller, transform) in query.iter_mut() {
        let was_falling = fall_state.get(&entity).copied().unwrap_or(0.0);
        
        if controller.grounded && was_falling > 3.0 {
            // 计算跌落伤害
            let fall_speed = was_falling;
            let damage = (fall_speed - 3.0) * 10.0; // 超过3m/s开始受伤
            
            if damage > 0.0 {
                // 跌落主要伤害腿部
                damage_events.send(DamageEvent::fall(entity, damage * 0.6));
                
                // 也可能伤害腹部
                if damage > 20.0 {
                    damage_events.send(DamageEvent {
                        target: entity,
                        body_part: BodyPart::Stomach,
                        base_damage: damage * 0.4,
                        damage_type: DamageType::Fall,
                        causes_bleeding: false,
                        bleed_rate: 0.0,
                        can_fracture: damage > 30.0,
                        source: None,
                    });
                }
                
                info!("Fall damage: {} (speed: {} m/s)", damage, fall_speed);
            }
        }
        
        // 记录下落速度
        if !controller.grounded {
            fall_state.insert(entity, (-controller.current_velocity.y).max(0.0));
        } else {
            fall_state.insert(entity, 0.0);
        }
    }
}

/// 物理系统插件
pub struct PhysicsSystemPlugin;

impl Plugin for PhysicsSystemPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                update_projectiles,
                projectile_collision,
                update_character_controllers,
                calculate_fall_damage,
            )
            .chain()
            .run_if(in_state(GameState::Playing))
        );
    }
}

//! # AI 系统
//! 
//! 敌人 AI 行为逻辑
//! 
//! ## 架构
//! 
//! 使用分层系统设计：
//! 1. 感知层 - 检测玩家和威胁
//! 2. 决策层 - 行为树/状态机
//! 3. 执行层 - 具体动作
//!
//! ## 性能优化
//! 
//! - 分帧更新：不是每个 AI 每帧都更新
//! - 空间分区：使用网格加速邻近查询
//! - 视线检测缓存

use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use crate::components::ai::*;
use crate::components::player::Player;
use crate::components::health::BodyHealth;

// ============================================================================
// 感知系统
// ============================================================================

/// AI 视觉感知系统
/// 
/// 使用射线检测来检查是否能看到玩家
pub fn ai_visual_perception(
    mut ai_query: Query<(Entity, &Transform, &AIConfig, &mut AIPerception), With<AIAgent>>,
    player_query: Query<(Entity, &Transform), With<Player>>,
    rapier_context: Query<&RapierContext>,
    time: Res<Time>,
) {
    let current_time = time.elapsed_secs_f64();
    
    // 限制更新频率
    const PERCEPTION_UPDATE_INTERVAL: f64 = 0.1; // 100ms
    
    let Ok(context) = rapier_context.get_single() else {
        return;
    };
    
    for (ai_entity, ai_transform, config, mut perception) in ai_query.iter_mut() {
        // 分帧更新
        if current_time - perception.last_update_time < PERCEPTION_UPDATE_INTERVAL {
            continue;
        }
        perception.last_update_time = current_time;
        
        let ai_pos = ai_transform.translation;
        let ai_forward = ai_transform.forward();
        
        for (player_entity, player_transform) in player_query.iter() {
            let player_pos = player_transform.translation;
            let to_player = player_pos - ai_pos;
            let distance = to_player.length();
            
            // 距离检查
            if distance > config.sight_range {
                continue;
            }
            
            // 视野角度检查
            let to_player_dir = to_player.normalize();
            let angle = ai_forward.dot(to_player_dir).acos().to_degrees();
            if angle > config.fov / 2.0 {
                continue;
            }
            
            // 射线检测（检查遮挡）
            let ray_origin = ai_pos + Vec3::Y * 1.5; // 眼睛高度
            let ray_direction = to_player_dir;
            let max_distance = distance;
            
            let is_visible = if let Some((_entity, hit_distance)) = context.cast_ray(
                ray_origin,
                ray_direction,
                max_distance,
                false,
                QueryFilter::default().exclude_collider(ai_entity),
            ) {
                // 如果击中的距离接近玩家距离，说明没有遮挡
                (hit_distance - distance).abs() < 1.0
            } else {
                // 没有击中任何物体，可以看到
                true
            };
            
            // 更新感知目标
            let target = PerceivedTarget {
                entity: player_entity,
                last_known_position: player_pos,
                last_seen_time: current_time,
                is_visible,
                threat_level: calculate_threat_level(distance, is_visible),
                distance,
            };
            
            perception.update_target(target);
            
            // 设置主要目标
            if is_visible && perception.primary_target.is_none() {
                perception.primary_target = Some(player_entity);
            }
        }
        
        // 清理过时目标
        perception.cleanup_stale_targets(current_time, 10.0);
    }
}

/// 计算威胁等级
fn calculate_threat_level(distance: f32, is_visible: bool) -> f32 {
    let distance_factor = 1.0 - (distance / 100.0).min(1.0);
    let visibility_factor = if is_visible { 1.0 } else { 0.3 };
    distance_factor * visibility_factor
}

/// AI 听觉感知系统
/// 
/// 模拟 AI "听"玩家脚步声的能力
pub fn ai_auditory_perception(
    mut ai_query: Query<(Entity, &Transform, &AIConfig, &mut AIPerception), With<AIAgent>>,
    player_query: Query<(&Transform, &crate::components::player::PlayerState), With<Player>>,
    time: Res<Time>,
) {
    let current_time = time.elapsed_secs_f64();
    
    for (_ai_entity, ai_transform, config, mut perception) in ai_query.iter_mut() {
        let ai_pos = ai_transform.translation;
        
        for (player_transform, player_state) in player_query.iter() {
            let player_pos = player_transform.translation;
            let distance = ai_pos.distance(player_pos);
            
            // 根据玩家状态计算声音传播距离
            let sound_range = if player_state.is_sprinting {
                config.hearing_range * 1.5
            } else if player_state.current_speed > 0.1 {
                config.hearing_range
            } else {
                config.hearing_range * 0.3 // 静止时几乎无声
            };
            
            if distance <= sound_range {
                // 创建声音事件
                let sound = SoundEvent {
                    position: player_pos,
                    sound_type: if player_state.is_sprinting {
                        SoundType::Sprint
                    } else {
                        SoundType::Footstep
                    },
                    volume: 1.0 - (distance / sound_range),
                    time: current_time,
                    source: None, // 玩家实体
                };
                
                perception.heard_sounds.push_back(sound);
                
                // 限制队列大小
                if perception.heard_sounds.len() > 10 {
                    perception.heard_sounds.pop_front();
                }
            }
        }
    }
}

// ============================================================================
// 行为决策系统
// ============================================================================

/// AI 行为状态机更新
pub fn ai_behavior_state_machine(
    mut query: Query<(
        &AIConfig,
        &AIPerception,
        &mut AIBehaviorStateComponent,
        &BodyHealth,
    ), With<AIAgent>>,
    time: Res<Time>,
) {
    let current_time = time.elapsed_secs_f64();
    
    for (config, perception, mut behavior, health) in query.iter_mut() {
        let current_state = behavior.state;
        let time_in_state = behavior.time_in_state(current_time);
        
        // 状态转换逻辑
        let new_state = match current_state {
            AIBehaviorState::Idle => {
                if perception.has_visible_targets() {
                    AIBehaviorState::Combat
                } else if !perception.heard_sounds.is_empty() {
                    AIBehaviorState::Alert
                } else {
                    AIBehaviorState::Idle
                }
            }
            
            AIBehaviorState::Patrolling => {
                if perception.has_visible_targets() {
                    AIBehaviorState::Combat
                } else if !perception.heard_sounds.is_empty() {
                    AIBehaviorState::Alert
                } else {
                    AIBehaviorState::Patrolling
                }
            }
            
            AIBehaviorState::Alert => {
                if perception.has_visible_targets() {
                    AIBehaviorState::Combat
                } else if time_in_state > 3.0 {
                    AIBehaviorState::Investigating
                } else {
                    AIBehaviorState::Alert
                }
            }
            
            AIBehaviorState::Investigating => {
                if perception.has_visible_targets() {
                    AIBehaviorState::Combat
                } else if time_in_state > 10.0 {
                    AIBehaviorState::Patrolling
                } else {
                    AIBehaviorState::Investigating
                }
            }
            
            AIBehaviorState::Combat => {
                // 检查是否需要找掩体
                if health.total_health() < health.max_total_health() * 0.3 {
                    if config.uses_cover {
                        AIBehaviorState::SeekingCover
                    } else {
                        AIBehaviorState::Retreating
                    }
                } else if !perception.has_visible_targets() && time_in_state > 3.0 {
                    AIBehaviorState::Searching
                } else {
                    // 考虑包抄
                    if config.uses_flanking && time_in_state > 5.0 && rand::random::<f32>() < 0.1 {
                        AIBehaviorState::Flanking
                    } else {
                        AIBehaviorState::Combat
                    }
                }
            }
            
            AIBehaviorState::SeekingCover => {
                // 找到掩体后转为战斗
                if time_in_state > 2.0 {
                    AIBehaviorState::Combat
                } else {
                    AIBehaviorState::SeekingCover
                }
            }
            
            AIBehaviorState::Flanking => {
                if time_in_state > 8.0 || perception.has_visible_targets() {
                    AIBehaviorState::Combat
                } else {
                    AIBehaviorState::Flanking
                }
            }
            
            AIBehaviorState::Searching => {
                if perception.has_visible_targets() {
                    AIBehaviorState::Combat
                } else if time_in_state > 15.0 {
                    AIBehaviorState::Patrolling
                } else {
                    AIBehaviorState::Searching
                }
            }
            
            AIBehaviorState::Retreating => {
                if time_in_state > 5.0 {
                    AIBehaviorState::Healing
                } else {
                    AIBehaviorState::Retreating
                }
            }
            
            AIBehaviorState::Healing => {
                if perception.has_visible_targets() && 
                   health.total_health() > health.max_total_health() * 0.5 {
                    AIBehaviorState::Combat
                } else if health.total_health() > health.max_total_health() * 0.8 {
                    AIBehaviorState::Patrolling
                } else {
                    AIBehaviorState::Healing
                }
            }
        };
        
        // 状态转换
        if new_state != current_state {
            behavior.transition_to(new_state, current_time);
            info!("AI state transition: {:?} -> {:?}", current_state, new_state);
        }
    }
}

// ============================================================================
// 战斗系统
// ============================================================================

/// AI 瞄准系统
pub fn ai_aiming(
    mut ai_query: Query<(
        &Transform,
        &AIConfig,
        &AIPerception,
        &AIBehaviorStateComponent,
        &mut AICombat,
    ), With<AIAgent>>,
    target_query: Query<&Transform, Without<AIAgent>>,
    time: Res<Time>,
) {
    let _delta = time.delta_secs();
    
    for (ai_transform, config, perception, behavior, mut combat) in ai_query.iter_mut() {
        // 只在战斗状态下瞄准
        if !matches!(behavior.state, AIBehaviorState::Combat | AIBehaviorState::SeekingCover) {
            combat.aim_position = None;
            continue;
        }
        
        // 获取主要目标
        let target_entity = match perception.primary_target {
            Some(e) => e,
            None => continue,
        };
        
        let Ok(target_transform) = target_query.get(target_entity) else {
            continue;
        };
        
        // 瞄准目标位置（胸部高度）
        let target_pos = target_transform.translation + Vec3::Y * 1.2;
        let ai_pos = ai_transform.translation + Vec3::Y * 1.5;
        
        // 应用精度偏移
        let accuracy = config.difficulty.accuracy();
        let spread = (1.0 - accuracy) * 0.5;
        let offset = Vec3::new(
            (rand::random::<f32>() - 0.5) * spread,
            (rand::random::<f32>() - 0.5) * spread,
            0.0,
        );
        
        combat.aim_position = Some(target_pos + offset);
        combat.current_target = Some(target_entity);
    }
}

/// AI 射击系统
pub fn ai_shooting(
    mut ai_query: Query<(
        Entity,
        &Transform,
        &AIConfig,
        &AIBehaviorStateComponent,
        &mut AICombat,
    ), With<AIAgent>>,
    time: Res<Time>,
    // 用于发射子弹的 commands
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let delta = time.delta_secs();
    
    for (ai_entity, ai_transform, config, behavior, mut combat) in ai_query.iter_mut() {
        // 更新冷却
        if combat.fire_cooldown > 0.0 {
            combat.fire_cooldown -= delta;
            continue;
        }
        
        // 只在战斗状态且有瞄准目标时射击
        if behavior.state != AIBehaviorState::Combat || combat.aim_position.is_none() {
            continue;
        }
        
        let aim_pos = combat.aim_position.unwrap();
        let muzzle_pos = ai_transform.translation + Vec3::Y * 1.5;
        let fire_direction = (aim_pos - muzzle_pos).normalize();
        
        // 发射子弹
        spawn_ai_bullet(
            &mut commands,
            &mut meshes,
            &mut materials,
            muzzle_pos,
            fire_direction,
            ai_entity,
        );
        
        // 设置冷却（根据难度调整射速）
        let base_cooldown = 0.3;
        combat.fire_cooldown = base_cooldown / config.difficulty.accuracy().max(0.3);
        
        // 连射计数
        combat.increment_burst();
        
        // 连射结束后有短暂停顿
        if combat.burst_count >= combat.burst_limit {
            combat.fire_cooldown += 0.5;
            combat.reset_burst();
        }
    }
}

/// 生成 AI 子弹
fn spawn_ai_bullet(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    position: Vec3,
    direction: Vec3,
    shooter: Entity,
) {
    use crate::components::physics::Projectile;
    use crate::components::weapon::AmmoType;
    
    let ammo = AmmoType::Rifle762x39;
    let velocity = direction * ammo.muzzle_velocity();
    
    commands.spawn((
        Mesh3d(meshes.add(Sphere::new(0.01))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.8, 0.0),
            emissive: LinearRgba::new(5.0, 4.0, 0.0, 1.0),
            ..default()
        })),
        Transform::from_translation(position),
        Projectile::rifle_bullet(velocity, ammo.base_damage(), ammo.base_penetration(), Some(shooter)),
    ));
}

// ============================================================================
// 移动系统
// ============================================================================

/// AI 巡逻移动
pub fn ai_patrol_movement(
    mut query: Query<(
        &AIConfig,
        &AIBehaviorStateComponent,
        &mut AINavigation,
        &mut Transform,
    ), With<AIAgent>>,
    time: Res<Time>,
) {
    let delta = time.delta_secs();
    
    for (config, behavior, mut nav, mut transform) in query.iter_mut() {
        if behavior.state != AIBehaviorState::Patrolling {
            continue;
        }
        
        // 获取下一个航点
        let target = match nav.next_waypoint() {
            Some(t) => t,
            None => {
                // 获取下一个巡逻点
                if let Some(patrol_point) = nav.next_patrol_point() {
                    nav.set_path(vec![patrol_point]);
                }
                continue;
            }
        };
        
        let to_target = target - transform.translation;
        let distance = to_target.length();
        
        // 到达检查
        if distance < nav.waypoint_threshold {
            nav.advance_waypoint();
            continue;
        }
        
        // 移动
        let direction = to_target.normalize();
        let movement = direction * config.patrol_speed * delta;
        transform.translation += movement;
        
        // 朝向目标
        let look_target = transform.translation + direction;
        transform.look_at(look_target, Vec3::Y);
    }
}

/// AI 战斗移动（包含掩体使用和包抄）
pub fn ai_combat_movement(
    mut query: Query<(
        &AIConfig,
        &AIBehaviorStateComponent,
        &AIPerception,
        &mut AINavigation,
        &mut Transform,
    ), With<AIAgent>>,
    time: Res<Time>,
) {
    let delta = time.delta_secs();
    
    for (config, behavior, perception, mut nav, mut transform) in query.iter_mut() {
        // 处理不同的战斗相关状态
        match behavior.state {
            AIBehaviorState::Combat => {
                // 战斗中适当移动以避免被击中
                if let Some(target) = perception.nearest_target() {
                    let to_target = target.last_known_position - transform.translation;
                    let distance = to_target.length();
                    
                    // 维持首选战斗距离
                    if distance < config.preferred_combat_distance * 0.5 {
                        // 太近，后退
                        let retreat_dir = -to_target.normalize();
                        transform.translation += retreat_dir * config.combat_speed * delta * 0.5;
                    } else if distance > config.preferred_combat_distance * 1.5 {
                        // 太远，接近
                        let approach_dir = to_target.normalize();
                        transform.translation += approach_dir * config.combat_speed * delta;
                    }
                    
                    // 面向目标
                    let look_target = transform.translation + to_target.normalize();
                    transform.look_at(look_target, Vec3::Y);
                }
            }
            
            AIBehaviorState::Flanking => {
                // 包抄移动 - 绕到目标侧面
                if let Some(target) = perception.nearest_target() {
                    let to_target = target.last_known_position - transform.translation;
                    
                    // 计算侧面方向
                    let side_dir = Vec3::new(-to_target.z, 0.0, to_target.x).normalize();
                    
                    // 向侧面移动
                    transform.translation += side_dir * config.combat_speed * delta;
                }
            }
            
            AIBehaviorState::SeekingCover => {
                // 向掩体移动
                if let Some(target) = nav.next_waypoint() {
                    let to_cover = target - transform.translation;
                    if to_cover.length() > 0.5 {
                        let direction = to_cover.normalize();
                        transform.translation += direction * config.combat_speed * 1.5 * delta;
                    } else {
                        nav.advance_waypoint();
                    }
                }
            }
            
            AIBehaviorState::Retreating => {
                // 撤退 - 远离目标
                if let Some(target) = perception.nearest_target() {
                    let retreat_dir = (transform.translation - target.last_known_position).normalize();
                    transform.translation += retreat_dir * config.combat_speed * delta;
                }
            }
            
            _ => {}
        }
    }
}

// ============================================================================
// 调查系统
// ============================================================================

/// AI 调查可疑声音
pub fn ai_investigate_sounds(
    mut query: Query<(
        &AIConfig,
        &AIBehaviorStateComponent,
        &mut AIPerception,
        &mut AINavigation,
        &mut Transform,
    ), With<AIAgent>>,
    time: Res<Time>,
) {
    let delta = time.delta_secs();
    
    for (config, behavior, mut perception, mut nav, mut transform) in query.iter_mut() {
        if behavior.state != AIBehaviorState::Investigating {
            continue;
        }
        
        // 获取最近的声音
        if nav.target_position.is_none() {
            if let Some(sound) = perception.pop_sound() {
                nav.target_position = Some(sound.position);
                nav.set_path(vec![sound.position]);
            }
        }
        
        // 移动到声音位置
        if let Some(target) = nav.next_waypoint() {
            let to_target = target - transform.translation;
            let distance = to_target.length();
            
            if distance < 2.0 {
                nav.advance_waypoint();
                nav.target_position = None;
            } else {
                let direction = to_target.normalize();
                transform.translation += direction * config.patrol_speed * 1.5 * delta;
                
                // 朝向目标
                let look_target = transform.translation + direction;
                transform.look_at(look_target, Vec3::Y);
            }
        }
    }
}

// ============================================================================
// AI 系统插件
// ============================================================================

/// AI 系统插件
pub struct AISystemPlugin;

impl Plugin for AISystemPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                // 感知层
                ai_visual_perception,
                ai_auditory_perception,
                // 决策层
                ai_behavior_state_machine,
                // 执行层 - 战斗
                ai_aiming,
                ai_shooting,
                // 执行层 - 移动
                ai_patrol_movement,
                ai_combat_movement,
                ai_investigate_sounds,
            )
            .chain()
            .run_if(in_state(crate::GameState::Playing))
        );
    }
}

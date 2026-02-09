//! # 健康系统
//! 
//! 处理伤害、流血、死亡等逻辑

use bevy::prelude::*;
use crate::components::health::*;

/// 处理伤害事件
/// 
/// # ECS 数据流
/// 
/// ```text
/// DamageEvent → 护甲检测 → 部位伤害计算 → 状态更新 → 死亡检测
///                  ↓
///            护甲耐久消耗
/// ```
pub fn process_damage_events(
    mut events: EventReader<DamageEvent>,
    mut health_query: Query<(&mut BodyHealth, Option<&Armor>)>,
    mut death_events: EventWriter<DeathEvent>,
) {
    for event in events.read() {
        // 获取目标的健康组件
        let Ok((mut health, armor)) = health_query.get_mut(event.target) else {
            continue;
        };
        
        // 计算实际伤害
        let mut final_damage = event.base_damage * event.body_part.damage_multiplier();
        
        // 护甲减伤
        if let Some(armor) = armor {
            if armor.protects(event.body_part) && armor.durability > 0.0 {
                let (reduced_damage, _armor_damage) = armor.calculate_damage_reduction(
                    final_damage,
                    event.base_damage * 0.5, // 简化：使用基础伤害作为穿透参考
                );
                final_damage = reduced_damage;
                // TODO: 处理护甲耐久消耗
            }
        }
        
        // 应用伤害
        let part_status = health.get_mut(event.body_part);
        let was_destroyed = part_status.take_damage(final_damage);
        
        // 处理流血
        if event.causes_bleeding && !part_status.status.is_destroyed() {
            part_status.apply_bleed(event.bleed_rate);
        }
        
        // 处理骨折
        if event.can_fracture && !part_status.status.is_fractured() {
            // 高伤害有概率造成骨折
            let fracture_chance = (final_damage / 50.0).min(0.8);
            if rand::random::<f32>() < fracture_chance {
                part_status.fracture();
            }
        }
        
        // 检查死亡
        if !health.is_alive() || (was_destroyed && event.body_part.is_vital()) {
            death_events.send(DeathEvent {
                entity: event.target,
                killer: event.source,
                fatal_hit: event.body_part,
            });
        }
    }
}

/// 处理流血 tick
pub fn process_bleeding(
    mut query: Query<&mut BodyHealth>,
    time: Res<Time>,
) {
    let delta = time.delta_secs();
    
    for mut health in query.iter_mut() {
        // 处理流血伤害
        let bleed_damage = health.process_bleeding(delta);
        
        if bleed_damage > 0.0 {
            // 流血造成的累计伤害可能导致死亡
            // 这里简化处理，不触发死亡事件
            // 实际应该分配到具体部位
        }
    }
}

/// 处理新陈代谢（能量和水分消耗）
pub fn process_metabolism(
    mut query: Query<(&mut BodyHealth, &crate::components::player::PlayerState)>,
    time: Res<Time>,
) {
    let delta = time.delta_secs();
    
    for (mut health, state) in query.iter_mut() {
        health.process_metabolism(delta, state.is_sprinting);
    }
}

/// 处理死亡事件
pub fn handle_death(
    mut events: EventReader<DeathEvent>,
    mut commands: Commands,
    query: Query<&Transform>,
) {
    for event in events.read() {
        info!(
            "Entity {:?} died from damage to {:?}, killed by {:?}",
            event.entity, event.fatal_hit, event.killer
        );
        
        // 获取位置用于掉落物品
        if let Ok(transform) = query.get(event.entity) {
            let _death_position = transform.translation;
            // TODO: 生成掉落物品
            // TODO: 生成尸体
        }
        
        // 移除实体（或转换为尸体）
        commands.entity(event.entity).despawn_recursive();
    }
}

/// 自然恢复系统
pub fn natural_recovery(
    mut query: Query<&mut BodyHealth>,
    time: Res<Time>,
) {
    let delta = time.delta_secs();
    
    for mut health in query.iter_mut() {
        // 只有在没有流血且有足够能量时才恢复
        if health.energy > 50.0 && health.hydration > 30.0 {
            for part in BodyPart::ALL {
                let part_status = health.get_mut(part);
                
                // 没有流血且未损坏的部位可以缓慢恢复
                if !part_status.status.is_bleeding() && !part_status.status.is_destroyed() {
                    let recovery_rate = 0.5; // 每秒恢复0.5点
                    part_status.heal(recovery_rate * delta);
                }
            }
        }
        
        // 能量恢复（如果水分充足）
        if health.hydration > 50.0 && health.energy < health.max_energy {
            health.energy = (health.energy + 0.2 * delta).min(health.max_energy);
        }
    }
}

/// 健康系统集合
pub struct HealthSystemPlugin;

impl Plugin for HealthSystemPlugin {
    fn build(&self, app: &mut App) {
        app.add_event::<DamageEvent>()
            .add_event::<DeathEvent>()
            .add_systems(
                Update,
                (
                    process_damage_events,
                    process_bleeding,
                    natural_recovery,
                    handle_death,
                ).chain()
            );
    }
}

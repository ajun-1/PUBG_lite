//! # 硬核身体健康系统
//! 
//! 仿《暗区突围》的拟真身体状态系统
//! 
//! ## 设计理念
//! 
//! 放弃传统的单一 HP 设计，采用多部位独立健康值系统：
//! - 头部、胸部、腹部、双臂、双腿分别追踪
//! - 每个部位可能处于：正常、受伤、流血、骨折、损坏（黑部位）状态
//! - 不同部位损伤会影响不同能力
//!
//! ## 性能考虑
//! 
//! 使用紧凑的数据结构，利用 Rust 的内存布局优化：
//! - BodyPartStatus 使用 repr(C) 保证内存对齐
//! - 状态使用位标记减少内存占用
//! - 利用缓存局部性提高遍历效率

use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::ops::{Index, IndexMut};

// ============================================================================
// 身体部位定义
// ============================================================================

/// 身体部位枚举
/// 
/// 使用 u8 repr 减少内存占用，同时支持作为数组索引
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum BodyPart {
    /// 头部 - 致命部位，伤害倍率最高
    Head = 0,
    /// 胸部 - 核心器官，伤害倍率高
    Thorax = 1,
    /// 腹部 - 包含胃部，影响代谢
    Stomach = 2,
    /// 左臂
    LeftArm = 3,
    /// 右臂
    RightArm = 4,
    /// 左腿
    LeftLeg = 5,
    /// 右腿
    RightLeg = 6,
}

impl BodyPart {
    /// 所有身体部位的迭代器
    pub const ALL: [BodyPart; 7] = [
        BodyPart::Head,
        BodyPart::Thorax,
        BodyPart::Stomach,
        BodyPart::LeftArm,
        BodyPart::RightArm,
        BodyPart::LeftLeg,
        BodyPart::RightLeg,
    ];
    
    /// 获取部位的基础生命值上限
    pub fn max_health(&self) -> f32 {
        match self {
            BodyPart::Head => 35.0,
            BodyPart::Thorax => 85.0,
            BodyPart::Stomach => 70.0,
            BodyPart::LeftArm | BodyPart::RightArm => 60.0,
            BodyPart::LeftLeg | BodyPart::RightLeg => 65.0,
        }
    }
    
    /// 获取伤害倍率
    pub fn damage_multiplier(&self) -> f32 {
        match self {
            BodyPart::Head => 4.0,      // 爆头高伤害
            BodyPart::Thorax => 1.5,    // 胸部较高
            BodyPart::Stomach => 1.2,   // 腹部中等
            BodyPart::LeftArm | BodyPart::RightArm => 0.7,
            BodyPart::LeftLeg | BodyPart::RightLeg => 0.8,
        }
    }
    
    /// 检查是否为致命部位
    pub fn is_vital(&self) -> bool {
        matches!(self, BodyPart::Head | BodyPart::Thorax)
    }
}

// ============================================================================
// 状态效果系统
// ============================================================================

/// 状态效果标记（位掩码）
/// 
/// 使用位标记实现高效的多状态管理
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatusFlags(u8);

impl StatusFlags {
    /// 无状态
    pub const NONE: u8 = 0b0000_0000;
    /// 流血状态 - 持续掉血
    pub const BLEEDING: u8 = 0b0000_0001;
    /// 骨折状态 - 影响移动/瞄准
    pub const FRACTURED: u8 = 0b0000_0010;
    /// 损坏状态（黑部位）- 部位完全失能
    pub const DESTROYED: u8 = 0b0000_0100;
    /// 疼痛状态 - 影响瞄准稳定性
    pub const PAIN: u8 = 0b0000_1000;
    /// 颤抖状态 - 严重影响精度
    pub const TREMOR: u8 = 0b0001_0000;
    
    pub fn new() -> Self {
        Self(Self::NONE)
    }
    
    pub fn has(&self, flag: u8) -> bool {
        (self.0 & flag) != 0
    }
    
    pub fn set(&mut self, flag: u8) {
        self.0 |= flag;
    }
    
    pub fn clear(&mut self, flag: u8) {
        self.0 &= !flag;
    }
    
    pub fn is_bleeding(&self) -> bool { self.has(Self::BLEEDING) }
    pub fn is_fractured(&self) -> bool { self.has(Self::FRACTURED) }
    pub fn is_destroyed(&self) -> bool { self.has(Self::DESTROYED) }
    pub fn has_pain(&self) -> bool { self.has(Self::PAIN) }
    pub fn has_tremor(&self) -> bool { self.has(Self::TREMOR) }
}

// ============================================================================
// 单个部位状态
// ============================================================================

/// 单个身体部位的完整状态
/// 
/// # 内存布局优化
/// 
/// 使用 repr(C) 确保字段按声明顺序排列
/// 总大小约 16 字节，缓存友好
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[repr(C)]
pub struct BodyPartStatus {
    /// 当前生命值
    pub current_health: f32,
    /// 最大生命值（可能被 debuff 降低）
    pub max_health: f32,
    /// 流血速率（每秒失血量）
    pub bleed_rate: f32,
    /// 状态标记
    pub status: StatusFlags,
}

impl BodyPartStatus {
    pub fn new(max_health: f32) -> Self {
        Self {
            current_health: max_health,
            max_health,
            bleed_rate: 0.0,
            status: StatusFlags::new(),
        }
    }
    
    /// 受到伤害
    /// 
    /// 返回是否造成部位损坏
    pub fn take_damage(&mut self, damage: f32) -> bool {
        self.current_health = (self.current_health - damage).max(0.0);
        
        // 检查是否损坏
        if self.current_health <= 0.0 && !self.status.is_destroyed() {
            self.status.set(StatusFlags::DESTROYED);
            return true;
        }
        
        // 低于 50% 触发疼痛
        if self.current_health < self.max_health * 0.5 {
            self.status.set(StatusFlags::PAIN);
        }
        
        false
    }
    
    /// 治疗
    pub fn heal(&mut self, amount: f32) {
        if !self.status.is_destroyed() {
            self.current_health = (self.current_health + amount).min(self.max_health);
            
            // 高于 50% 解除疼痛
            if self.current_health >= self.max_health * 0.5 {
                self.status.clear(StatusFlags::PAIN);
            }
        }
    }
    
    /// 应用流血效果
    pub fn apply_bleed(&mut self, rate: f32) {
        self.bleed_rate = rate;
        self.status.set(StatusFlags::BLEEDING);
    }
    
    /// 止血
    pub fn stop_bleeding(&mut self) {
        self.bleed_rate = 0.0;
        self.status.clear(StatusFlags::BLEEDING);
    }
    
    /// 造成骨折
    pub fn fracture(&mut self) {
        self.status.set(StatusFlags::FRACTURED);
        self.status.set(StatusFlags::PAIN);
    }
    
    /// 治疗骨折
    pub fn heal_fracture(&mut self) {
        self.status.clear(StatusFlags::FRACTURED);
    }
    
    /// 获取健康百分比
    pub fn health_percent(&self) -> f32 {
        if self.max_health > 0.0 {
            self.current_health / self.max_health
        } else {
            0.0
        }
    }
}

// ============================================================================
// 完整身体健康组件
// ============================================================================

/// 完整的身体健康系统组件
/// 
/// # ECS 设计
/// 
/// 这是一个"胖组件"，包含所有身体部位的状态。
/// 这种设计的优势：
/// - 缓存局部性：所有部位数据连续存储
/// - 原子更新：伤害计算可以一次性访问所有部位
/// - 序列化友好：便于存档
/// 
/// # 内存布局
/// 
/// ```text
/// [Head][Thorax][Stomach][LArm][RArm][LLeg][RLeg] + 元数据
/// 每个部位 16 字节，总计约 128 字节
/// ```
#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub struct BodyHealth {
    /// 各部位状态（使用数组保证内存连续）
    parts: [BodyPartStatus; 7],
    /// 整体能量值（影响耐力恢复）
    pub energy: f32,
    /// 最大能量值
    pub max_energy: f32,
    /// 水分值（影响能量恢复）
    pub hydration: f32,
    /// 最大水分值
    pub max_hydration: f32,
}

impl Default for BodyHealth {
    fn default() -> Self {
        Self::new()
    }
}

impl BodyHealth {
    /// 创建默认的健康状态
    pub fn new() -> Self {
        Self {
            parts: [
                BodyPartStatus::new(BodyPart::Head.max_health()),
                BodyPartStatus::new(BodyPart::Thorax.max_health()),
                BodyPartStatus::new(BodyPart::Stomach.max_health()),
                BodyPartStatus::new(BodyPart::LeftArm.max_health()),
                BodyPartStatus::new(BodyPart::RightArm.max_health()),
                BodyPartStatus::new(BodyPart::LeftLeg.max_health()),
                BodyPartStatus::new(BodyPart::RightLeg.max_health()),
            ],
            energy: 100.0,
            max_energy: 100.0,
            hydration: 100.0,
            max_hydration: 100.0,
        }
    }
    
    /// 获取部位状态（只读）
    pub fn get(&self, part: BodyPart) -> &BodyPartStatus {
        &self.parts[part as usize]
    }
    
    /// 获取部位状态（可变）
    pub fn get_mut(&mut self, part: BodyPart) -> &mut BodyPartStatus {
        &mut self.parts[part as usize]
    }
    
    /// 计算总生命值
    pub fn total_health(&self) -> f32 {
        self.parts.iter().map(|p| p.current_health).sum()
    }
    
    /// 计算最大总生命值
    pub fn max_total_health(&self) -> f32 {
        self.parts.iter().map(|p| p.max_health).sum()
    }
    
    /// 检查是否存活
    /// 
    /// 头部或胸部损坏 = 死亡
    pub fn is_alive(&self) -> bool {
        !self.get(BodyPart::Head).status.is_destroyed() &&
        !self.get(BodyPart::Thorax).status.is_destroyed()
    }
    
    /// 检查是否能行走
    /// 
    /// 双腿都骨折或损坏时无法正常行走
    pub fn can_walk(&self) -> bool {
        let left_ok = !self.get(BodyPart::LeftLeg).status.is_destroyed() 
            && !self.get(BodyPart::LeftLeg).status.is_fractured();
        let right_ok = !self.get(BodyPart::RightLeg).status.is_destroyed() 
            && !self.get(BodyPart::RightLeg).status.is_fractured();
        left_ok || right_ok
    }
    
    /// 检查是否能冲刺
    /// 
    /// 任一腿损伤都会影响冲刺
    pub fn can_sprint(&self) -> bool {
        let left = self.get(BodyPart::LeftLeg);
        let right = self.get(BodyPart::RightLeg);
        
        !left.status.is_destroyed() && !left.status.is_fractured() &&
        !right.status.is_destroyed() && !right.status.is_fractured() &&
        self.energy > 10.0
    }
    
    /// 计算瞄准稳定性倍率
    /// 
    /// 受手臂状态、疼痛、颤抖影响
    pub fn aim_stability(&self) -> f32 {
        let mut stability: f32 = 1.0;
        
        // 手臂影响
        let left_arm = self.get(BodyPart::LeftArm);
        let right_arm = self.get(BodyPart::RightArm);
        
        if left_arm.status.is_destroyed() { stability *= 0.5; }
        else if left_arm.status.is_fractured() { stability *= 0.7; }
        
        if right_arm.status.is_destroyed() { stability *= 0.4; }
        else if right_arm.status.is_fractured() { stability *= 0.6; }
        
        // 疼痛和颤抖影响
        for part in &self.parts {
            if part.status.has_tremor() { stability *= 0.7; }
            if part.status.has_pain() { stability *= 0.9; }
        }
        
        stability.clamp(0.1, 1.0)
    }
    
    /// 计算移动速度倍率
    pub fn movement_speed_multiplier(&self) -> f32 {
        let mut multiplier: f32 = 1.0;
        
        let left_leg = self.get(BodyPart::LeftLeg);
        let right_leg = self.get(BodyPart::RightLeg);
        
        // 腿部伤害
        if left_leg.status.is_destroyed() {
            multiplier *= 0.3;
        } else if left_leg.status.is_fractured() {
            multiplier *= 0.5;
        } else if left_leg.health_percent() < 0.5 {
            multiplier *= 0.8;
        }
        
        if right_leg.status.is_destroyed() {
            multiplier *= 0.3;
        } else if right_leg.status.is_fractured() {
            multiplier *= 0.5;
        } else if right_leg.health_percent() < 0.5 {
            multiplier *= 0.8;
        }
        
        // 低能量影响
        let energy_ratio = self.energy / self.max_energy;
        if energy_ratio < 0.2 {
            multiplier *= 0.6;
        } else if energy_ratio < 0.5 {
            multiplier *= 0.8;
        }
        
        multiplier.clamp(0.1, 1.0)
    }
    
    /// 处理流血 tick（每帧调用）
    pub fn process_bleeding(&mut self, delta: f32) -> f32 {
        let mut total_bleed_damage = 0.0;
        
        for part in &mut self.parts {
            if part.status.is_bleeding() && part.bleed_rate > 0.0 {
                let damage = part.bleed_rate * delta;
                part.current_health = (part.current_health - damage).max(0.0);
                total_bleed_damage += damage;
            }
        }
        
        total_bleed_damage
    }
    
    /// 处理能量和水分消耗
    pub fn process_metabolism(&mut self, delta: f32, is_sprinting: bool) {
        // 基础消耗
        let mut energy_drain = 0.5 * delta;
        let mut hydration_drain = 0.3 * delta;
        
        // 冲刺额外消耗
        if is_sprinting {
            energy_drain *= 3.0;
            hydration_drain *= 2.0;
        }
        
        // 流血增加消耗
        let bleeding_count = self.parts.iter()
            .filter(|p| p.status.is_bleeding())
            .count() as f32;
        energy_drain *= 1.0 + bleeding_count * 0.2;
        
        self.energy = (self.energy - energy_drain).max(0.0);
        self.hydration = (self.hydration - hydration_drain).max(0.0);
        
        // 低水分影响能量
        if self.hydration < 20.0 {
            self.energy = (self.energy - delta * 0.5).max(0.0);
        }
    }
}

// 支持通过索引访问部位
impl Index<BodyPart> for BodyHealth {
    type Output = BodyPartStatus;
    
    fn index(&self, part: BodyPart) -> &Self::Output {
        &self.parts[part as usize]
    }
}

impl IndexMut<BodyPart> for BodyHealth {
    fn index_mut(&mut self, part: BodyPart) -> &mut Self::Output {
        &mut self.parts[part as usize]
    }
}

// ============================================================================
// 伤害事件
// ============================================================================

/// 伤害事件
/// 
/// 用于解耦伤害来源和伤害处理
#[derive(Event, Debug, Clone)]
pub struct DamageEvent {
    /// 受害者实体
    pub target: Entity,
    /// 受击部位
    pub body_part: BodyPart,
    /// 基础伤害值
    pub base_damage: f32,
    /// 伤害类型
    pub damage_type: DamageType,
    /// 是否造成流血
    pub causes_bleeding: bool,
    /// 流血速率（如果造成流血）
    pub bleed_rate: f32,
    /// 是否可能造成骨折
    pub can_fracture: bool,
    /// 伤害来源（用于击杀统计）
    pub source: Option<Entity>,
}

/// 伤害类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DamageType {
    /// 子弹伤害
    Bullet,
    /// 爆炸伤害
    Explosion,
    /// 跌落伤害
    Fall,
    /// 流血伤害
    Bleeding,
    /// 脱水/饥饿
    Dehydration,
}

impl DamageEvent {
    /// 创建子弹伤害事件
    pub fn bullet(target: Entity, body_part: BodyPart, damage: f32, source: Option<Entity>) -> Self {
        Self {
            target,
            body_part,
            base_damage: damage,
            damage_type: DamageType::Bullet,
            causes_bleeding: true,
            bleed_rate: damage * 0.1, // 伤害的10%作为流血速率
            can_fracture: damage > 30.0,
            source,
        }
    }
    
    /// 创建爆炸伤害事件
    pub fn explosion(target: Entity, body_part: BodyPart, damage: f32) -> Self {
        Self {
            target,
            body_part,
            base_damage: damage,
            damage_type: DamageType::Explosion,
            causes_bleeding: true,
            bleed_rate: damage * 0.15,
            can_fracture: damage > 20.0,
            source: None,
        }
    }
    
    /// 创建跌落伤害事件
    pub fn fall(target: Entity, damage: f32) -> Self {
        // 跌落主要伤害腿部
        Self {
            target,
            body_part: BodyPart::LeftLeg, // 系统会同时处理双腿
            base_damage: damage,
            damage_type: DamageType::Fall,
            causes_bleeding: false,
            bleed_rate: 0.0,
            can_fracture: damage > 15.0,
            source: None,
        }
    }
}

/// 死亡事件
#[derive(Event, Debug, Clone)]
pub struct DeathEvent {
    pub entity: Entity,
    pub killer: Option<Entity>,
    pub fatal_hit: BodyPart,
}

// ============================================================================
// 护甲系统
// ============================================================================

/// 护甲等级
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ArmorClass {
    None = 0,
    Class1 = 1,
    Class2 = 2,
    Class3 = 3,
    Class4 = 4,
    Class5 = 5,
    Class6 = 6,
}

/// 护甲组件
#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub struct Armor {
    /// 护甲等级
    pub class: ArmorClass,
    /// 当前耐久度
    pub durability: f32,
    /// 最大耐久度
    pub max_durability: f32,
    /// 保护的身体部位
    pub protected_parts: Vec<BodyPart>,
    /// 材质类型（影响跳弹概率）
    pub material: ArmorMaterial,
}

/// 护甲材质
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArmorMaterial {
    /// 软甲（布/凯夫拉）
    Soft,
    /// 陶瓷板
    Ceramic,
    /// 钢板
    Steel,
    /// 钛合金
    Titanium,
    /// 复合材料
    Composite,
}

impl Armor {
    /// 计算伤害减免
    /// 
    /// 返回 (实际伤害, 护甲消耗)
    pub fn calculate_damage_reduction(&self, base_damage: f32, bullet_pen: f32) -> (f32, f32) {
        if self.durability <= 0.0 {
            return (base_damage, 0.0);
        }
        
        let armor_value = (self.class as i32) as f32 * 10.0;
        let durability_factor = self.durability / self.max_durability;
        let effective_armor = armor_value * durability_factor;
        
        // 穿透计算
        let penetration_chance = (bullet_pen - effective_armor) / bullet_pen;
        let penetration_chance = penetration_chance.clamp(0.0, 1.0);
        
        // 伤害计算
        let blocked_damage = base_damage * (1.0 - penetration_chance) * 0.8;
        let final_damage = base_damage - blocked_damage;
        
        // 护甲耐久消耗
        let durability_damage = blocked_damage * 0.5;
        
        (final_damage, durability_damage)
    }
    
    /// 检查是否保护某个部位
    pub fn protects(&self, part: BodyPart) -> bool {
        self.protected_parts.contains(&part)
    }
}

// ============================================================================
// 测试
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_body_health_creation() {
        let health = BodyHealth::new();
        assert!(health.is_alive());
        assert_eq!(health.get(BodyPart::Head).current_health, 35.0);
        assert_eq!(health.get(BodyPart::Thorax).current_health, 85.0);
    }
    
    #[test]
    fn test_damage_and_death() {
        let mut health = BodyHealth::new();
        
        // 对头部造成致命伤害
        health.get_mut(BodyPart::Head).take_damage(50.0);
        
        assert!(!health.is_alive());
        assert!(health.get(BodyPart::Head).status.is_destroyed());
    }
    
    #[test]
    fn test_bleeding() {
        let mut health = BodyHealth::new();
        
        health.get_mut(BodyPart::LeftArm).apply_bleed(5.0);
        assert!(health.get(BodyPart::LeftArm).status.is_bleeding());
        
        // 模拟1秒流血
        let damage = health.process_bleeding(1.0);
        assert_eq!(damage, 5.0);
    }
    
    #[test]
    fn test_movement_with_leg_damage() {
        let mut health = BodyHealth::new();
        
        assert!(health.can_sprint());
        
        // 骨折一条腿
        health.get_mut(BodyPart::LeftLeg).fracture();
        
        assert!(health.can_walk()); // 仍可行走
        assert!(!health.can_sprint()); // 无法冲刺
    }
}

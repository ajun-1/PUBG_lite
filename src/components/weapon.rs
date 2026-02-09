//! # 武器系统
//! 
//! 完整的武器数据结构，支持模块化改装
//! 
//! ## 功能特性
//! 
//! - 详细的弹道参数
//! - 模块化配件系统
//! - 弹匣与装填机制
//! - 射击模式切换

use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::time::Duration;

// ============================================================================
// 弹药类型
// ============================================================================

/// 弹药口径
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AmmoType {
    // 手枪弹
    Pistol9x19,         // 9x19mm 帕拉贝鲁姆
    Pistol45ACP,        // .45 ACP
    
    // 冲锋枪弹
    SMG9x19,
    
    // 步枪弹
    Rifle556x45,        // 5.56x45mm NATO
    Rifle762x39,        // 7.62x39mm (AK系列)
    Rifle762x51,        // 7.62x51mm NATO (.308)
    
    // 狙击弹
    Sniper762x54R,      // 7.62x54mmR (莫辛纳甘/SVD)
    Sniper338Lapua,     // .338 Lapua Magnum
    
    // 霰弹
    Shotgun12Gauge,
}

impl AmmoType {
    /// 获取弹药基础穿透力
    pub fn base_penetration(&self) -> f32 {
        match self {
            AmmoType::Pistol9x19 => 15.0,
            AmmoType::Pistol45ACP => 18.0,
            AmmoType::SMG9x19 => 15.0,
            AmmoType::Rifle556x45 => 35.0,
            AmmoType::Rifle762x39 => 40.0,
            AmmoType::Rifle762x51 => 50.0,
            AmmoType::Sniper762x54R => 55.0,
            AmmoType::Sniper338Lapua => 70.0,
            AmmoType::Shotgun12Gauge => 25.0,
        }
    }
    
    /// 获取弹药基础伤害
    pub fn base_damage(&self) -> f32 {
        match self {
            AmmoType::Pistol9x19 => 25.0,
            AmmoType::Pistol45ACP => 35.0,
            AmmoType::SMG9x19 => 25.0,
            AmmoType::Rifle556x45 => 45.0,
            AmmoType::Rifle762x39 => 55.0,
            AmmoType::Rifle762x51 => 65.0,
            AmmoType::Sniper762x54R => 75.0,
            AmmoType::Sniper338Lapua => 95.0,
            AmmoType::Shotgun12Gauge => 20.0, // 每颗弹丸
        }
    }
    
    /// 获取弹丸初速（m/s）
    pub fn muzzle_velocity(&self) -> f32 {
        match self {
            AmmoType::Pistol9x19 => 360.0,
            AmmoType::Pistol45ACP => 260.0,
            AmmoType::SMG9x19 => 400.0,
            AmmoType::Rifle556x45 => 940.0,
            AmmoType::Rifle762x39 => 715.0,
            AmmoType::Rifle762x51 => 850.0,
            AmmoType::Sniper762x54R => 820.0,
            AmmoType::Sniper338Lapua => 900.0,
            AmmoType::Shotgun12Gauge => 400.0,
        }
    }
}

// ============================================================================
// 射击模式
// ============================================================================

/// 射击模式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FireMode {
    /// 半自动（单发）
    SemiAuto,
    /// 全自动
    FullAuto,
    /// 三连发
    Burst3,
    /// 两连发
    Burst2,
    /// 栓动（手动上膛）
    BoltAction,
    /// 泵动（霰弹枪）
    PumpAction,
}

// ============================================================================
// 武器配件槽位
// ============================================================================

/// 配件槽位类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AttachmentSlot {
    Optic,          // 瞄准镜
    Muzzle,         // 枪口
    Grip,           // 握把
    Stock,          // 枪托
    Magazine,       // 弹匣
    Handguard,      // 护木
    TacticalTop,    // 顶部战术导轨
    TacticalSide,   // 侧面战术导轨
}

/// 瞄准镜类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OpticType {
    IronSight,      // 机械瞄具
    RedDot,         // 红点
    Holographic,    // 全息
    ACOG4x,         // 4倍镜
    Scope6x,        // 6倍镜
    Scope8x,        // 8倍镜
    Scope12x,       // 12倍镜
}

/// 配件数据
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Attachment {
    pub id: String,
    pub name: String,
    pub slot: AttachmentSlot,
    /// 后坐力修正（百分比，负数为降低）
    pub recoil_modifier: f32,
    /// 人机工效修正
    pub ergonomics_modifier: f32,
    /// 精度修正（MOA）
    pub accuracy_modifier: f32,
    /// 消音（降低开枪声音传播距离）
    pub sound_reduction: f32,
    /// 倍率（仅瞄准镜）
    pub magnification: f32,
}

impl Attachment {
    /// 创建消音器
    pub fn suppressor(id: &str, name: &str) -> Self {
        Self {
            id: id.to_string(),
            name: name.to_string(),
            slot: AttachmentSlot::Muzzle,
            recoil_modifier: -5.0,
            ergonomics_modifier: -3.0,
            accuracy_modifier: 0.5,
            sound_reduction: 30.0,
            magnification: 1.0,
        }
    }
    
    /// 创建补偿器
    pub fn compensator(id: &str, name: &str) -> Self {
        Self {
            id: id.to_string(),
            name: name.to_string(),
            slot: AttachmentSlot::Muzzle,
            recoil_modifier: -15.0,
            ergonomics_modifier: -2.0,
            accuracy_modifier: 0.0,
            sound_reduction: 0.0,
            magnification: 1.0,
        }
    }
    
    /// 创建瞄准镜
    pub fn optic(id: &str, name: &str, optic_type: OpticType) -> Self {
        let (mag, ergo) = match optic_type {
            OpticType::IronSight => (1.0, 0.0),
            OpticType::RedDot => (1.0, -1.0),
            OpticType::Holographic => (1.0, -2.0),
            OpticType::ACOG4x => (4.0, -5.0),
            OpticType::Scope6x => (6.0, -8.0),
            OpticType::Scope8x => (8.0, -10.0),
            OpticType::Scope12x => (12.0, -15.0),
        };
        
        Self {
            id: id.to_string(),
            name: name.to_string(),
            slot: AttachmentSlot::Optic,
            recoil_modifier: 0.0,
            ergonomics_modifier: ergo,
            accuracy_modifier: -0.5, // 瞄准镜提高精度
            sound_reduction: 0.0,
            magnification: mag,
        }
    }
}

// ============================================================================
// 武器主体
// ============================================================================

/// 武器基础数据
#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub struct WeaponData {
    /// 武器ID
    pub id: String,
    /// 显示名称
    pub name: String,
    /// 使用的弹药类型
    pub ammo_type: AmmoType,
    /// 支持的射击模式
    pub fire_modes: Vec<FireMode>,
    /// 当前射击模式
    pub current_fire_mode: FireMode,
    /// 射速（发/分钟）
    pub fire_rate: f32,
    /// 基础精度（MOA）
    pub base_accuracy: f32,
    /// 基础后坐力
    pub base_recoil: f32,
    /// 水平后坐力
    pub horizontal_recoil: f32,
    /// 人机工效（影响举枪速度、瞄准稳定性）
    pub ergonomics: f32,
    /// 有效射程（米）
    pub effective_range: f32,
}

impl WeaponData {
    /// 创建 AKM 突击步枪
    pub fn akm() -> Self {
        Self {
            id: "weapon_akm".to_string(),
            name: "AKM".to_string(),
            ammo_type: AmmoType::Rifle762x39,
            fire_modes: vec![FireMode::FullAuto, FireMode::SemiAuto],
            current_fire_mode: FireMode::FullAuto,
            fire_rate: 600.0,
            base_accuracy: 3.5,
            base_recoil: 125.0,
            horizontal_recoil: 35.0,
            ergonomics: 40.0,
            effective_range: 350.0,
        }
    }
    
    /// 创建 M4A1 突击步枪
    pub fn m4a1() -> Self {
        Self {
            id: "weapon_m4a1".to_string(),
            name: "M4A1".to_string(),
            ammo_type: AmmoType::Rifle556x45,
            fire_modes: vec![FireMode::FullAuto, FireMode::SemiAuto, FireMode::Burst3],
            current_fire_mode: FireMode::FullAuto,
            fire_rate: 800.0,
            base_accuracy: 2.5,
            base_recoil: 95.0,
            horizontal_recoil: 25.0,
            ergonomics: 55.0,
            effective_range: 400.0,
        }
    }
    
    /// 创建 AWM 狙击步枪
    pub fn awm() -> Self {
        Self {
            id: "weapon_awm".to_string(),
            name: "AWM".to_string(),
            ammo_type: AmmoType::Sniper338Lapua,
            fire_modes: vec![FireMode::BoltAction],
            current_fire_mode: FireMode::BoltAction,
            fire_rate: 30.0,
            base_accuracy: 0.5,
            base_recoil: 180.0,
            horizontal_recoil: 10.0,
            ergonomics: 35.0,
            effective_range: 1000.0,
        }
    }
    
    /// 计算开火间隔
    pub fn fire_interval(&self) -> Duration {
        Duration::from_secs_f32(60.0 / self.fire_rate)
    }
    
    /// 切换射击模式
    pub fn cycle_fire_mode(&mut self) {
        if self.fire_modes.len() <= 1 {
            return;
        }
        
        let current_idx = self.fire_modes
            .iter()
            .position(|&m| m == self.current_fire_mode)
            .unwrap_or(0);
        
        let next_idx = (current_idx + 1) % self.fire_modes.len();
        self.current_fire_mode = self.fire_modes[next_idx];
    }
}

/// 武器状态组件
#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub struct WeaponState {
    /// 膛内弹药（已上膛）
    pub chambered: bool,
    /// 当前弹匣内弹药数
    pub current_ammo: u32,
    /// 弹匣容量
    pub magazine_capacity: u32,
    /// 后备弹药数
    pub reserve_ammo: u32,
    /// 上次开火时间
    #[serde(skip)]
    pub last_fire_time: f64,
    /// 是否正在换弹
    pub is_reloading: bool,
    /// 换弹结束时间
    #[serde(skip)]
    pub reload_end_time: f64,
    /// 是否正在瞄准
    pub is_aiming: bool,
    /// 当前后坐力累积（用于模式显示）
    pub recoil_accumulated: Vec2,
}

impl Default for WeaponState {
    fn default() -> Self {
        Self {
            chambered: true,
            current_ammo: 30,
            magazine_capacity: 30,
            reserve_ammo: 120,
            last_fire_time: 0.0,
            is_reloading: false,
            reload_end_time: 0.0,
            is_aiming: false,
            recoil_accumulated: Vec2::ZERO,
        }
    }
}

impl WeaponState {
    pub fn new(mag_capacity: u32, reserve: u32) -> Self {
        Self {
            magazine_capacity: mag_capacity,
            current_ammo: mag_capacity,
            reserve_ammo: reserve,
            ..Default::default()
        }
    }
    
    /// 检查是否可以开火
    pub fn can_fire(&self, current_time: f64, fire_interval: Duration) -> bool {
        !self.is_reloading 
            && self.chambered
            && self.current_ammo > 0
            && (current_time - self.last_fire_time) >= fire_interval.as_secs_f64()
    }
    
    /// 消耗一发弹药
    pub fn consume_ammo(&mut self) -> bool {
        if self.current_ammo > 0 {
            self.current_ammo -= 1;
            self.chambered = self.current_ammo > 0;
            true
        } else {
            false
        }
    }
    
    /// 开始换弹
    pub fn start_reload(&mut self, current_time: f64, reload_duration: f32) {
        if !self.is_reloading && self.reserve_ammo > 0 && self.current_ammo < self.magazine_capacity {
            self.is_reloading = true;
            self.reload_end_time = current_time + reload_duration as f64;
        }
    }
    
    /// 完成换弹
    pub fn finish_reload(&mut self) {
        if self.is_reloading {
            let needed = self.magazine_capacity - self.current_ammo;
            let available = needed.min(self.reserve_ammo);
            
            self.current_ammo += available;
            self.reserve_ammo -= available;
            self.chambered = self.current_ammo > 0;
            self.is_reloading = false;
        }
    }
    
    /// 检查并完成换弹
    pub fn check_reload_complete(&mut self, current_time: f64) {
        if self.is_reloading && current_time >= self.reload_end_time {
            self.finish_reload();
        }
    }
}

/// 武器配件容器
#[derive(Component, Debug, Clone, Default, Serialize, Deserialize)]
pub struct WeaponAttachments {
    pub attachments: Vec<Attachment>,
}

impl WeaponAttachments {
    pub fn new() -> Self {
        Self { attachments: Vec::new() }
    }
    
    /// 安装配件
    pub fn install(&mut self, attachment: Attachment) -> Option<Attachment> {
        // 检查是否已有同槽位配件
        let existing_idx = self.attachments
            .iter()
            .position(|a| a.slot == attachment.slot);
        
        if let Some(idx) = existing_idx {
            let old = self.attachments.remove(idx);
            self.attachments.push(attachment);
            Some(old)
        } else {
            self.attachments.push(attachment);
            None
        }
    }
    
    /// 卸载配件
    pub fn uninstall(&mut self, slot: AttachmentSlot) -> Option<Attachment> {
        if let Some(idx) = self.attachments.iter().position(|a| a.slot == slot) {
            Some(self.attachments.remove(idx))
        } else {
            None
        }
    }
    
    /// 获取总后坐力修正
    pub fn total_recoil_modifier(&self) -> f32 {
        self.attachments.iter().map(|a| a.recoil_modifier).sum()
    }
    
    /// 获取总人机工效修正
    pub fn total_ergonomics_modifier(&self) -> f32 {
        self.attachments.iter().map(|a| a.ergonomics_modifier).sum()
    }
    
    /// 获取总精度修正
    pub fn total_accuracy_modifier(&self) -> f32 {
        self.attachments.iter().map(|a| a.accuracy_modifier).sum()
    }
    
    /// 获取瞄准镜倍率
    pub fn optic_magnification(&self) -> f32 {
        self.attachments
            .iter()
            .find(|a| a.slot == AttachmentSlot::Optic)
            .map(|a| a.magnification)
            .unwrap_or(1.0)
    }
    
    /// 获取消音程度
    pub fn sound_reduction(&self) -> f32 {
        self.attachments.iter().map(|a| a.sound_reduction).sum()
    }
}

// ============================================================================
// 手持武器组件
// ============================================================================

/// 标记当前手持武器
#[derive(Component, Debug, Clone, Copy)]
pub struct EquippedWeapon;

/// 武器Bundle - 方便创建完整武器实体
#[derive(Bundle)]
pub struct WeaponBundle {
    pub data: WeaponData,
    pub state: WeaponState,
    pub attachments: WeaponAttachments,
}

impl WeaponBundle {
    pub fn akm() -> Self {
        Self {
            data: WeaponData::akm(),
            state: WeaponState::new(30, 120),
            attachments: WeaponAttachments::new(),
        }
    }
    
    pub fn m4a1() -> Self {
        Self {
            data: WeaponData::m4a1(),
            state: WeaponState::new(30, 120),
            attachments: WeaponAttachments::new(),
        }
    }
    
    pub fn awm() -> Self {
        Self {
            data: WeaponData::awm(),
            state: WeaponState::new(5, 20),
            attachments: WeaponAttachments::new(),
        }
    }
}

// ============================================================================
// 测试
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_weapon_fire_interval() {
        let akm = WeaponData::akm();
        let interval = akm.fire_interval();
        // 600 RPM = 10 RPS = 100ms interval
        assert_eq!(interval, Duration::from_millis(100));
    }
    
    #[test]
    fn test_fire_mode_cycle() {
        let mut akm = WeaponData::akm();
        assert_eq!(akm.current_fire_mode, FireMode::FullAuto);
        
        akm.cycle_fire_mode();
        assert_eq!(akm.current_fire_mode, FireMode::SemiAuto);
        
        akm.cycle_fire_mode();
        assert_eq!(akm.current_fire_mode, FireMode::FullAuto);
    }
    
    #[test]
    fn test_weapon_reload() {
        let mut state = WeaponState::new(30, 60);
        
        // 消耗一些弹药
        for _ in 0..10 {
            state.consume_ammo();
        }
        assert_eq!(state.current_ammo, 20);
        
        // 换弹
        state.start_reload(0.0, 2.5);
        assert!(state.is_reloading);
        
        // 强制完成换弹
        state.check_reload_complete(3.0);
        assert!(!state.is_reloading);
        assert_eq!(state.current_ammo, 30);
        assert_eq!(state.reserve_ammo, 50);
    }
    
    #[test]
    fn test_attachment_modifiers() {
        let mut attachments = WeaponAttachments::new();
        
        attachments.install(Attachment::suppressor("sup1", "消音器"));
        attachments.install(Attachment::compensator("comp1", "补偿器")); // 替换消音器
        
        assert_eq!(attachments.attachments.len(), 1);
        assert_eq!(attachments.total_recoil_modifier(), -15.0);
    }
}

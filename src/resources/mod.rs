//! # 游戏资源模块
//! 
//! 全局资源定义

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// 游戏设置
#[derive(Resource, Debug, Clone, Serialize, Deserialize)]
pub struct GameSettings {
    /// 鼠标灵敏度
    pub mouse_sensitivity: f32,
    /// 视野角度（度）
    pub fov: f32,
    /// 主音量
    pub master_volume: f32,
    /// 音效音量
    pub sfx_volume: f32,
    /// 音乐音量
    pub music_volume: f32,
    /// 画质等级
    pub quality_level: QualityLevel,
    /// 抗锯齿
    pub anti_aliasing: AntiAliasing,
    /// 垂直同步
    pub vsync: bool,
}

impl Default for GameSettings {
    fn default() -> Self {
        Self {
            mouse_sensitivity: 1.0,
            fov: 90.0,
            master_volume: 1.0,
            sfx_volume: 1.0,
            music_volume: 0.5,
            quality_level: QualityLevel::High,
            anti_aliasing: AntiAliasing::FXAA,
            vsync: true,
        }
    }
}

/// 画质等级
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum QualityLevel {
    Low,
    Medium,
    High,
    Ultra,
}

/// 抗锯齿类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AntiAliasing {
    None,
    FXAA,
    MSAA2x,
    MSAA4x,
    MSAA8x,
}

/// 游戏统计
#[derive(Resource, Debug, Clone, Default)]
pub struct GameStats {
    /// 击杀数
    pub kills: u32,
    /// 死亡数
    pub deaths: u32,
    /// 发射子弹数
    pub shots_fired: u32,
    /// 命中子弹数
    pub shots_hit: u32,
    /// 造成伤害
    pub damage_dealt: f32,
    /// 受到伤害
    pub damage_taken: f32,
    /// 行走距离（米）
    pub distance_traveled: f32,
    /// 游戏时间（秒）
    pub game_time: f32,
    /// 拾取物品数
    pub items_looted: u32,
}

impl GameStats {
    /// 计算命中率
    pub fn accuracy(&self) -> f32 {
        if self.shots_fired > 0 {
            self.shots_hit as f32 / self.shots_fired as f32
        } else {
            0.0
        }
    }
    
    /// 计算KD比
    pub fn kd_ratio(&self) -> f32 {
        if self.deaths > 0 {
            self.kills as f32 / self.deaths as f32
        } else {
            self.kills as f32
        }
    }
}

/// 游戏时间资源
#[derive(Resource, Debug, Clone, Default)]
pub struct GameTime {
    /// 游戏内经过的时间（可能与实际时间不同，用于暂停等）
    pub elapsed: f32,
    /// 时间缩放
    pub time_scale: f32,
    /// 是否暂停
    pub paused: bool,
}

impl GameTime {
    pub fn new() -> Self {
        Self {
            elapsed: 0.0,
            time_scale: 1.0,
            paused: false,
        }
    }
    
    pub fn update(&mut self, delta: f32) {
        if !self.paused {
            self.elapsed += delta * self.time_scale;
        }
    }
}

/// 存档数据
#[derive(Resource, Debug, Clone, Serialize, Deserialize)]
pub struct SaveData {
    /// 玩家位置
    pub player_position: [f32; 3],
    /// 玩家旋转
    pub player_rotation: [f32; 4],
    /// 玩家健康状态（序列化）
    pub player_health: String,
    /// 玩家背包（序列化）
    pub player_inventory: String,
    /// 游戏统计
    pub stats: GameStatsData,
    /// 存档时间戳
    pub timestamp: u64,
}

/// 可序列化的游戏统计
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GameStatsData {
    pub kills: u32,
    pub deaths: u32,
    pub shots_fired: u32,
    pub shots_hit: u32,
    pub damage_dealt: f32,
    pub damage_taken: f32,
    pub distance_traveled: f32,
    pub game_time: f32,
    pub items_looted: u32,
}

impl From<&GameStats> for GameStatsData {
    fn from(stats: &GameStats) -> Self {
        Self {
            kills: stats.kills,
            deaths: stats.deaths,
            shots_fired: stats.shots_fired,
            shots_hit: stats.shots_hit,
            damage_dealt: stats.damage_dealt,
            damage_taken: stats.damage_taken,
            distance_traveled: stats.distance_traveled,
            game_time: stats.game_time,
            items_looted: stats.items_looted,
        }
    }
}

//! # AI 组件
//! 
//! 敌人 AI 相关的组件定义
//! 
//! ## 架构设计
//! 
//! 使用 Big Brain 行为树库实现战术 AI
//! 
//! ```text
//! ┌────────────────────────────────────────────┐
//! │                  AI Entity                  │
//! ├────────────────────────────────────────────┤
//! │  ┌──────────────┐  ┌──────────────┐       │
//! │  │  Perception  │  │   Memory     │       │
//! │  │   System     │  │   System     │       │
//! │  └──────────────┘  └──────────────┘       │
//! │           ↓                ↓               │
//! │  ┌────────────────────────────────┐       │
//! │  │       Behavior Tree            │       │
//! │  │  (Big Brain Thinker)           │       │
//! │  └────────────────────────────────┘       │
//! │                   ↓                        │
//! │  ┌──────────────────────────────────┐     │
//! │  │         Action Executor          │     │
//! │  │  (Move, Shoot, Take Cover, etc)  │     │
//! │  └──────────────────────────────────┘     │
//! └────────────────────────────────────────────┘
//! ```

use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

// ============================================================================
// AI 标记与基础状态
// ============================================================================

/// AI 标记组件
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct AIAgent;

/// AI 难度等级
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AIDifficulty {
    /// 简单 - 反应慢，准度低
    Easy,
    /// 普通 - 中等表现
    Normal,
    /// 困难 - 反应快，准度高
    Hard,
    /// 精英 - 战术行为更智能
    Elite,
    /// Boss - 最高难度
    Boss,
}

impl Default for AIDifficulty {
    fn default() -> Self {
        Self::Normal
    }
}

impl AIDifficulty {
    /// 获取反应时间（秒）
    pub fn reaction_time(&self) -> f32 {
        match self {
            AIDifficulty::Easy => 0.8,
            AIDifficulty::Normal => 0.5,
            AIDifficulty::Hard => 0.3,
            AIDifficulty::Elite => 0.15,
            AIDifficulty::Boss => 0.1,
        }
    }
    
    /// 获取准度（0-1，越高越准）
    pub fn accuracy(&self) -> f32 {
        match self {
            AIDifficulty::Easy => 0.3,
            AIDifficulty::Normal => 0.5,
            AIDifficulty::Hard => 0.7,
            AIDifficulty::Elite => 0.85,
            AIDifficulty::Boss => 0.95,
        }
    }
    
    /// 获取视野距离
    pub fn sight_range(&self) -> f32 {
        match self {
            AIDifficulty::Easy => 50.0,
            AIDifficulty::Normal => 80.0,
            AIDifficulty::Hard => 120.0,
            AIDifficulty::Elite => 150.0,
            AIDifficulty::Boss => 200.0,
        }
    }
}

/// AI 行为状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum AIBehaviorState {
    /// 待机
    #[default]
    Idle,
    /// 巡逻
    Patrolling,
    /// 警戒（听到可疑声音）
    Alert,
    /// 调查
    Investigating,
    /// 搜索（丢失目标）
    Searching,
    /// 战斗
    Combat,
    /// 寻找掩体
    SeekingCover,
    /// 包抄
    Flanking,
    /// 撤退
    Retreating,
    /// 治疗
    Healing,
}

/// AI 配置组件
#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub struct AIConfig {
    /// 难度等级
    pub difficulty: AIDifficulty,
    /// 视野角度（度）
    pub fov: f32,
    /// 视野距离
    pub sight_range: f32,
    /// 听觉距离
    pub hearing_range: f32,
    /// 攻击距离
    pub attack_range: f32,
    /// 舒适战斗距离
    pub preferred_combat_distance: f32,
    /// 巡逻速度
    pub patrol_speed: f32,
    /// 战斗速度
    pub combat_speed: f32,
    /// 是否会寻找掩体
    pub uses_cover: bool,
    /// 是否会包抄
    pub uses_flanking: bool,
    /// 是否会使用手雷
    pub uses_grenades: bool,
}

impl Default for AIConfig {
    fn default() -> Self {
        let difficulty = AIDifficulty::Normal;
        Self {
            difficulty,
            fov: 120.0,
            sight_range: difficulty.sight_range(),
            hearing_range: 50.0,
            attack_range: 60.0,
            preferred_combat_distance: 20.0,
            patrol_speed: 2.0,
            combat_speed: 4.0,
            uses_cover: true,
            uses_flanking: true,
            uses_grenades: false,
        }
    }
}

impl AIConfig {
    pub fn with_difficulty(difficulty: AIDifficulty) -> Self {
        Self {
            difficulty,
            sight_range: difficulty.sight_range(),
            uses_flanking: matches!(difficulty, AIDifficulty::Elite | AIDifficulty::Boss),
            uses_grenades: matches!(difficulty, AIDifficulty::Elite | AIDifficulty::Boss),
            ..Default::default()
        }
    }
}

// ============================================================================
// 感知系统
// ============================================================================

/// 感知到的目标信息
#[derive(Debug, Clone)]
pub struct PerceivedTarget {
    /// 目标实体
    pub entity: Entity,
    /// 最后已知位置
    pub last_known_position: Vec3,
    /// 最后看到的时间
    pub last_seen_time: f64,
    /// 是否当前可见
    pub is_visible: bool,
    /// 威胁等级（0-1）
    pub threat_level: f32,
    /// 估计距离
    pub distance: f32,
}

/// AI 感知组件
#[derive(Component, Debug, Clone, Default)]
pub struct AIPerception {
    /// 当前感知到的目标
    pub targets: Vec<PerceivedTarget>,
    /// 主要目标（优先攻击）
    pub primary_target: Option<Entity>,
    /// 听到的声音事件队列
    pub heard_sounds: VecDeque<SoundEvent>,
    /// 最后一次感知更新时间
    pub last_update_time: f64,
}

impl AIPerception {
    /// 获取最危险的目标
    pub fn most_dangerous_target(&self) -> Option<&PerceivedTarget> {
        self.targets.iter()
            .filter(|t| t.is_visible)
            .max_by(|a, b| a.threat_level.partial_cmp(&b.threat_level).unwrap())
    }
    
    /// 获取最近的目标
    pub fn nearest_target(&self) -> Option<&PerceivedTarget> {
        self.targets.iter()
            .filter(|t| t.is_visible)
            .min_by(|a, b| a.distance.partial_cmp(&b.distance).unwrap())
    }
    
    /// 清理过时的目标
    pub fn cleanup_stale_targets(&mut self, current_time: f64, stale_threshold: f64) {
        self.targets.retain(|t| {
            current_time - t.last_seen_time < stale_threshold
        });
    }
    
    /// 更新或添加目标
    pub fn update_target(&mut self, target: PerceivedTarget) {
        if let Some(existing) = self.targets.iter_mut().find(|t| t.entity == target.entity) {
            *existing = target;
        } else {
            self.targets.push(target);
        }
    }
    
    /// 检查是否有可见目标
    pub fn has_visible_targets(&self) -> bool {
        self.targets.iter().any(|t| t.is_visible)
    }
    
    /// 获取最近的声音
    pub fn pop_sound(&mut self) -> Option<SoundEvent> {
        self.heard_sounds.pop_front()
    }
}

/// 声音事件
#[derive(Debug, Clone)]
pub struct SoundEvent {
    /// 声音位置
    pub position: Vec3,
    /// 声音类型
    pub sound_type: SoundType,
    /// 声音强度
    pub volume: f32,
    /// 发生时间
    pub time: f64,
    /// 来源实体（如果已知）
    pub source: Option<Entity>,
}

/// 声音类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoundType {
    /// 脚步声
    Footstep,
    /// 奔跑声
    Sprint,
    /// 枪声
    Gunshot,
    /// 换弹声
    Reload,
    /// 门声
    Door,
    /// 爆炸
    Explosion,
    /// 受伤呻吟
    Pain,
}

impl SoundType {
    /// 获取声音传播距离
    pub fn propagation_distance(&self) -> f32 {
        match self {
            SoundType::Footstep => 15.0,
            SoundType::Sprint => 25.0,
            SoundType::Gunshot => 150.0, // 未消音
            SoundType::Reload => 10.0,
            SoundType::Door => 20.0,
            SoundType::Explosion => 200.0,
            SoundType::Pain => 20.0,
        }
    }
    
    /// 获取威胁等级
    pub fn threat_level(&self) -> f32 {
        match self {
            SoundType::Footstep => 0.3,
            SoundType::Sprint => 0.4,
            SoundType::Gunshot => 0.9,
            SoundType::Reload => 0.5,
            SoundType::Door => 0.4,
            SoundType::Explosion => 1.0,
            SoundType::Pain => 0.6,
        }
    }
}

// ============================================================================
// AI 记忆系统
// ============================================================================

/// 记忆条目
#[derive(Debug, Clone)]
pub struct MemoryEntry {
    /// 记忆类型
    pub memory_type: MemoryType,
    /// 相关位置
    pub position: Vec3,
    /// 相关实体
    pub entity: Option<Entity>,
    /// 创建时间
    pub created_at: f64,
    /// 重要性
    pub importance: f32,
}

/// 记忆类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryType {
    /// 敌人位置
    EnemyLocation,
    /// 枪声来源
    GunshotSource,
    /// 掩体位置
    CoverSpot,
    /// 危险区域
    DangerZone,
    /// 物资位置
    LootLocation,
}

/// AI 记忆组件
#[derive(Component, Debug, Clone, Default)]
pub struct AIMemory {
    /// 记忆条目
    pub entries: Vec<MemoryEntry>,
    /// 最大记忆数量
    pub max_entries: usize,
}

impl AIMemory {
    pub fn new(max_entries: usize) -> Self {
        Self {
            entries: Vec::new(),
            max_entries,
        }
    }
    
    /// 添加记忆
    pub fn remember(&mut self, entry: MemoryEntry) {
        // 如果已存在相似记忆，更新它
        let existing = self.entries.iter_mut().find(|e| {
            e.memory_type == entry.memory_type && 
            e.entity == entry.entity &&
            e.position.distance(entry.position) < 5.0
        });
        
        if let Some(e) = existing {
            e.position = entry.position;
            e.created_at = entry.created_at;
            e.importance = entry.importance;
        } else {
            self.entries.push(entry);
            
            // 超出容量时移除最不重要的
            if self.entries.len() > self.max_entries {
                self.entries.sort_by(|a, b| {
                    b.importance.partial_cmp(&a.importance).unwrap()
                });
                self.entries.truncate(self.max_entries);
            }
        }
    }
    
    /// 获取指定类型的记忆
    pub fn get_memories(&self, memory_type: MemoryType) -> Vec<&MemoryEntry> {
        self.entries.iter()
            .filter(|e| e.memory_type == memory_type)
            .collect()
    }
    
    /// 遗忘过时的记忆
    pub fn forget_old(&mut self, current_time: f64, max_age: f64) {
        self.entries.retain(|e| current_time - e.created_at < max_age);
    }
}

// ============================================================================
// 导航与移动
// ============================================================================

/// AI 导航组件
#[derive(Component, Debug, Clone)]
pub struct AINavigation {
    /// 当前路径（航点序列）
    pub path: Vec<Vec3>,
    /// 当前航点索引
    pub current_waypoint: usize,
    /// 目标位置
    pub target_position: Option<Vec3>,
    /// 巡逻航点
    pub patrol_points: Vec<Vec3>,
    /// 当前巡逻点索引
    pub current_patrol_index: usize,
    /// 到达航点的阈值距离
    pub waypoint_threshold: f32,
    /// 是否需要重新计算路径
    pub needs_repath: bool,
}

impl Default for AINavigation {
    fn default() -> Self {
        Self {
            path: Vec::new(),
            current_waypoint: 0,
            target_position: None,
            patrol_points: Vec::new(),
            current_patrol_index: 0,
            waypoint_threshold: 1.0,
            needs_repath: false,
        }
    }
}

impl AINavigation {
    /// 获取下一个航点
    pub fn next_waypoint(&self) -> Option<Vec3> {
        self.path.get(self.current_waypoint).copied()
    }
    
    /// 前进到下一个航点
    pub fn advance_waypoint(&mut self) {
        if self.current_waypoint < self.path.len() {
            self.current_waypoint += 1;
        }
    }
    
    /// 是否到达路径终点
    pub fn reached_destination(&self) -> bool {
        self.current_waypoint >= self.path.len()
    }
    
    /// 设置新路径
    pub fn set_path(&mut self, path: Vec<Vec3>) {
        self.path = path;
        self.current_waypoint = 0;
        self.needs_repath = false;
    }
    
    /// 获取下一个巡逻点
    pub fn next_patrol_point(&mut self) -> Option<Vec3> {
        if self.patrol_points.is_empty() {
            return None;
        }
        
        let point = self.patrol_points[self.current_patrol_index];
        self.current_patrol_index = (self.current_patrol_index + 1) % self.patrol_points.len();
        Some(point)
    }
}

// ============================================================================
// 掩体系统
// ============================================================================

/// 掩体点组件
#[derive(Component, Debug, Clone)]
pub struct CoverPoint {
    /// 位置
    pub position: Vec3,
    /// 掩体朝向（背对掩体的方向）
    pub facing: Vec3,
    /// 掩体类型
    pub cover_type: CoverType,
    /// 是否被占用
    pub occupied: bool,
    /// 占用者
    pub occupant: Option<Entity>,
}

/// 掩体类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoverType {
    /// 低掩体（需要蹲下）
    Low,
    /// 高掩体（站立可用）
    High,
    /// 角落掩体
    Corner,
}

/// AI 当前使用的掩体
#[derive(Component, Debug, Clone, Default)]
pub struct AICover {
    /// 当前使用的掩体点
    pub current_cover: Option<Entity>,
    /// 是否在掩体后
    pub is_in_cover: bool,
    /// 从掩体探出的时间
    pub peek_timer: f32,
    /// 探出方向
    pub peek_direction: f32,
}

// ============================================================================
// 战斗行为
// ============================================================================

/// AI 战斗状态
#[derive(Component, Debug, Clone, Default)]
pub struct AICombat {
    /// 当前目标
    pub current_target: Option<Entity>,
    /// 瞄准位置
    pub aim_position: Option<Vec3>,
    /// 开火冷却时间
    pub fire_cooldown: f32,
    /// 连续射击计数
    pub burst_count: u32,
    /// 连续射击上限
    pub burst_limit: u32,
    /// 射击精度扰动
    pub accuracy_offset: Vec2,
    /// 是否正在射击
    pub is_firing: bool,
    /// 是否需要换弹
    pub needs_reload: bool,
    /// 上次换弹时间
    pub last_reload_time: f64,
}

impl AICombat {
    /// 重置连射
    pub fn reset_burst(&mut self) {
        self.burst_count = 0;
    }
    
    /// 增加连射计数
    pub fn increment_burst(&mut self) -> bool {
        self.burst_count += 1;
        self.burst_count >= self.burst_limit
    }
}

// ============================================================================
// AI Bundle
// ============================================================================

/// AI Agent Bundle
#[derive(Bundle)]
pub struct AIAgentBundle {
    pub marker: AIAgent,
    pub config: AIConfig,
    pub behavior_state: AIBehaviorStateComponent,
    pub perception: AIPerception,
    pub memory: AIMemory,
    pub navigation: AINavigation,
    pub combat: AICombat,
    pub cover: AICover,
}

/// 行为状态包装组件
#[derive(Component, Debug, Clone, Default)]
pub struct AIBehaviorStateComponent {
    pub state: AIBehaviorState,
    pub state_entered_time: f64,
}

impl AIBehaviorStateComponent {
    pub fn transition_to(&mut self, new_state: AIBehaviorState, current_time: f64) {
        self.state = new_state;
        self.state_entered_time = current_time;
    }
    
    pub fn time_in_state(&self, current_time: f64) -> f64 {
        current_time - self.state_entered_time
    }
}

impl Default for AIAgentBundle {
    fn default() -> Self {
        Self {
            marker: AIAgent,
            config: AIConfig::default(),
            behavior_state: AIBehaviorStateComponent::default(),
            perception: AIPerception::default(),
            memory: AIMemory::new(50),
            navigation: AINavigation::default(),
            combat: AICombat::default(),
            cover: AICover::default(),
        }
    }
}

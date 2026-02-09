//! # 世界组件
//! 
//! 世界/地图相关的组件定义

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// 地形块组件
#[derive(Component, Debug, Clone)]
pub struct TerrainChunk {
    /// 块坐标
    pub chunk_coord: IVec2,
    /// 块大小（米）
    pub size: f32,
    /// 分辨率（顶点数）
    pub resolution: u32,
}

/// 可拾取物品标记
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct Pickupable;

/// 物品掉落点
#[derive(Component, Debug, Clone)]
pub struct LootSpawn {
    /// 生成位置
    pub position: Vec3,
    /// 可生成的物品类型
    pub loot_table: LootTable,
    /// 是否已被拾取
    pub looted: bool,
    /// 重生时间（秒，0表示不重生）
    pub respawn_time: f32,
    /// 上次拾取时间
    pub last_looted_time: f64,
}

/// 战利品表
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum LootTable {
    /// 普通物资（食物、绷带等）
    Common,
    /// 医疗物资
    Medical,
    /// 武器
    Weapon,
    /// 弹药
    Ammo,
    /// 护甲
    Armor,
    /// 稀有物资
    Rare,
    /// 军事级物资
    Military,
    /// 混合
    Mixed,
}

/// 建筑物组件
#[derive(Component, Debug, Clone)]
pub struct Building {
    /// 建筑类型
    pub building_type: BuildingType,
    /// 入口位置列表
    pub entrances: Vec<Vec3>,
    /// 是否已被探索
    pub explored: bool,
    /// 内部物资点数量
    pub loot_points: u32,
}

/// 建筑类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BuildingType {
    /// 住宅
    Residential,
    /// 商业建筑
    Commercial,
    /// 工业建筑
    Industrial,
    /// 军事建筑
    Military,
    /// 医院
    Hospital,
    /// 警察局
    PoliceStation,
    /// 仓库
    Warehouse,
    /// 加油站
    GasStation,
}

/// 掩体点标记
#[derive(Component, Debug, Clone)]
pub struct CoverSpot {
    /// 位置
    pub position: Vec3,
    /// 朝向
    pub facing: Vec3,
    /// 掩体高度
    pub height: f32,
    /// 是否被占用
    pub occupied: bool,
}

/// 载具组件
#[derive(Component, Debug, Clone)]
pub struct Vehicle {
    /// 载具类型
    pub vehicle_type: VehicleType,
    /// 当前燃油
    pub fuel: f32,
    /// 最大燃油
    pub max_fuel: f32,
    /// 当前耐久
    pub health: f32,
    /// 最大耐久
    pub max_health: f32,
    /// 座位数
    pub seats: u8,
    /// 当前乘客
    pub passengers: Vec<Entity>,
    /// 最大速度
    pub max_speed: f32,
}

/// 载具类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VehicleType {
    /// 轿车
    Sedan,
    /// 越野车
    SUV,
    /// 摩托车
    Motorcycle,
    /// 船
    Boat,
    /// 卡车
    Truck,
}

/// 门组件
#[derive(Component, Debug, Clone)]
pub struct Door {
    /// 是否打开
    pub is_open: bool,
    /// 开门动画进度（0-1）
    pub open_progress: f32,
    /// 是否锁定
    pub is_locked: bool,
    /// 钥匙ID（如果锁定）
    pub key_id: Option<String>,
    /// 开门轴心
    pub hinge_position: Vec3,
    /// 最大开门角度
    pub max_angle: f32,
}

impl Default for Door {
    fn default() -> Self {
        Self {
            is_open: false,
            open_progress: 0.0,
            is_locked: false,
            key_id: None,
            hinge_position: Vec3::ZERO,
            max_angle: 90.0,
        }
    }
}

/// 安全区组件（用于缩圈机制）
#[derive(Component, Debug, Clone)]
pub struct SafeZone {
    /// 圆心位置
    pub center: Vec2,
    /// 当前半径
    pub current_radius: f32,
    /// 目标半径
    pub target_radius: f32,
    /// 收缩速度
    pub shrink_speed: f32,
    /// 圈外伤害（每秒）
    pub damage_per_second: f32,
}

impl SafeZone {
    pub fn new(center: Vec2, initial_radius: f32) -> Self {
        Self {
            center,
            current_radius: initial_radius,
            target_radius: initial_radius,
            shrink_speed: 5.0,
            damage_per_second: 1.0,
        }
    }
    
    /// 开始收缩到新半径
    pub fn start_shrink(&mut self, new_radius: f32, new_center: Vec2, damage: f32) {
        self.target_radius = new_radius;
        self.center = new_center;
        self.damage_per_second = damage;
    }
    
    /// 更新收缩
    pub fn update(&mut self, delta: f32) {
        if self.current_radius > self.target_radius {
            self.current_radius = (self.current_radius - self.shrink_speed * delta)
                .max(self.target_radius);
        }
    }
    
    /// 检查位置是否在安全区内
    pub fn is_safe(&self, position: Vec2) -> bool {
        position.distance(self.center) <= self.current_radius
    }
    
    /// 计算位置的伤害
    pub fn calculate_damage(&self, position: Vec2, delta: f32) -> f32 {
        if self.is_safe(position) {
            0.0
        } else {
            self.damage_per_second * delta
        }
    }
}

/// 空投组件
#[derive(Component, Debug, Clone)]
pub struct AirDrop {
    /// 下落速度
    pub fall_speed: f32,
    /// 是否已落地
    pub landed: bool,
    /// 包含的物资等级
    pub loot_tier: LootTier,
    /// 烟雾持续时间
    pub smoke_duration: f32,
}

/// 物资等级
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LootTier {
    /// 普通
    Common,
    /// 稀有
    Rare,
    /// 史诗
    Epic,
    /// 传说
    Legendary,
}

/// 天气状态
#[derive(Resource, Debug, Clone)]
pub struct WeatherState {
    /// 当前天气类型
    pub weather_type: WeatherType,
    /// 强度（0-1）
    pub intensity: f32,
    /// 风向
    pub wind_direction: Vec2,
    /// 风速
    pub wind_speed: f32,
    /// 能见度（米）
    pub visibility: f32,
}

impl Default for WeatherState {
    fn default() -> Self {
        Self {
            weather_type: WeatherType::Clear,
            intensity: 0.0,
            wind_direction: Vec2::new(1.0, 0.0),
            wind_speed: 2.0,
            visibility: 1000.0,
        }
    }
}

/// 天气类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WeatherType {
    /// 晴朗
    Clear,
    /// 多云
    Cloudy,
    /// 雨天
    Rain,
    /// 暴风雨
    Storm,
    /// 雾天
    Fog,
}

impl WeatherType {
    /// 获取对应的能见度
    pub fn visibility(&self) -> f32 {
        match self {
            WeatherType::Clear => 1500.0,
            WeatherType::Cloudy => 1200.0,
            WeatherType::Rain => 800.0,
            WeatherType::Storm => 500.0,
            WeatherType::Fog => 200.0,
        }
    }
    
    /// 获取声音传播修正
    pub fn sound_multiplier(&self) -> f32 {
        match self {
            WeatherType::Clear => 1.0,
            WeatherType::Cloudy => 1.0,
            WeatherType::Rain => 0.7,
            WeatherType::Storm => 0.5,
            WeatherType::Fog => 1.1,
        }
    }
}

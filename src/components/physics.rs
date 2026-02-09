//! # 物理组件
//! 
//! 物理相关组件定义，配合 Rapier3D 使用
//! 
//! ## 特性
//! 
//! - 角色控制器 (KCC)
//! - 实体子弹系统
//! - 材质穿透系统

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

// ============================================================================
// 角色控制器
// ============================================================================

/// 运动学角色控制器配置
#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub struct CharacterController {
    /// 基础移动速度
    pub base_speed: f32,
    /// 冲刺速度倍率
    pub sprint_multiplier: f32,
    /// 当前移动速度
    pub current_velocity: Vec3,
    /// 目标移动速度
    pub target_velocity: Vec3,
    /// 加速度
    pub acceleration: f32,
    /// 减速度（急停）
    pub deceleration: f32,
    /// 空中控制系数
    pub air_control: f32,
    /// 跳跃力度
    pub jump_force: f32,
    /// 重力系数
    pub gravity_scale: f32,
    /// 是否接地
    pub grounded: bool,
    /// 地面法线
    pub ground_normal: Vec3,
    /// 最大爬坡角度（度）
    pub max_slope_angle: f32,
    /// 台阶高度
    pub step_height: f32,
}

impl Default for CharacterController {
    fn default() -> Self {
        Self {
            base_speed: 5.0,
            sprint_multiplier: 1.8,
            current_velocity: Vec3::ZERO,
            target_velocity: Vec3::ZERO,
            acceleration: 20.0,
            deceleration: 30.0, // 急停更快
            air_control: 0.3,
            jump_force: 5.0,
            gravity_scale: 1.0,
            grounded: false,
            ground_normal: Vec3::Y,
            max_slope_angle: 45.0,
            step_height: 0.35,
        }
    }
}

impl CharacterController {
    /// 应用移动输入
    pub fn apply_input(&mut self, direction: Vec3, is_sprinting: bool, speed_multiplier: f32) {
        let speed = self.base_speed * speed_multiplier;
        let speed = if is_sprinting { speed * self.sprint_multiplier } else { speed };
        
        self.target_velocity = direction.normalize_or_zero() * speed;
    }
    
    /// 更新速度（惯性系统）
    /// 
    /// 这个函数实现了硬核的惯性启动和急停
    pub fn update_velocity(&mut self, delta: f32) {
        let diff = self.target_velocity - self.current_velocity;
        
        if diff.length_squared() < 0.001 {
            self.current_velocity = self.target_velocity;
            return;
        }
        
        // 根据是加速还是减速选择不同的系数
        let accel = if self.target_velocity.length() > self.current_velocity.length() {
            // 加速 - 惯性启动较慢
            self.acceleration
        } else {
            // 减速 - 急停较快
            self.deceleration
        };
        
        // 空中控制减弱
        let accel = if self.grounded { accel } else { accel * self.air_control };
        
        // 平滑过渡
        let step = accel * delta;
        if diff.length() < step {
            self.current_velocity = self.target_velocity;
        } else {
            self.current_velocity += diff.normalize() * step;
        }
    }
    
    /// 应用跳跃
    pub fn jump(&mut self) -> bool {
        if self.grounded {
            self.current_velocity.y = self.jump_force;
            self.grounded = false;
            true
        } else {
            false
        }
    }
    
    /// 应用重力
    pub fn apply_gravity(&mut self, gravity: f32, delta: f32) {
        if !self.grounded {
            self.current_velocity.y -= gravity * self.gravity_scale * delta;
        }
    }
    
    /// 检查是否可以行走在当前斜坡上
    pub fn can_walk_on_slope(&self, surface_normal: Vec3) -> bool {
        let angle = surface_normal.angle_between(Vec3::Y).to_degrees();
        angle <= self.max_slope_angle
    }
}

/// 侧身探头状态
#[derive(Component, Debug, Clone, Default)]
pub struct LeanState {
    /// 当前侧身量 (-1.0 = 左, 0 = 无, 1.0 = 右)
    pub current: f32,
    /// 目标侧身量
    pub target: f32,
    /// 侧身速度
    pub speed: f32,
    /// 最大侧身角度（度）
    pub max_angle: f32,
    /// 侧身时的位置偏移
    pub offset_distance: f32,
}

impl LeanState {
    pub fn new() -> Self {
        Self {
            current: 0.0,
            target: 0.0,
            speed: 5.0,
            max_angle: 15.0,
            offset_distance: 0.3,
        }
    }
    
    /// 设置目标侧身
    pub fn set_lean(&mut self, direction: i8) {
        self.target = direction as f32;
    }
    
    /// 更新侧身状态
    pub fn update(&mut self, delta: f32) {
        let diff = self.target - self.current;
        let step = self.speed * delta;
        
        if diff.abs() < step {
            self.current = self.target;
        } else {
            self.current += diff.signum() * step;
        }
    }
    
    /// 获取当前侧身角度（弧度）
    pub fn angle_radians(&self) -> f32 {
        self.current * self.max_angle.to_radians()
    }
    
    /// 获取位置偏移
    pub fn position_offset(&self) -> Vec3 {
        Vec3::new(self.current * self.offset_distance, 0.0, 0.0)
    }
}

// ============================================================================
// 实体子弹系统
// ============================================================================

/// 实体子弹组件
#[derive(Component, Debug, Clone)]
pub struct Projectile {
    /// 当前速度向量
    pub velocity: Vec3,
    /// 初始速度（用于计算伤害衰减）
    pub initial_speed: f32,
    /// 基础伤害
    pub base_damage: f32,
    /// 穿透力
    pub penetration: f32,
    /// 弹道系数（影响空气阻力）
    pub ballistic_coefficient: f32,
    /// 质量（kg）
    pub mass: f32,
    /// 直径（mm）
    pub diameter: f32,
    /// 发射者实体
    pub shooter: Option<Entity>,
    /// 已飞行距离
    pub distance_traveled: f32,
    /// 剩余穿透次数
    pub remaining_penetrations: u8,
    /// 生命周期（秒）
    pub lifetime: f32,
    /// 创建时间
    pub spawn_time: f64,
}

impl Projectile {
    /// 创建步枪子弹
    pub fn rifle_bullet(
        velocity: Vec3,
        damage: f32,
        penetration: f32,
        shooter: Option<Entity>,
    ) -> Self {
        Self {
            velocity,
            initial_speed: velocity.length(),
            base_damage: damage,
            penetration,
            ballistic_coefficient: 0.4,
            mass: 0.012, // 12克
            diameter: 7.62,
            shooter,
            distance_traveled: 0.0,
            remaining_penetrations: 2,
            lifetime: 5.0,
            spawn_time: 0.0,
        }
    }
    
    /// 创建手枪子弹
    pub fn pistol_bullet(
        velocity: Vec3,
        damage: f32,
        penetration: f32,
        shooter: Option<Entity>,
    ) -> Self {
        Self {
            velocity,
            initial_speed: velocity.length(),
            base_damage: damage,
            penetration,
            ballistic_coefficient: 0.15,
            mass: 0.008, // 8克
            diameter: 9.0,
            shooter,
            distance_traveled: 0.0,
            remaining_penetrations: 1,
            lifetime: 3.0,
            spawn_time: 0.0,
        }
    }
    
    /// 计算空气阻力减速
    /// 
    /// 使用简化的弹道公式:
    /// F_drag = 0.5 * ρ * v² * C_d * A
    /// 
    /// 其中：
    /// - ρ = 空气密度 (1.225 kg/m³)
    /// - v = 速度
    /// - C_d = 阻力系数
    /// - A = 横截面积
    pub fn calculate_drag_deceleration(&self) -> f32 {
        let air_density = 1.225; // kg/m³
        let speed = self.velocity.length();
        let area = std::f32::consts::PI * (self.diameter * 0.001 / 2.0).powi(2);
        let drag_coefficient = 1.0 / self.ballistic_coefficient;
        
        // F = m * a, 所以 a = F / m
        let drag_force = 0.5 * air_density * speed * speed * drag_coefficient * area;
        drag_force / self.mass
    }
    
    /// 更新子弹物理
    pub fn update_physics(&mut self, delta: f32, gravity: f32) {
        // 应用重力
        self.velocity.y -= gravity * delta;
        
        // 应用空气阻力
        let drag_decel = self.calculate_drag_deceleration();
        let drag_dir = -self.velocity.normalize_or_zero();
        self.velocity += drag_dir * drag_decel * delta;
        
        // 更新飞行距离
        self.distance_traveled += self.velocity.length() * delta;
        
        // 更新生命周期
        self.lifetime -= delta;
    }
    
    /// 计算当前伤害（距离衰减）
    pub fn current_damage(&self) -> f32 {
        let speed_ratio = self.velocity.length() / self.initial_speed;
        // 伤害与速度成正比（动能 = 0.5 * m * v²）
        self.base_damage * speed_ratio * speed_ratio
    }
    
    /// 是否还活着
    pub fn is_alive(&self) -> bool {
        self.lifetime > 0.0 && self.velocity.length() > 50.0 // 速度低于50m/s失效
    }
}

// ============================================================================
// 材质穿透系统
// ============================================================================

/// 材质类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MaterialType {
    /// 空气
    Air,
    /// 木头
    Wood,
    /// 石膏板/薄墙
    Drywall,
    /// 玻璃
    Glass,
    /// 砖块
    Brick,
    /// 混凝土
    Concrete,
    /// 金属薄板
    ThinMetal,
    /// 金属厚板
    ThickMetal,
    /// 装甲钢
    ArmorSteel,
    /// 泥土
    Dirt,
    /// 沙袋
    Sandbag,
    /// 水
    Water,
    /// 人体组织
    Flesh,
}

impl MaterialType {
    /// 获取穿透阻力（越高越难穿透）
    pub fn penetration_resistance(&self) -> f32 {
        match self {
            MaterialType::Air => 0.0,
            MaterialType::Flesh => 5.0,
            MaterialType::Glass => 8.0,
            MaterialType::Drywall => 10.0,
            MaterialType::Wood => 20.0,
            MaterialType::Dirt => 25.0,
            MaterialType::Sandbag => 35.0,
            MaterialType::Water => 40.0,
            MaterialType::Brick => 50.0,
            MaterialType::Concrete => 70.0,
            MaterialType::ThinMetal => 60.0,
            MaterialType::ThickMetal => 100.0,
            MaterialType::ArmorSteel => 150.0,
        }
    }
    
    /// 获取跳弹概率基础值
    pub fn ricochet_base_chance(&self) -> f32 {
        match self {
            MaterialType::Air | MaterialType::Flesh | MaterialType::Water => 0.0,
            MaterialType::Glass | MaterialType::Drywall | MaterialType::Wood => 0.05,
            MaterialType::Dirt | MaterialType::Sandbag => 0.1,
            MaterialType::Brick | MaterialType::Concrete => 0.15,
            MaterialType::ThinMetal => 0.25,
            MaterialType::ThickMetal => 0.35,
            MaterialType::ArmorSteel => 0.45,
        }
    }
    
    /// 获取穿透后伤害保留率
    pub fn damage_retention(&self) -> f32 {
        match self {
            MaterialType::Air => 1.0,
            MaterialType::Flesh => 0.4,
            MaterialType::Glass => 0.9,
            MaterialType::Drywall => 0.85,
            MaterialType::Wood => 0.7,
            MaterialType::Dirt => 0.5,
            MaterialType::Sandbag => 0.4,
            MaterialType::Water => 0.6,
            MaterialType::Brick => 0.5,
            MaterialType::Concrete => 0.4,
            MaterialType::ThinMetal => 0.6,
            MaterialType::ThickMetal => 0.3,
            MaterialType::ArmorSteel => 0.2,
        }
    }
    
    /// 检查是否可以被穿透
    pub fn can_penetrate(&self, bullet_penetration: f32, thickness: f32) -> bool {
        let effective_resistance = self.penetration_resistance() * thickness;
        bullet_penetration > effective_resistance
    }
}

/// 可穿透表面组件
#[derive(Component, Debug, Clone)]
pub struct Penetrable {
    /// 材质类型
    pub material: MaterialType,
    /// 厚度（米）
    pub thickness: f32,
}

impl Penetrable {
    pub fn wood(thickness: f32) -> Self {
        Self {
            material: MaterialType::Wood,
            thickness,
        }
    }
    
    pub fn concrete(thickness: f32) -> Self {
        Self {
            material: MaterialType::Concrete,
            thickness,
        }
    }
    
    pub fn metal(thickness: f32, thick: bool) -> Self {
        Self {
            material: if thick { MaterialType::ThickMetal } else { MaterialType::ThinMetal },
            thickness,
        }
    }
}

/// 穿透计算结果
#[derive(Debug, Clone)]
pub struct PenetrationResult {
    /// 是否穿透成功
    pub penetrated: bool,
    /// 是否跳弹
    pub ricocheted: bool,
    /// 穿透后剩余穿透力
    pub remaining_penetration: f32,
    /// 穿透后剩余伤害
    pub remaining_damage: f32,
    /// 穿透后速度方向（可能偏折）
    pub exit_direction: Vec3,
}

/// 计算穿透
pub fn calculate_penetration(
    projectile: &Projectile,
    surface: &Penetrable,
    impact_angle: f32, // 入射角（与法线的夹角，弧度）
    normal: Vec3,
) -> PenetrationResult {
    let cos_angle = impact_angle.cos();
    
    // 浅角度增加跳弹概率
    let ricochet_chance = surface.material.ricochet_base_chance() * (1.0 / cos_angle.max(0.1));
    let ricocheted = rand::random::<f32>() < ricochet_chance;
    
    if ricocheted {
        // 跳弹 - 计算反射方向
        let velocity_dir = projectile.velocity.normalize();
        let reflect_dir = velocity_dir - 2.0 * velocity_dir.dot(normal) * normal;
        
        return PenetrationResult {
            penetrated: false,
            ricocheted: true,
            remaining_penetration: projectile.penetration * 0.5,
            remaining_damage: projectile.base_damage * 0.3,
            exit_direction: reflect_dir,
        };
    }
    
    // 计算有效厚度（考虑入射角）
    let effective_thickness = surface.thickness / cos_angle.max(0.1);
    
    // 检查是否可以穿透
    if !surface.material.can_penetrate(projectile.penetration, effective_thickness) {
        return PenetrationResult {
            penetrated: false,
            ricocheted: false,
            remaining_penetration: 0.0,
            remaining_damage: 0.0,
            exit_direction: Vec3::ZERO,
        };
    }
    
    // 穿透成功
    let resistance = surface.material.penetration_resistance() * effective_thickness;
    let remaining_pen = (projectile.penetration - resistance).max(0.0);
    let remaining_dmg = projectile.base_damage * surface.material.damage_retention();
    
    // 穿透后可能有轻微偏折
    let deflection = (1.0 - cos_angle) * 0.1;
    let exit_dir = projectile.velocity.normalize();
    // 简化：不做偏折计算
    
    PenetrationResult {
        penetrated: true,
        ricocheted: false,
        remaining_penetration: remaining_pen,
        remaining_damage: remaining_dmg,
        exit_direction: exit_dir,
    }
}

// ============================================================================
// 碰撞组件
// ============================================================================

/// 碰撞层
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CollisionLayer {
    Player = 0,
    Enemy = 1,
    Terrain = 2,
    Props = 3,
    Projectile = 4,
    Trigger = 5,
}

impl CollisionLayer {
    /// 获取碰撞组
    pub fn group(&self) -> u32 {
        1 << (*self as u32)
    }
    
    /// 获取默认的碰撞过滤器
    pub fn default_filter(&self) -> u32 {
        match self {
            CollisionLayer::Player => {
                Self::Terrain.group() | Self::Props.group() | Self::Enemy.group()
            }
            CollisionLayer::Enemy => {
                Self::Terrain.group() | Self::Props.group() | Self::Player.group()
            }
            CollisionLayer::Projectile => {
                Self::Terrain.group() | Self::Props.group() | 
                Self::Player.group() | Self::Enemy.group()
            }
            CollisionLayer::Terrain | CollisionLayer::Props => u32::MAX,
            CollisionLayer::Trigger => {
                Self::Player.group() | Self::Enemy.group()
            }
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
    fn test_character_controller_velocity() {
        let mut cc = CharacterController::default();
        cc.grounded = true;
        
        // 设置目标速度
        cc.apply_input(Vec3::new(1.0, 0.0, 0.0), false, 1.0);
        
        // 模拟更新
        for _ in 0..100 {
            cc.update_velocity(0.016);
        }
        
        // 应该接近目标速度
        assert!((cc.current_velocity.x - 5.0).abs() < 0.1);
    }
    
    #[test]
    fn test_lean_state() {
        let mut lean = LeanState::new();
        
        lean.set_lean(1);
        assert_eq!(lean.target, 1.0);
        
        // 更新
        for _ in 0..100 {
            lean.update(0.016);
        }
        
        assert!((lean.current - 1.0).abs() < 0.01);
    }
    
    #[test]
    fn test_projectile_physics() {
        let mut bullet = Projectile::rifle_bullet(
            Vec3::new(0.0, 0.0, -800.0),
            55.0,
            40.0,
            None,
        );
        
        // 模拟1秒
        for _ in 0..60 {
            bullet.update_physics(1.0 / 60.0, 9.8);
        }
        
        // 速度应该下降（重力+阻力）
        assert!(bullet.velocity.length() < 800.0);
        assert!(bullet.velocity.y < 0.0); // 受重力影响
    }
    
    #[test]
    fn test_penetration() {
        let bullet = Projectile::rifle_bullet(
            Vec3::new(0.0, 0.0, -800.0),
            55.0,
            40.0, // 穿透力40
            None,
        );
        
        // 薄木板应该可以穿透
        let wood = Penetrable::wood(0.02); // 2cm木板
        assert!(wood.material.can_penetrate(40.0, 0.02));
        
        // 厚混凝土应该无法穿透
        let concrete = Penetrable::concrete(0.3); // 30cm混凝土
        assert!(!concrete.material.can_penetrate(40.0, 0.3));
    }
}

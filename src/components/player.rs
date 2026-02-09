//! # 玩家组件
//! 
//! 玩家相关的组件定义

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// 玩家标记组件
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct Player;

/// 玩家输入状态
#[derive(Component, Debug, Clone, Default)]
pub struct PlayerInput {
    /// 移动方向（已归一化）
    pub move_direction: Vec3,
    /// 视角旋转 (pitch, yaw)
    pub look_delta: Vec2,
    /// 是否按住冲刺键
    pub sprint: bool,
    /// 是否按住蹲下键
    pub crouch: bool,
    /// 是否按住趴下键
    pub prone: bool,
    /// 是否按住跳跃键
    pub jump: bool,
    /// 是否按住瞄准键
    pub aim: bool,
    /// 是否按住开火键
    pub fire: bool,
    /// 是否按下换弹键
    pub reload: bool,
    /// 侧身方向 (-1 = 左, 0 = 无, 1 = 右)
    pub lean: i8,
    /// 是否按下互动键
    pub interact: bool,
}

/// 玩家姿态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum PlayerStance {
    #[default]
    Standing,
    Crouching,
    Prone,
}

impl PlayerStance {
    /// 获取该姿态的移动速度倍率
    pub fn speed_multiplier(&self) -> f32 {
        match self {
            PlayerStance::Standing => 1.0,
            PlayerStance::Crouching => 0.5,
            PlayerStance::Prone => 0.2,
        }
    }
    
    /// 获取该姿态的碰撞体高度
    pub fn collider_height(&self) -> f32 {
        match self {
            PlayerStance::Standing => 1.8,
            PlayerStance::Crouching => 1.0,
            PlayerStance::Prone => 0.4,
        }
    }
    
    /// 获取该姿态的瞄准稳定性加成
    pub fn aim_stability_bonus(&self) -> f32 {
        match self {
            PlayerStance::Standing => 1.0,
            PlayerStance::Crouching => 1.3,
            PlayerStance::Prone => 1.6,
        }
    }
}

/// 玩家状态组件
#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub struct PlayerState {
    /// 当前姿态
    pub stance: PlayerStance,
    /// 侧身状态 (-1.0 到 1.0, 0 = 无侧身)
    pub lean_amount: f32,
    /// 目标侧身量
    pub target_lean: f32,
    /// 当前移动速度
    pub current_speed: f32,
    /// 是否在奔跑
    pub is_sprinting: bool,
    /// 是否在空中
    pub is_airborne: bool,
    /// 呼吸稳定度（用于狙击镜稳定）
    pub breath_stability: f32,
    /// 是否屏息瞄准
    pub holding_breath: bool,
}

impl Default for PlayerState {
    fn default() -> Self {
        Self {
            stance: PlayerStance::Standing,
            lean_amount: 0.0,
            target_lean: 0.0,
            current_speed: 0.0,
            is_sprinting: false,
            is_airborne: false,
            breath_stability: 1.0,
            holding_breath: false,
        }
    }
}

impl PlayerState {
    /// 更新侧身状态
    pub fn update_lean(&mut self, delta: f32, lean_speed: f32) {
        let diff = self.target_lean - self.lean_amount;
        let step = lean_speed * delta;
        
        if diff.abs() < step {
            self.lean_amount = self.target_lean;
        } else {
            self.lean_amount += diff.signum() * step;
        }
    }
    
    /// 设置目标侧身
    pub fn set_lean(&mut self, direction: i8) {
        self.target_lean = match direction {
            -1 => -1.0,
            1 => 1.0,
            _ => 0.0,
        };
    }
}

/// 相机控制组件
#[derive(Component, Debug, Clone)]
pub struct CameraController {
    /// 俯仰角（弧度）
    pub pitch: f32,
    /// 偏航角（弧度）
    pub yaw: f32,
    /// 灵敏度
    pub sensitivity: f32,
    /// 最大俯仰角
    pub max_pitch: f32,
    /// 最小俯仰角
    pub min_pitch: f32,
}

impl Default for CameraController {
    fn default() -> Self {
        Self {
            pitch: 0.0,
            yaw: 0.0,
            sensitivity: 0.002,
            max_pitch: std::f32::consts::FRAC_PI_2 - 0.1,
            min_pitch: -(std::f32::consts::FRAC_PI_2 - 0.1),
        }
    }
}

impl CameraController {
    /// 应用视角旋转
    pub fn apply_rotation(&mut self, delta: Vec2) {
        self.yaw -= delta.x * self.sensitivity;
        self.pitch -= delta.y * self.sensitivity;
        self.pitch = self.pitch.clamp(self.min_pitch, self.max_pitch);
    }
    
    /// 获取旋转四元数
    pub fn rotation(&self) -> Quat {
        Quat::from_euler(EulerRot::YXZ, self.yaw, self.pitch, 0.0)
    }
    
    /// 获取前方向量
    pub fn forward(&self) -> Vec3 {
        self.rotation() * Vec3::NEG_Z
    }
    
    /// 获取右方向量
    pub fn right(&self) -> Vec3 {
        self.rotation() * Vec3::X
    }
}

/// 玩家 Bundle
#[derive(Bundle)]
pub struct PlayerBundle {
    pub marker: Player,
    pub input: PlayerInput,
    pub state: PlayerState,
}

impl Default for PlayerBundle {
    fn default() -> Self {
        Self {
            marker: Player,
            input: PlayerInput::default(),
            state: PlayerState::default(),
        }
    }
}

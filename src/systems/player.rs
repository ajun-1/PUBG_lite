//! # 玩家系统
//! 
//! 处理玩家输入、移动、状态更新

use bevy::prelude::*;
use bevy::input::mouse::MouseMotion;
use bevy::window::{CursorGrabMode, PrimaryWindow};
use crate::components::player::*;
use crate::components::physics::*;
use crate::GameState;

/// 处理键盘输入
pub fn handle_keyboard_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut query: Query<(&mut PlayerInput, &CameraController), With<Player>>,
) {
    for (mut input, camera) in query.iter_mut() {
        // 重置输入
        input.move_direction = Vec3::ZERO;
        
        // 计算移动方向（相对于相机朝向）
        let forward = Vec3::new(camera.forward().x, 0.0, camera.forward().z).normalize_or_zero();
        let right = Vec3::new(camera.right().x, 0.0, camera.right().z).normalize_or_zero();
        
        // WASD 移动
        if keyboard.pressed(KeyCode::KeyW) {
            input.move_direction += forward;
        }
        if keyboard.pressed(KeyCode::KeyS) {
            input.move_direction -= forward;
        }
        if keyboard.pressed(KeyCode::KeyA) {
            input.move_direction -= right;
        }
        if keyboard.pressed(KeyCode::KeyD) {
            input.move_direction += right;
        }
        
        // 归一化移动方向
        input.move_direction = input.move_direction.normalize_or_zero();
        
        // 其他输入
        input.sprint = keyboard.pressed(KeyCode::ShiftLeft);
        input.crouch = keyboard.pressed(KeyCode::ControlLeft);
        input.prone = keyboard.pressed(KeyCode::KeyZ);
        input.jump = keyboard.just_pressed(KeyCode::Space);
        input.reload = keyboard.just_pressed(KeyCode::KeyR);
        input.interact = keyboard.just_pressed(KeyCode::KeyF);
        
        // 侧身控制 (Q/E)
        input.lean = 0;
        if keyboard.pressed(KeyCode::KeyQ) {
            input.lean = -1;
        } else if keyboard.pressed(KeyCode::KeyE) {
            input.lean = 1;
        }
    }
}

/// 处理鼠标输入
pub fn handle_mouse_input(
    mut mouse_motion: EventReader<MouseMotion>,
    mouse_button: Res<ButtonInput<MouseButton>>,
    mut query: Query<(&mut PlayerInput, &mut CameraController), With<Player>>,
) {
    // 累计鼠标移动
    let mut delta = Vec2::ZERO;
    for event in mouse_motion.read() {
        delta += event.delta;
    }
    
    for (mut input, mut camera) in query.iter_mut() {
        // 应用鼠标视角旋转
        camera.apply_rotation(delta);
        input.look_delta = delta;
        
        // 鼠标按键
        input.fire = mouse_button.pressed(MouseButton::Left);
        input.aim = mouse_button.pressed(MouseButton::Right);
    }
}

/// 锁定鼠标光标
pub fn grab_cursor(
    mut window_query: Query<&mut Window, With<PrimaryWindow>>,
    keyboard: Res<ButtonInput<KeyCode>>,
    game_state: Res<State<GameState>>,
) {
    let Ok(mut window) = window_query.get_single_mut() else {
        return;
    };
    
    // 游戏中锁定光标
    if *game_state.get() == GameState::Playing {
        window.cursor_options.grab_mode = CursorGrabMode::Locked;
        window.cursor_options.visible = false;
    } else {
        window.cursor_options.grab_mode = CursorGrabMode::None;
        window.cursor_options.visible = true;
    }
    
    // ESC 键切换
    if keyboard.just_pressed(KeyCode::Escape) {
        match window.cursor_options.grab_mode {
            CursorGrabMode::None => {
                window.cursor_options.grab_mode = CursorGrabMode::Locked;
                window.cursor_options.visible = false;
            }
            _ => {
                window.cursor_options.grab_mode = CursorGrabMode::None;
                window.cursor_options.visible = true;
            }
        }
    }
}

/// 更新玩家姿态
pub fn update_player_stance(
    mut query: Query<(&PlayerInput, &mut PlayerState), With<Player>>,
) {
    for (input, mut state) in query.iter_mut() {
        // 姿态切换优先级：趴下 > 蹲下 > 站立
        if input.prone {
            state.stance = PlayerStance::Prone;
        } else if input.crouch {
            state.stance = PlayerStance::Crouching;
        } else {
            state.stance = PlayerStance::Standing;
        }
        
        // 更新侧身状态
        state.set_lean(input.lean);
    }
}

/// 应用玩家移动（使用角色控制器）
pub fn apply_player_movement(
    mut query: Query<
        (&PlayerInput, &PlayerState, &mut CharacterController, &mut Transform),
        With<Player>
    >,
    time: Res<Time>,
    _health_query: Query<&crate::components::health::BodyHealth>,
) {
    let delta = time.delta_secs();
    
    for (input, state, mut controller, mut transform) in query.iter_mut() {
        // 获取健康状态的移动修正（简化处理）
        let health_multiplier = 1.0_f32;
        
        // 计算总速度倍率
        let speed_multiplier = state.stance.speed_multiplier() * health_multiplier;
        
        // 冲刺检查（站立且有方向输入）
        let can_sprint = state.stance == PlayerStance::Standing && 
                         input.move_direction.length_squared() > 0.1;
        
        // 应用输入到控制器
        controller.apply_input(
            input.move_direction,
            input.sprint && can_sprint,
            speed_multiplier,
        );
        
        // 更新速度
        controller.update_velocity(delta);
        
        // 应用重力
        controller.apply_gravity(9.8, delta);
        
        // 跳跃
        if input.jump {
            controller.jump();
        }
        
        // 应用位移
        transform.translation += controller.current_velocity * delta;
    }
}

/// 更新玩家侧身状态
pub fn update_player_lean(
    mut query: Query<(&PlayerState, &mut LeanState, &mut Transform), With<Player>>,
    time: Res<Time>,
) {
    let delta = time.delta_secs();
    
    for (state, mut lean, mut transform) in query.iter_mut() {
        // 更新侧身状态
        lean.set_lean((state.target_lean as i8).clamp(-1, 1));
        lean.update(delta);
        
        // 应用侧身旋转（绕前后轴）
        let lean_rotation = Quat::from_rotation_z(lean.angle_radians());
        // 注意：实际应用需要更复杂的相机处理
        let _ = lean_rotation;
    }
}

/// 更新相机位置
pub fn update_camera(
    player_query: Query<(&Transform, &CameraController, &LeanState, &PlayerState), With<Player>>,
    mut camera_query: Query<&mut Transform, (With<Camera3d>, Without<Player>)>,
) {
    let Ok((player_transform, camera_controller, lean, state)) = player_query.get_single() else {
        return;
    };
    
    let Ok(mut camera_transform) = camera_query.get_single_mut() else {
        return;
    };
    
    // 计算相机位置
    let mut eye_offset = Vec3::new(0.0, 1.6, 0.0); // 眼睛高度
    
    // 根据姿态调整高度
    eye_offset.y = match state.stance {
        PlayerStance::Standing => 1.6,
        PlayerStance::Crouching => 1.0,
        PlayerStance::Prone => 0.3,
    };
    
    // 应用侧身偏移
    let lean_offset = camera_controller.rotation() * lean.position_offset();
    
    camera_transform.translation = player_transform.translation + eye_offset + lean_offset;
    
    // 应用侧身旋转
    let lean_rotation = Quat::from_rotation_z(lean.angle_radians());
    camera_transform.rotation = camera_controller.rotation() * lean_rotation;
}

/// 玩家系统插件
pub struct PlayerSystemPlugin;

impl Plugin for PlayerSystemPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                grab_cursor,
                handle_keyboard_input,
                handle_mouse_input,
                update_player_stance,
                update_player_lean,
                apply_player_movement,
                update_camera,
            )
            .chain()
            .run_if(in_state(GameState::Playing))
        );
    }
}

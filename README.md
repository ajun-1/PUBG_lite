# PUBG Lite - 硬核战术射击游戏

基于 **Rust + Bevy 引擎 + Rapier3D 物理引擎** 的单机 PVE 战术射击游戏。

## 🎮 游戏特性

### 硬核身体健康系统
- **7个独立部位**：头部、胸部、腹部、双臂、双腿
- **真实状态效果**：流血、骨折、损坏（黑部位）、疼痛
- **动态能力影响**：腿伤影响移动、手臂伤影响瞄准

### 网格化背包系统
- 类似《暗区突围》的物品占格系统
- 支持物品旋转
- 多容器管理（背包、战术背心、口袋）

### 战术 AI 系统
- 多层感知（视觉、听觉）
- 行为状态机（巡逻、警戒、战斗、包抄、撤退）
- 可配置难度等级

### 拟真物理
- 角色控制器带惯性启动/急停
- Q/E 侧身探头
- 实体子弹弹道（重力、空气阻力）
- 材质穿透系统

### 程序化世界生成
- Perlin 噪声高度图地形
- GPU Instancing 树木生成
- 随机建筑放置

## 🛠️ 技术栈

- **语言**: Rust 2021 Edition
- **游戏引擎**: Bevy 0.15+
- **物理引擎**: bevy_rapier3d 0.28
- **AI 库**: big-brain 0.21
- **噪声生成**: noise 0.9

## 📁 项目结构

```
src/
├── main.rs              # 程序入口
├── components/          # ECS 组件定义
│   ├── health.rs        # 身体健康系统
│   ├── inventory.rs     # 背包系统
│   ├── weapon.rs        # 武器系统
│   ├── player.rs        # 玩家组件
│   ├── ai.rs            # AI 组件
│   ├── physics.rs       # 物理组件
│   └── world.rs         # 世界组件
├── systems/             # ECS 系统实现
│   ├── health.rs        # 伤害处理
│   ├── player.rs        # 玩家控制
│   ├── ai.rs            # AI 行为
│   ├── weapon.rs        # 武器系统
│   ├── physics.rs       # 物理更新
│   └── world.rs         # 世界生成
├── plugins/             # Bevy 插件
│   ├── game.rs          # 游戏核心
│   ├── player.rs        # 玩家插件
│   ├── ai.rs            # AI 插件
│   ├── weapon.rs        # 武器插件
│   └── world.rs         # 世界插件
└── resources/           # 全局资源
    └── mod.rs           # 游戏设置、统计
```

## 🚀 快速开始

### 前置要求

1. 安装 Rust: https://rustup.rs/
2. 确保 Rust 版本 >= 1.75

### 运行游戏

```bash
# 开发模式（带动态链接，编译更快）
cargo run --features dev

# 发布模式（最佳性能）
cargo run --release
```

### VS Code 开发

1. 安装推荐插件：
   - rust-analyzer
   - CodeLLDB（调试）
   - glTF Tools（模型预览）

2. 使用 `Ctrl+Shift+B` 运行构建任务

## 🎮 游戏控制

| 按键 | 功能 |
|------|------|
| WASD | 移动 |
| 鼠标 | 视角控制 |
| Shift | 冲刺 |
| Ctrl | 蹲下 |
| Z | 趴下 |
| Space | 跳跃 |
| 鼠标左键 | 射击 |
| 鼠标右键 | 瞄准 |
| R | 换弹 |
| B | 切换射击模式 |
| Q/E | 侧身探头 |
| F | 互动 |
| ESC | 暂停/菜单 |

## 📊 ECS 数据流

```mermaid
graph TD
    A[玩家输入] --> B[PlayerInput 组件]
    B --> C[移动系统]
    B --> D[射击系统]
    
    D --> E[生成 Projectile]
    E --> F[物理更新]
    F --> G[碰撞检测]
    G --> H{击中目标?}
    
    H -->|是| I[穿透计算]
    I --> J[DamageEvent]
    J --> K[伤害处理]
    K --> L[更新 BodyHealth]
    L --> M{致命?}
    M -->|是| N[DeathEvent]
    M -->|否| O[状态更新]
    
    P[AI 感知] --> Q[行为决策]
    Q --> R[移动/射击]
```

## 🔧 配置说明

### 地形生成配置
```rust
TerrainConfig {
    size: 500.0,        // 地形尺寸（米）
    resolution: 128,    // 高度图分辨率
    max_height: 50.0,   // 最大高度
}
```

### 植被配置
```rust
VegetationConfig {
    tree_count: 5000,   // 树木数量
    min_spacing: 3.0,   // 最小间距
}
```

### AI 难度
- Easy: 反应慢，准度低
- Normal: 中等表现
- Hard: 反应快，准度高
- Elite: 使用战术行为

## 📝 开发笔记

### 性能优化策略

1. **缓存局部性**: 使用紧凑的数据结构
   - `BodyHealth` 将所有部位存储在连续数组中
   - `StatusFlags` 使用位掩码减少内存占用

2. **分帧更新**: AI 感知系统不是每帧都更新所有 AI

3. **空间分区**: 物理引擎使用空间分区加速碰撞检测

4. **GPU Instancing**: 树木等重复物体使用实例化渲染

### 扩展建议

- 添加更多武器类型
- 实现物品拾取系统
- 添加音效系统
- 实现存档/读档
- 添加更多 AI 行为

## 📜 许可证

MIT License

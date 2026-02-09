# PUBG Lite Assets

This directory contains game assets organized by type.

## Directory Structure

```
assets/
├── config/           # Game configuration files (JSON)
│   ├── weapons.json  # Weapon stats and attachments
│   ├── ai.json       # AI behavior settings
│   ├── player.json   # Player settings
│   └── world.json    # World generation settings
├── models/           # 3D models (glTF/GLB format)
│   ├── weapons/      # Weapon models
│   ├── characters/   # Player and enemy models
│   └── environment/  # Props, buildings, trees
├── textures/         # Texture files (PNG)
│   ├── terrain/      # Heightmaps and terrain textures
│   └── characters/   # Character textures
├── audio/            # Sound files
│   ├── sfx/          # Sound effects (gunshots, footsteps, etc.)
│   └── music/        # Background music
└── fonts/            # Font files for UI
```

## Asset Requirements

### Models
- Format: glTF 2.0 (.gltf or .glb)
- Coordinate system: Y-up, right-handed
- Scale: 1 unit = 1 meter

### Textures
- Format: PNG
- Heightmaps: 16-bit grayscale
- Normal maps: OpenGL format (Y+)
- PBR textures: Metallic-Roughness workflow

### Audio
- Format: OGG Vorbis (recommended) or WAV
- Sample rate: 44100 Hz
- Channels: Mono for 3D sounds, Stereo for music

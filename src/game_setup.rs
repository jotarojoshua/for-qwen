use bevy::prelude::*;
use crate::sprite_render::{spawn_animated_sprite, AnimatedSpriteConfig, FacingDirection, RotatesWithDirection};

pub struct GameSetupPlugin;

impl Plugin for GameSetupPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_entities);
    }
}

fn setup_entities(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut texture_atlas_layouts: ResMut<Assets<TextureAtlasLayout>>
) {
    // Example of spawning a player character
    let player_entity = spawn_animated_sprite(
        &mut commands,
        &asset_server,
        &mut texture_atlas_layouts,
        AnimatedSpriteConfig {
            texture_path: "player_character.png",
            tile_width: 192,
            tile_height: 192,
            columns: 8,
            rows: 1,
            padding: None,
            offset: None,
            animation_start_index: 1,
            animation_end_index: 6,
            animation_speed: 0.1,
            transform: Transform::from_scale(Vec3::splat(6.0)),
            custom_components: Some(Box::new((
                crate::entities_definition::Movable, 
                crate::entities_definition::Player,
                FacingDirection { direction: Vec2::ZERO },
                RotatesWithDirection
            ))),
        }
    );

    // Example of spawning an enemy character
    let enemy_entity = spawn_animated_sprite(
        &mut commands,
        &asset_server,
        &mut texture_atlas_layouts,
        AnimatedSpriteConfig {
            texture_path: "enemy_character.png",
            tile_width: 128,
            tile_height: 128,
            columns: 4,
            rows: 1,
            padding: None,
            offset: None,
            animation_start_index: 0,
            animation_end_index: 3,
            animation_speed: 0.15,
            transform: Transform::from_xyz(200.0, 0.0, 0.0).with_scale(Vec3::splat(4.0)),
            custom_components: Some(Box::new((
                crate::entities_definition::Movable,
                FacingDirection { direction: Vec2::X }, // Initially facing right
                RotatesWithDirection
            ))),
        }
    );

    // Example of spawning a simple animated effect
    let effect_entity = spawn_animated_sprite(
        &mut commands,
        &asset_server,
        &mut texture_atlas_layouts,
        AnimatedSpriteConfig {
            texture_path: "particle_effect.png",
            tile_width: 64,
            tile_height: 64,
            columns: 6,
            rows: 1,
            padding: None,
            offset: None,
            animation_start_index: 0,
            animation_end_index: 5,
            animation_speed: 0.05,
            transform: Transform::from_xyz(-150.0, 100.0, 0.0).with_scale(Vec3::splat(2.0)),
            custom_components: Some(Box::new(())), // No extra components needed
        }
    );
}
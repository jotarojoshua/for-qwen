use std::f32::consts::PI;

use bevy::prelude::*;

pub struct SpriteRenderPlugin;

impl Plugin for SpriteRenderPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (animate_sprite, rotate_sprite));
        app.add_systems(Startup, setup_camera);
    }
}

#[derive(Component)]
pub struct AnimationIndices {
    pub first: usize,
    pub last: usize,
}

/// Component for entities that should face a certain direction
#[derive(Component)]
pub struct FacingDirection {
    pub direction: Vec2,
}

/// Component to enable sprite rotation based on facing direction
#[derive(Component)]
pub struct RotatesWithDirection;

pub fn rotate_sprite(
    mut query: Query<(&FacingDirection, &mut Transform), With<RotatesWithDirection>>,
) {
    for (facing_direction, mut transform) in &mut query {
        let direction = facing_direction.direction;
        
        // Only rotate if there's horizontal movement/facing
        if direction.x > 0.0 {
            // Facing Right
            transform.rotation = Quat::from_rotation_y(0.0);
        } else if direction.x < 0.0 {
            // Facing Left (180 degrees)
            transform.rotation = Quat::from_rotation_y(std::f32::consts::PI);
        }
    }
}

#[derive(Component, Deref, DerefMut)]
pub struct AnimationTimer(Timer);

fn animate_sprite(
    time: Res<Time>,
    mut query: Query<(&AnimationIndices, &mut AnimationTimer, &mut Sprite)>,
) {
    for (indices, mut timer, mut sprite) in &mut query {
        timer.tick(time.delta());

        if timer.just_finished()
            && let Some(atlas) = &mut sprite.texture_atlas
        {
            atlas.index = if atlas.index == indices.last {
                indices.first
            } else {
                atlas.index + 1
            };
        }
    }
}

// Generic function to spawn animated sprites
pub fn spawn_animated_sprite(
    commands: &mut Commands,
    asset_server: &Res<AssetServer>,
    texture_atlas_layouts: &mut ResMut<Assets<TextureAtlasLayout>>,
    sprite_config: AnimatedSpriteConfig,
) -> Entity {
    let texture = asset_server.load(sprite_config.texture_path);
    let layout = TextureAtlasLayout::from_grid(
        UVec2::new(sprite_config.tile_width, sprite_config.tile_height),
        sprite_config.columns,
        sprite_config.rows,
        sprite_config.padding,
        sprite_config.offset,
    );
    let texture_atlas_layout = texture_atlas_layouts.add(layout);
    
    let animation_indices = AnimationIndices {
        first: sprite_config.animation_start_index,
        last: sprite_config.animation_end_index,
    };

    commands.spawn((
        Sprite::from_atlas_image(
            texture,
            TextureAtlas {
                layout: texture_atlas_layout,
                index: animation_indices.first,
            },
        ),
        sprite_config.transform,
        animation_indices,
        AnimationTimer(Timer::from_seconds(
            sprite_config.animation_speed,
            TimerMode::Repeating,
        )),
        // Add custom components if provided
        if let Some(custom_components) = sprite_config.custom_components {
            custom_components
        } else {
            ().into()
        }
    )).id()
}

pub struct AnimatedSpriteConfig {
    pub texture_path: &'static str,
    pub tile_width: u32,
    pub tile_height: u32,
    pub columns: usize,
    pub rows: usize,
    pub padding: Option<UVec2>,
    pub offset: Option<UVec2>,
    pub animation_start_index: usize,
    pub animation_end_index: usize,
    pub animation_speed: f32,
    pub transform: Transform,
    pub custom_components: Option<Box<dyn Bundle>>,
}

fn setup_camera(
    mut commands: Commands,
) {
    // Spawn the camera only
    commands.spawn((
        Camera2d,
        Transform::from_scale(Vec3::splat(5.0))
    ));
}
mod sprite_render;
mod entities_definition;
mod resource_definition;
mod game_setup;

use bevy::prelude::*;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(sprite_render::SpriteRenderPlugin)
        .add_plugins(game_setup::GameSetupPlugin)
        .run();
}
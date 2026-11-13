use bevy::{prelude::*, window::PrimaryWindow};
use bevy_enhanced_input::EnhancedInputPlugin;
use bevy_radioactive::reactive::{ReactivePlugin};

mod plugins;

fn main() -> AppExit {
    App::new()
        .add_plugins((
            DefaultPlugins,
            ReactivePlugin,
            EnhancedInputPlugin,
            plugins::load_all,
        ))
        .add_systems(Startup, startup)
        .run()
}

#[derive(Resource, Clone, Copy)]
pub struct GameSize(Vec2);

#[derive(Resource, Clone, Copy)]
pub struct GameScore(u32);

fn startup(mut commands: Commands, window: Query<&Window, With<PrimaryWindow>>) {
    let size = window.single().unwrap().resolution.size();
    let game_size = GameSize(size);

    commands.insert_resource(game_size);
    commands.insert_resource(GameScore(0));

    commands.spawn_scene(bsn! {
        Camera2d
        Transform::from_translation(Vec3{x: size.x / 3., y: 0., z: 0.})
    });
}

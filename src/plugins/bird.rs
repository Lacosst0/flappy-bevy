use bevy::prelude::*;
use bevy_enhanced_input::prelude::*;

use crate::plugins::physics::{GravitySettings, GravityVelocity};

pub const BIRD_SIZE: f32 = 100.;
const BIRD_JUMP_VELOCITY: f32 = 0.75;

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, spawn_bird)
        .add_input_context::<Flying>();
}

#[derive(Component, Default, Clone)]
pub struct Bird;

#[derive(Component, Default, Clone)]
struct Flying;

#[derive(InputAction)]
#[action_output(bool)]
struct Jump;

fn spawn_bird(mut commands: Commands) {
    commands.spawn_scene(bsn! {
        Bird
        GravitySettings {
            speed: -1.5,
        }
        Sprite {
            image: "bevy.png",
            custom_size: {Some(Vec2::splat(BIRD_SIZE))},
        }
        Flying
        Actions<Flying> [
            Action::<Jump>::new()
            Bindings [
                Binding(KeyCode::Space)
                --
                Binding(MouseButton::Left)
            ]
        ]
        on(|movement: On<Start<Jump>>, mut players: Query<&mut GravityVelocity>| {
             let mut p = players.get_mut(movement.context).unwrap();

             p.0 = BIRD_JUMP_VELOCITY;
        })
    });
}

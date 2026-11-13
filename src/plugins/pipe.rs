use std::{
    sync::{LazyLock, Mutex},
    time::Duration,
};

use bevy::{prelude::*, time::common_conditions::on_timer};
use rand::{RngExt, SeedableRng};
use rand_chacha::ChaCha8Rng;

use crate::{GameScore, GameSize, plugins::bird::BIRD_SIZE};

static RNG: LazyLock<Mutex<ChaCha8Rng>> =
    LazyLock::new(|| Mutex::new(ChaCha8Rng::seed_from_u64(42)));
const PIPE_SIZE: Vec2 = Vec2 { x: 250., y: 1000. };
const PIPE_HOLE_FACTOR: f32 = 3.;

// seconds until pipe moves offscreen
const PIPE_MOVESPEED: f32 = 2.0;

// amount of pipes width between pipes (distance / movespeed)
const PIPE_SPAWN_DISTANCE: f32 = 4.0;

pub fn plugin(app: &mut App) {
    app.add_systems(
        FixedUpdate,
        spawn_pipe.run_if(on_timer(Duration::from_secs_f32(
            PIPE_SPAWN_DISTANCE / PIPE_MOVESPEED,
        ))),
    )
    .add_systems(Update, move_pipe);
}

#[derive(Component, Default, Clone)]
pub struct Pipe;

#[derive(Component, Clone, Copy)]
struct PipeHole {
    center: f32,
    size: f32,
}

fn spawn_pipe(mut commands: Commands, size: Res<GameSize>) {
    let GameSize(Vec2 { x, y: _ }) = *size;
    let pipe_hole = PipeHole {
        center: RNG.lock().unwrap().random_range(0.0..size.0.y / 2.),
        size: BIRD_SIZE * PIPE_HOLE_FACTOR * 2.,
    };

    commands.spawn_scene(bsn! {
        pipe_hole
        Transform
            ::default()
            .with_scale(Vec3::splat(0.5))
            .with_translation(Vec3 { x, y: -pipe_hole.center, z: 0. })
        InheritedVisibility
        Children [
            Pipe
            Sprite {image: "pipe.png", flip_y: true, custom_size: {Some(PIPE_SIZE)}}
            Transform::from_translation(Vec3 { x: 0., y: PIPE_SIZE.y + pipe_hole.size / 2., z: 0. })
            --
            Pipe
            Sprite {image: "pipe.png", custom_size: {Some(PIPE_SIZE)}}
            Transform::from_translation(Vec3 { x: 0., y: pipe_hole.size / -2., z: 0. })
        ]
    });
}

fn move_pipe(
    mut commands: Commands,
    size: Res<GameSize>,
    mut pipes: Query<(Entity, &mut Transform), With<Pipe>>,
    time: Res<Time>,
    score: Res<GameScore>,
) {
    for (ent, mut t) in &mut pipes {
        // after screen + 1/2 screen
        if t.translation.x <= size.0.x * -2.5 {
            commands.entity(ent).despawn();
            commands.insert_resource(GameScore(score.0 + 1));
        }

        t.translation.x -= (size.0.x / PIPE_MOVESPEED) * time.delta_secs();
    }
}

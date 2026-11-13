use bevy::{camera::primitives::Aabb, prelude::*};

use crate::{
    GameScore, GameSize,
    plugins::{
        bird::{BIRD_SIZE, Bird},
        pipe::Pipe,
    },
};

const ROTATING_DEGREES: f32 = 45.;

pub fn plugin(app: &mut App) {
    app.add_systems(Update, (apply_gravity, check_collisions).chain());
}

/// Falling speed factor. 1 / gv seconds to achieve speed of y
#[derive(Component, Default, Clone, Copy)]
pub struct GravityVelocity(pub f32);

#[derive(Component, Default, Clone, Copy)]
#[require(GravityVelocity)]
pub struct GravitySettings {
    pub speed: f32,
}

fn apply_gravity(
    mut q: Query<(&mut Transform, &GravitySettings, &mut GravityVelocity)>,
    size: Res<GameSize>,
    time: Res<Time>,
) {
    let h = size.0.y;
    let delta = time.delta_secs();

    for (mut t, &GravitySettings { speed }, mut v) in &mut q {
        v.0 += speed * delta;

        t.translation.y += v.0 * h * delta;
        t.translation.y = t.translation.y.clamp(-h / 2.5, h / 2.5);

        t.rotation = Quat::from_rotation_z((v.0 * ROTATING_DEGREES).clamp(-90., 90.).to_radians());
    }
}

fn check_collisions(
    mut commands: Commands,
    bird: Single<&GlobalTransform, With<Bird>>,
    pipes: Query<(&GlobalTransform, &Aabb), With<Pipe>>,
) {
    let bird_hitbox = BoundingCircle::new(bird.translation().truncate(), BIRD_SIZE / 2. * 0.8);

    for (gt, aabb) in &pipes {
        let center = gt.transform_point(aabb.center.into()).truncate();
        let half = (Vec3::from(aabb.half_extents) * gt.scale()).truncate();

        if bird_hitbox.intersects(&Aabb2d::new(center, half)) {
            commands.insert_resource(GameScore(0));
            commands.despawn_all::<With<Pipe>>();
        }
    }
}

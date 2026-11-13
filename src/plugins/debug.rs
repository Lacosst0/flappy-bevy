use bevy::{camera::primitives::Aabb, color::palettes::css::YELLOW, prelude::*};

use crate::plugins::{
        bird::{BIRD_SIZE, Bird},
        pipe::Pipe,
    };

pub fn plugin(app: &mut App) {
    app.add_systems(Update, draw_hitbox);
}

fn draw_hitbox(
    bird: Single<&GlobalTransform, With<Bird>>,
    pipes: Query<(&GlobalTransform, &Aabb), With<Pipe>>,
    mut gizmos: Gizmos,
) {
    gizmos.circle_2d(bird.translation().truncate(), BIRD_SIZE / 2. * 0.8, YELLOW);

    for (gt, aabb) in &pipes {
        let center = gt.transform_point(aabb.center.into()).truncate();
        let half = (Vec3::from(aabb.half_extents) * gt.scale() * 2.).truncate();

        gizmos.rect_2d(center, half, YELLOW);
    }
}

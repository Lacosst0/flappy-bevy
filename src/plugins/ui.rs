use bevy::prelude::*;
use bevy_radioactive::rfn::*;

use crate::GameScore;

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, score_ui);
}

#[rfn]
fn score_ui(mut commands: Commands, score: Reactive<Res<GameScore>>) {
    commands.spawn_scene(rsn! {
        Node {
            display: Display::Flex
            width: percent(100),
            height: percent(100)
        }
        Children [
            Text({ format!( "Score: {}", $score.0) })
            Node {
                padding: px(16),
                align_self: AlignSelf::FlexStart
            }
        ]
    });
}

#![doc=include_str!("../README.md")]

pub mod multitimers;

use bevy::{
    app::PreUpdate,
    prelude::{
        App,
        Commands,
        Component,
        Entity,
        EntityEvent,
        Plugin,
        Query,
        Res,
        Time,
        Timer,
    },
    time::TimerMode,
};
use std::time::Duration;

/// The main plugin
#[derive(Default)]
pub struct AutoTimerPlugin;

impl Plugin for AutoTimerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreUpdate, auto_tick);
    }
}

#[cfg_attr(feature = "serialize", derive(serde::Deserialize, serde::Serialize))]
#[derive(Default, Clone)]
pub enum ActionOnFinish {
    #[default]
    /// Do nothing
    Nothing,
    /// Despawn entity
    Despawn,
    /// Remove `AutoTimer` out of entity
    RemoveComponent,
}

/// Timer component which ticks automatically
#[cfg_attr(feature = "serialize", derive(serde::Deserialize, serde::Serialize))]
#[derive(Component, Default, Clone)]
pub struct AutoTimer {
    /// Map of timer and id
    pub timer: Timer,
    pub action_on_finish: ActionOnFinish,
}

/// Triggered when the timer is finished
#[derive(EntityEvent)]
pub struct AutoTimerFinished {
    pub entity: Entity,
}

impl AutoTimer {
    pub fn from_seconds(duration: f32, mode: TimerMode) -> Self {
        Self {
            timer: Timer::from_seconds(duration, mode),
            ..Self::default()
        }
    }

    pub fn new(timer: Timer) -> Self {
        Self {
            timer,
            ..Self::default()
        }
    }

    pub fn with_action_on_finish(mut self, actions_on_finish: ActionOnFinish) -> Self {
        self.action_on_finish = actions_on_finish;
        self
    }

    /// Progress in percentage
    pub fn progress(&self) -> f32 {
        self.timer.elapsed().as_secs_f32() / self.timer.duration().as_secs_f32()
    }

    pub fn pause(&mut self) {
        self.timer.pause();
    }

    pub fn unpause(&mut self) {
        self.timer.unpause();
    }

    pub fn reset(&mut self) {
        self.timer.reset();
    }

    pub fn set_duration(&mut self, duration: Duration) {
        self.timer.set_duration(duration);
    }
}

fn auto_tick(mut commands: Commands, time: Res<Time>, mut query: Query<(&mut AutoTimer, Entity)>) {
    for (mut auto_timer, e) in query.iter_mut() {
        if auto_timer.timer.is_paused()
            || (auto_timer.timer.is_finished() && auto_timer.timer.mode() == TimerMode::Once)
        {
            continue;
        }
        auto_timer.timer.tick(time.delta());
        if auto_timer.timer.just_finished() {
            commands.trigger(AutoTimerFinished { entity: e });

            match auto_timer.action_on_finish {
                ActionOnFinish::Nothing => {}
                ActionOnFinish::Despawn => {
                    commands.entity(e).despawn();
                }
                ActionOnFinish::RemoveComponent => {
                    commands.entity(e).remove::<AutoTimer>();
                }
            }
        }
    }
}

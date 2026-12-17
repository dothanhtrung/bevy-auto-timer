#![doc=include_str!("../README.md")]

use bevy::{
    app::PreUpdate,
    platform::collections::HashMap,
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
    /// Remove the finished timer
    RemoveTimer,
}

/// Timer component which ticks automatically
#[cfg_attr(feature = "serialize", derive(serde::Deserialize, serde::Serialize))]
#[derive(Component, Default, Clone)]
pub struct AutoTimer {
    /// Map of timer and id
    pub timers: HashMap<u32, Timer>,
    /// Which timers will be auto-started next after the finished timer
    pub timer_chain: HashMap<u32, Vec<u32>>,
    pub action_on_finish: ActionOnFinish,
}

/// Triggered when the timer is finished
#[derive(EntityEvent)]
pub struct AutoTimerFinished {
    pub entity: Entity,
    pub id: u32,
}

impl AutoTimer {
    pub fn single(timer: Timer) -> Self {
        Self {
            timers: HashMap::from([(0, timer)]),
            ..Self::default()
        }
    }

    pub fn single_from_seconds(duration: f32, mode: TimerMode) -> Self {
        Self {
            timers: HashMap::from([(0, Timer::from_seconds(duration, mode))]),
            ..Self::default()
        }
    }

    pub fn new(id: u32, timer: Timer) -> Self {
        Self {
            timers: HashMap::from([(id, timer)]),
            ..Self::default()
        }
    }

    /// Add timer
    pub fn with_timer(mut self, id: u32, timer: Timer, auto_start_after: Option<u32>) -> Self {
        self.timers.insert(id, timer);

        if let Some(dep) = auto_start_after {
            if let Some(deps) = self.timer_chain.get_mut(&dep) {
                deps.push(id);
            } else {
                self.timer_chain.insert(dep, vec![id]);
            }
        }

        self
    }

    pub fn with_action_on_finish(mut self, action_on_finish: ActionOnFinish) -> Self {
        self.action_on_finish = action_on_finish;
        self
    }

    pub fn remove_timer(&mut self, id: u32) {
        self.timers.remove(&id);
    }

    /// Progress in percentage
    pub fn progress(&self, id: u32) -> f32 {
        if let Some(timer) = self.timers.get(&id) {
            timer.elapsed().as_secs_f32() / self.timers[&id].duration().as_secs_f32()
        } else {
            0.
        }
    }

    pub fn pause(&mut self, id: u32) {
        if let Some(timer) = self.timers.get_mut(&id) {
            timer.pause();
        }
    }

    pub fn unpause(&mut self, id: u32) {
        if let Some(timer) = self.timers.get_mut(&id) {
            timer.unpause();
        }
    }

    pub fn reset(&mut self, id: u32) {
        if let Some(timer) = self.timers.get_mut(&id) {
            timer.reset();
        }
    }

    pub fn set_duration(&mut self, id: u32, duration: Duration) {
        if let Some(timer) = self.timers.get_mut(&id) {
            timer.set_duration(duration);
        }
    }
}

fn auto_tick(mut commands: Commands, time: Res<Time>, mut query: Query<(&mut AutoTimer, Entity)>) {
    for (mut auto_timer, e) in query.iter_mut() {
        let action_on_finish = auto_timer.action_on_finish.clone();
        let mut finished_timer = Vec::new();
        for (id, timer) in &mut auto_timer.timers.iter_mut() {
            if timer.is_paused() || (timer.is_finished() && timer.mode() == TimerMode::Once) {
                continue;
            }
            timer.tick(time.delta());
            if timer.just_finished() {
                finished_timer.push(*id);
                commands.trigger(AutoTimerFinished { entity: e, id: *id });
            }
        }

        if !finished_timer.is_empty() {
            match action_on_finish {
                ActionOnFinish::Nothing => {}
                ActionOnFinish::Despawn => {
                    commands.entity(e).despawn();
                }
                ActionOnFinish::RemoveComponent => {
                    commands.entity(e).remove::<AutoTimer>();
                }
                ActionOnFinish::RemoveTimer => {
                    for id in finished_timer.iter() {
                        auto_timer.timers.remove(id);
                    }
                }
            }
        }

        for finished_id in finished_timer {
            let Some(deps) = auto_timer.timer_chain.get(&finished_id) else {
                continue;
            };
            let deps = deps.clone();
            for id in deps.iter() {
                if let Some(timer) = auto_timer.timers.get_mut(id) {
                    timer.reset();
                    timer.unpause();
                }
            }
        }
    }
}

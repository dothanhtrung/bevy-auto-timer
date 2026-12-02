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
        IntoScheduleConfigs,
        Plugin,
        Query,
        Res,
        States,
        Time,
        Timer,
        in_state,
    },
};
use std::time::Duration;

macro_rules! plugin_systems {
    ( ) => {
        (auto_tick)
    };
}

/// The main plugin
#[derive(Default)]
pub struct AutoTimerPlugin<T>
where
    T: States,
{
    /// List of game state this plugin will run in
    pub states: Vec<T>,
}

impl<T> Plugin for AutoTimerPlugin<T>
where
    T: States,
{
    fn build(&self, app: &mut App) {
        if self.states.is_empty() {
            app.add_systems(PreUpdate, plugin_systems!());
        } else {
            for state in self.states.iter() {
                app.add_systems(PreUpdate, plugin_systems!().run_if(in_state(state.clone())));
            }
        }
    }
}

impl<T> AutoTimerPlugin<T>
where
    T: States,
{
    pub fn new(states: Vec<T>) -> Self {
        Self { states }
    }

    pub fn any() -> Self {
        Self::new(Vec::new())
    }
}

/// Fake state to trick plugin work in any state.
/// You may not need this.
#[derive(States, Clone, Debug, Hash, Eq, PartialEq)]
pub enum DummyState {}

/// Use this if you don't care to state and want this plugin's systems run all the time.
/// ```rust
/// use bevy::prelude::App;
/// use bevy_auto_timer::AutoTimerPluginAnyState;
/// fn main() {
///     App::new().add_plugins(AutoTimerPluginAnyState::any());
/// }
/// ```
#[derive(Default)]
pub struct AutoTimerPluginAnyState;

impl AutoTimerPluginAnyState {
    pub fn any() -> AutoTimerPlugin<DummyState> {
        AutoTimerPlugin::new(Vec::new())
    }
}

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
#[derive(Component, Default)]
pub struct AutoTimer {
    /// Map of timer and id
    pub timers: HashMap<u32, Timer>,
    pub action_on_finish: ActionOnFinish,
}

/// Triggered when the timer is finished
#[derive(EntityEvent)]
pub struct AutoTimerFinished {
    pub entity: Entity,
    pub id: u32,
}

impl AutoTimer {
    pub fn new(id: u32, timer: Timer) -> Self {
        Self {
            timers: HashMap::from([(id, timer)]),
            ..Self::default()
        }
    }

    /// Add timer
    pub fn with_timer(mut self, id: u32, timer: Timer) -> Self {
        self.timers.insert(id, timer);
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
                    for id in finished_timer {
                        auto_timer.remove_timer(id);
                    }
                }
            }
        }
    }
}

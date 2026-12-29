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
use std::hash::Hash;
use std::{
    marker::PhantomData,
    time::Duration,
};

/// The main plugin
#[derive(Default)]
pub struct MultiAutoTimersPlugin<I>
where
    I: Eq + Hash + Default + Send + Sync + Clone + Copy + 'static,
{
    _data: PhantomData<I>,
}

impl<I> Plugin for MultiAutoTimersPlugin<I>
where
    I: Eq + Hash + Default + Send + Sync + Clone + Copy + 'static,
{
    fn build(&self, app: &mut App) {
        app.add_systems(PreUpdate, auto_tick::<I>);
    }
}

#[cfg_attr(feature = "serialize", derive(serde::Deserialize, serde::Serialize))]
#[derive(Default, Clone)]
pub enum ActionOnMultiFinish<I> {
    #[default]
    /// Do nothing
    Nothing,
    /// Despawn entity
    Despawn,
    /// Remove `MultiAutoTimers` out of entity
    RemoveComponent,
    /// Remove the finished timer
    RemoveTimer,
    /// Remove other timers
    RemoveTimers(Vec<I>),
    /// Start other timers with specific id
    StartTimers(Vec<I>),
    PauseTimers(Vec<I>),
    UnpauseTimers(Vec<I>),
    ResetTimers(Vec<I>),
    AddTimers(Vec<(I, Timer)>),
}

/// Timer component which ticks automatically
#[cfg_attr(feature = "serialize", derive(serde::Deserialize, serde::Serialize))]
#[derive(Component, Default, Clone)]
pub struct MultiAutoTimers<I: Eq + Hash> {
    /// Map of timer and id
    pub timers: HashMap<I, Timer>,
    pub actions_on_finish: HashMap<I, Vec<ActionOnMultiFinish<I>>>,
}

/// Triggered when the timer is finished
#[derive(EntityEvent)]
pub struct MultiAutoTimersFinished<I> {
    pub entity: Entity,
    pub id: I,
}

impl<I: Eq + Hash + Default> MultiAutoTimers<I> {
    pub fn single(timer: Timer) -> Self {
        Self {
            timers: HashMap::from([(I::default(), timer)]),
            ..Self::default()
        }
    }

    pub fn single_from_seconds(duration: f32, mode: TimerMode) -> Self {
        Self {
            timers: HashMap::from([(I::default(), Timer::from_seconds(duration, mode))]),
            ..Self::default()
        }
    }

    pub fn new(id: I, timer: Timer) -> Self {
        Self {
            timers: HashMap::from([(id, timer)]),
            ..Self::default()
        }
    }

    /// Add timer
    pub fn with_timer(mut self, id: I, timer: Timer) -> Self {
        self.timers.insert(id, timer);
        self
    }

    pub fn with_action_on_finish(mut self, id: I, action_on_finish: ActionOnMultiFinish<I>) -> Self {
        if let Some(actions) = self.actions_on_finish.get_mut(&id) {
            actions.push(action_on_finish);
        } else {
            self.actions_on_finish.insert(id, vec![action_on_finish]);
        }
        self
    }

    pub fn with_actions_on_finish(mut self, id: I, actions_on_finish: Vec<ActionOnMultiFinish<I>>) -> Self {
        self.actions_on_finish.insert(id, actions_on_finish);
        self
    }

    pub fn remove_timer(&mut self, id: I) {
        self.timers.remove(&id);
    }

    /// Progress in percentage
    pub fn progress(&self, id: I) -> f32 {
        if let Some(timer) = self.timers.get(&id) {
            timer.elapsed().as_secs_f32() / self.timers[&id].duration().as_secs_f32()
        } else {
            0.
        }
    }

    pub fn pause(&mut self, id: I) {
        if let Some(timer) = self.timers.get_mut(&id) {
            timer.pause();
        }
    }

    pub fn unpause(&mut self, id: I) {
        if let Some(timer) = self.timers.get_mut(&id) {
            timer.unpause();
        }
    }

    pub fn reset(&mut self, id: I) {
        if let Some(timer) = self.timers.get_mut(&id) {
            timer.reset();
        }
    }

    pub fn set_duration(&mut self, id: I, duration: Duration) {
        if let Some(timer) = self.timers.get_mut(&id) {
            timer.set_duration(duration);
        }
    }
}

fn auto_tick<I: Eq + Hash + Default + Send + Sync + Clone + Copy + 'static>(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(&mut MultiAutoTimers<I>, Entity)>,
) {
    for (mut auto_timer, e) in query.iter_mut() {
        let action_on_finish = auto_timer.actions_on_finish.clone();

        let mut remove_timers = Vec::new();
        let mut next_timers = Vec::new();
        let mut pause_timers = Vec::new();
        let mut unpause_timers = Vec::new();
        let mut reset_timers = Vec::new();
        let mut add_timers = Vec::new();

        for (id, timer) in &mut auto_timer.timers.iter_mut() {
            if timer.is_paused() || (timer.is_finished() && timer.mode() == TimerMode::Once) {
                continue;
            }
            timer.tick(time.delta());
            if timer.just_finished() {
                commands.trigger(MultiAutoTimersFinished { entity: e, id: *id });

                if let Some(actions) = action_on_finish.get(id) {
                    for action in actions {
                        match action {
                            ActionOnMultiFinish::Nothing => {}
                            ActionOnMultiFinish::Despawn => {
                                commands.entity(e).despawn();
                            }
                            ActionOnMultiFinish::RemoveComponent => {
                                commands.entity(e).remove::<MultiAutoTimers<I>>();
                            }
                            ActionOnMultiFinish::RemoveTimer => {
                                remove_timers.push(*id);
                            }
                            ActionOnMultiFinish::StartTimers(ids) => {
                                next_timers.extend_from_slice(ids);
                            }
                            ActionOnMultiFinish::RemoveTimers(ids) => {
                                remove_timers.extend_from_slice(ids);
                            }
                            ActionOnMultiFinish::PauseTimers(ids) => {
                                pause_timers.extend_from_slice(ids);
                            }
                            ActionOnMultiFinish::UnpauseTimers(ids) => {
                                unpause_timers.extend_from_slice(ids);
                            }
                            ActionOnMultiFinish::ResetTimers(ids) => reset_timers.extend_from_slice(ids),
                            ActionOnMultiFinish::AddTimers(_add_timers) => {
                                add_timers.extend_from_slice(_add_timers);
                            }
                        }
                    }
                }
            }
        }

        for id in remove_timers {
            auto_timer.timers.remove(&id);
        }
        for id in next_timers {
            if let Some(timer) = auto_timer.timers.get_mut(&id) {
                timer.reset();
                timer.unpause();
            }
        }
        for id in pause_timers {
            auto_timer.pause(id);
        }
        for id in unpause_timers {
            auto_timer.unpause(id);
        }
        for id in reset_timers {
            auto_timer.reset(id);
        }
        for (id, timer) in add_timers {
            auto_timer.timers.insert(id, timer);
        }
    }
}

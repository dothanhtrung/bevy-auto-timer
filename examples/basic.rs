use bevy::prelude::*;
use bevy_auto_timer::{
    AutoTimer,
    AutoTimerFinished,
    AutoTimerPlugin,
};

fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins);

    // Add this plugin
    app.add_plugins(AutoTimerPlugin);

    app.add_systems(Startup, setup).run();
}

fn setup(mut commands: Commands) {
    // Spawn timer as a component
    commands
        .spawn(AutoTimer::default().with_timer(0, Timer::from_seconds(1., TimerMode::Repeating), None))
        .observe(timeout); // observe event `AutoTimerFinished`
}

fn timeout(trigger: On<AutoTimerFinished>) {
    info!("Timer with id {} finished for entity {}!", trigger.id, trigger.entity);
}

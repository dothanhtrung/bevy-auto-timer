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
        .spawn(AutoTimer::single_from_seconds(1., TimerMode::Repeating))
        .observe(timeout); // observe event `AutoTimerFinished`
}

fn timeout(_: On<AutoTimerFinished>) {
    info!("Timer finished!");
}

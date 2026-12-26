//! Keeps the frames even while other programs use the processor.
//!
//! Bevy hands its few hundred systems to as many threads as there are cores, and each frame waits for the
//! last of them. Here each system takes some microseconds, so that costs more than it saves. And as soon
//! as another program holds up one of these threads, the whole frame waits for it. So one thread
//! plays, a second one draws what the first has just played, and the few others only read files, build
//! pipelines and mix the sound.

use bevy::{
    app::{TaskPoolOptions, TaskPoolPlugin, TaskPoolThreadAssignmentPolicy},
    ecs::schedule::SingleThreadedExecutor,
    prelude::*,
    render::RenderApp,
};

/// Goes in after everything else, because it looks at the schedules that the others have made.
pub struct SteadyPlugin;

impl Plugin for SteadyPlugin {
    fn build(&self, _: &mut App) {
        go_first();
    }

    fn finish(&self, app: &mut App) {
        do_one_after_the_other(app.world_mut());
        // On macOS only the main thread may touch the window, and drawing has a thread of its own.
        if cfg!(target_os = "macos") {
            return;
        }
        if let Some(drawing) = app.get_sub_app_mut(RenderApp) {
            do_one_after_the_other(drawing.world_mut());
        }
    }
}

fn do_one_after_the_other(world: &mut World) {
    let mut schedules = world.resource_mut::<Schedules>();
    for (_, schedule) in schedules.iter_mut() {
        schedule.set_executor(SingleThreadedExecutor::new());
    }
}

/// Bevy also cuts long lists into parts for as many threads as there are, and here they are short. The
/// threads that read files and build pipelines stay, since no frame waits for them.
pub fn one_thread_for_frames() -> TaskPoolPlugin {
    TaskPoolPlugin {
        task_pool_options: TaskPoolOptions {
            compute: TaskPoolThreadAssignmentPolicy {
                min_threads: 1,
                max_threads: 1,
                percent: 0.0,
                on_thread_spawn: None,
                on_thread_destroy: None,
            },
            ..default()
        },
    }
}

/// Other programs get the processor after the game does, but the system itself is still before it.
#[cfg(windows)]
fn go_first() {
    use std::ffi::c_void;
    const ABOVE_NORMAL_PRIORITY_CLASS: u32 = 0x8000;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcess() -> *mut c_void;
        fn SetPriorityClass(process: *mut c_void, class: u32) -> i32;
    }
    // SAFETY: both can be called at any time, and the handle of the own process is always valid. If
    // Windows refuses, everything stays as it was.
    unsafe { SetPriorityClass(GetCurrentProcess(), ABOVE_NORMAL_PRIORITY_CLASS) };
}

/// This thread draws what somebody looks at.
#[cfg(target_os = "macos")]
fn go_first() {
    const QOS_CLASS_USER_INTERACTIVE: u32 = 0x21;
    unsafe extern "C" {
        fn pthread_set_qos_class_self_np(class: u32, relative_priority: i32) -> i32;
    }
    // SAFETY: it only changes how the calling thread is scheduled.
    unsafe { pthread_set_qos_class_self_np(QOS_CLASS_USER_INTERACTIVE, 0) };
}

/// Linux lets nobody go before others without asking.
#[cfg(not(any(windows, target_os = "macos")))]
fn go_first() {}

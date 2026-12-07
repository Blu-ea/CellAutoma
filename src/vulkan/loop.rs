use log::error;
use winit::event::DeviceEvent::MouseMotion;
use winit::event::MouseScrollDelta::LineDelta;
use winit::event::{ElementState, Event, KeyEvent, MouseButton, WindowEvent};
use winit::event_loop::EventLoopWindowTarget;
use winit::keyboard::KeyCode::{Escape, KeyA, KeyD, KeyE, KeyQ, KeyS, KeyW, ShiftLeft, Space};
use winit::keyboard::PhysicalKey::Code;
use winit::window::{CursorGrabMode, Window};

use crate::vulkan::App;

pub struct AppState {
    pub minimized: bool,
    pub cursor_grabed: bool,
    pub window: Window,
    pub data: App,
}

macro_rules! match_key_pressed {
    ($key:pat) => {
        Event::WindowEvent {
            event: WindowEvent::KeyboardInput {
                event: KeyEvent {
                    physical_key: Code($key),
                    state: winit::event::ElementState::Pressed,
                    repeat: false,
                    ..
                },
                ..
            },
            ..
        }
    };
}

macro_rules! match_key_released {
    ($key:pat) => {
        Event::WindowEvent {
            event: WindowEvent::KeyboardInput {
                event: KeyEvent {
                    physical_key: Code($key),
                    state: winit::event::ElementState::Released,
                    repeat: false,
                    ..
                },
                ..
            },
            ..
        }
    };
}

macro_rules! bind_movement_keys {
    ($event:expr, $control:expr, { $($key:tt => $field:ident),* $(,)? }) => {
        match $event {
            $(
                match_key_pressed!($key) => { $control.$field = true; }
                match_key_released!($key) => { $control.$field = false; }
            )*
            _ => {}
        }
    };
}

pub fn loop_handler(state: &mut AppState, event: Event<()>, elwt: &EventLoopWindowTarget<()>) {
    match event {
        Event::AboutToWait => state.window.request_redraw(),

        Event::WindowEvent {
            event: WindowEvent::Resized(size),
            ..
        } => {
            log::debug!("size {:?}", event);
            if size.width == 0 || size.height == 0 {
                state.minimized = true;
            } else {
                state.minimized = false;
                state.data.resized = true;
            }
        }
        Event::WindowEvent {
            event: WindowEvent::RedrawRequested,
            ..
        } if !elwt.exiting() && !state.minimized => {
            unsafe { state.data.render(&state.window) }.unwrap()
        }

        Event::WindowEvent {
            event: WindowEvent::CloseRequested,
            ..
        }
        | match_key_pressed!(Escape) => {
            elwt.exit();
            unsafe {
                state.data.destroy();
            }
        }

        match_key_pressed!(KeyE) => {
            println!("Camera info - {:?}", state.data.camera)
        }
        match_key_pressed!(KeyQ) => {
            println!("Control info - {:?}", state.data.control)
        }

        Event::WindowEvent {
            event: WindowEvent::KeyboardInput { .. },
            ..
        } => {
            bind_movement_keys!(event, state.data.control, {
                Space     => up,
                ShiftLeft => down,
                KeyW      => forward,
                KeyS      => back,
                KeyA      => left,
                KeyD      => right,
            })
        }

        Event::WindowEvent {
            event:
                WindowEvent::MouseInput {
                    state: ElementState::Pressed,
                    button: MouseButton::Left,
                    ..
                },
            ..
        } => {
            match state.cursor_grabed {
                true => {
                    if let Err(err) = state.window.set_cursor_grab(CursorGrabMode::None) {
                        error!("Couldn't unlock the cursor: {err:}");
                    } else {
                        state.window.set_cursor_visible(true);
                        state.cursor_grabed = false
                    }
                }
                false => {
                    if let Err(err) = state.window.set_cursor_grab(CursorGrabMode::Confined) {
                        error!("Couldn't lock the cursor: {err:}");
                    } else {
                        state.window.set_cursor_visible(false);
                        state.cursor_grabed = true
                    }
                }
            }

            println!(
                "Cursor mode - {:?}",
                if state.cursor_grabed {
                    CursorGrabMode::Confined
                } else {
                    CursorGrabMode::None
                }
            )
        }
        Event::WindowEvent {
            event:
                WindowEvent::MouseWheel {
                    delta: LineDelta(_, y),
                    ..
                },
            ..
        } => {
            state.data.camera.pos.z += y.signum();
        }

        Event::DeviceEvent {
            event: MouseMotion { delta },
            ..
        } => {
            if !state.cursor_grabed {
                return;
            }
            let sensitivity = 0.002;
            state.data.camera.yaw -= delta.0 as f32 * sensitivity;
            state.data.camera.pitch -= delta.1 as f32 * sensitivity;

            state.data.camera.pitch = state.data.camera.pitch.clamp(
                -std::f32::consts::FRAC_PI_2 + 0.01,
                std::f32::consts::FRAC_PI_2 - 0.01,
            );
        }

        _ => {}
    }
}

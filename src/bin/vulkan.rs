use std::time::Duration;

use anyhow::Result;
use game_life::vulkan::r#loop::{loop_handler, AppState};
use winit::dpi::LogicalSize;
use winit::event::Event;
use winit::event_loop::{EventLoop, EventLoopWindowTarget};
use winit::window::WindowBuilder;

use game_life::vulkan::App;

fn main() -> Result<()> {
    pretty_env_logger::init(); // `RUST_LOG=trace` to print all log

    let event_loop = EventLoop::new()?;
    let window = WindowBuilder::new()
        .with_title("Vulkan Tutorial (Rust)")
        .with_inner_size(LogicalSize::new(1024, 768))
        .build(&event_loop)?;

    let mut state = AppState {
        minimized: false,
        cursor_grabed: false,
        data: unsafe { App::create(&window)? },
        window,
    };

    event_loop.run(move |event: Event<()>, elwt: &EventLoopWindowTarget<()>| {
        // let now = Instant::now();
        loop_handler(&mut state, event, elwt);
        std::thread::sleep(Duration::new(0, 160000));
        // println!("ms elapsed -- {:} micro sec", now.elapsed().as_micros());
        // print!("\x1b[u");
    })?;

    Ok(())
}

mod app;
mod assets;
mod camera;
mod config;
mod debug_tools;
mod editor;
mod engine;
mod gi;
mod materials;
mod math;
mod meshlet;
mod profiler;
mod renderer;
mod scene;
mod scene_graph;
mod scene_query;
mod streaming;
mod universal;

use anyhow::Result;
use app::App;
use env_logger::Env;
use log::info;
use winit::{
    event::*,
    event_loop::{ControlFlow, EventLoop},
    window::Window,
};

fn main() -> Result<()> {
    env_logger::Builder::from_env(Env::default().default_filter_or("info")).init();

    let event_loop = EventLoop::new()?;
    let window = event_loop.create_window(
        Window::default_attributes()
            .with_title("Mini-Nanite + Mini-Lumen v3 Massive | Rust + wgpu")
            .with_inner_size(winit::dpi::LogicalSize::new(1600.0, 900.0)),
    )?;

    let mut app = pollster::block_on(App::new(window))?;
    info!("engine inicializada");

    event_loop.run(move |event, elwt| {
        elwt.set_control_flow(ControlFlow::Poll);

        match event {
            Event::WindowEvent { event, window_id } if window_id == app.window().id() => {
                if !app.input(&event) {
                    match event {
                        WindowEvent::CloseRequested => elwt.exit(),
                        WindowEvent::Resized(size) => app.resize(size),
                        WindowEvent::ScaleFactorChanged { .. } => {
                            let size = app.window().inner_size();
                            app.resize(size);
                        }
                        WindowEvent::RedrawRequested => {
                            app.update();
                            if let Err(err) = app.render() {
                                log::error!("render falhou: {err:?}");
                                elwt.exit();
                            }
                        }
                        _ => {}
                    }
                }
            }
            Event::AboutToWait => {
                app.window().request_redraw();
            }
            _ => {}
        }
    })?;

    Ok(())
}

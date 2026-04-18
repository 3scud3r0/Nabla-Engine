use anyhow::Result;
use glam::Vec2;
use log::info;
use winit::{event::WindowEvent, window::Window};

use crate::{
    camera::{Camera, CameraController},
    engine::HighLevelEngine,
    renderer::{EngineConfig, Renderer},
    scene::Scene,
};

pub struct App {
    window: Window,
    renderer: Renderer,
    scene: Scene,
    camera: Camera,
    controller: CameraController,
    last_mouse: Option<Vec2>,
    high_level: HighLevelEngine,
}

impl App {
    pub async fn new(window: Window) -> Result<Self> {
        let size = window.inner_size();
        let config = EngineConfig::default();
        let renderer = Renderer::new(&window, size, config).await?;
        let scene = Scene::example_city_block();
        let camera = Camera::look_at(
            glam::Vec3::new(0.0, 5.5, 15.0),
            glam::Vec3::new(0.0, 2.0, 0.0),
            glam::Vec3::Y,
            size.width.max(1) as f32 / size.height.max(1) as f32,
            55.0f32.to_radians(),
            0.1,
            1500.0,
        );
        let controller = CameraController::default();

        let mut high_level = HighLevelEngine::new();
        if let Err(err) = high_level.bind_udp_ingest("127.0.0.1:7777") {
            info!("udp ingest indisponível: {err}");
        }
        let report = high_level.maturity_report(renderer.capabilities());
        let missing = report.missing_capabilities();
        info!("engine maturity missing: {:?}", missing);

        Ok(Self {
            window,
            renderer,
            scene,
            camera,
            controller,
            last_mouse: None,
            high_level,
        })
    }

    pub fn window(&self) -> &Window {
        &self.window
    }

    pub fn resize(&mut self, size: winit::dpi::PhysicalSize<u32>) {
        if size.width > 0 && size.height > 0 {
            self.camera.aspect = size.width as f32 / size.height as f32;
            self.renderer.resize(size);
        }
    }

    pub fn input(&mut self, event: &WindowEvent) -> bool {
        self.controller.process(event, &mut self.last_mouse)
    }

    pub fn update(&mut self) {
        self.controller.update_camera(&mut self.camera, 1.0 / 60.0);
        self.scene.animate();
        self.renderer.debug.begin_frame();
        self.high_level.begin_frame();
        self.renderer
            .configure_procedural(self.high_level.config.procedural);
        self.renderer.configure_fluid(self.high_level.config.fluid);

        self.high_level.queue_debug_guide_lines();
        self.high_level.queue_fluid_points(&[
            [-1.5, 0.4, -1.0],
            [-1.35, 0.42, -1.0],
            [-1.2, 0.39, -1.0],
        ]);
        self.high_level
            .flush_into_debug(&mut self.renderer.debug.draws);

        self.renderer.update_scene(&self.scene);
        self.renderer.update_camera(&self.camera);
    }

    pub fn render(&mut self) -> Result<()> {
        let result = self.renderer.render(&self.scene, &self.camera);
        self.camera.commit_previous();
        result
    }
}

use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec2, Vec3};
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::keyboard::{KeyCode, PhysicalKey};

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct CameraUniform {
    pub view: [[f32; 4]; 4],
    pub proj: [[f32; 4]; 4],
    pub view_proj: [[f32; 4]; 4],
    pub prev_view_proj: [[f32; 4]; 4],
    pub inv_view: [[f32; 4]; 4],
    pub inv_proj: [[f32; 4]; 4],
    pub position: [f32; 4],
    pub resolution: [f32; 4],
    pub jitter: [f32; 4],
}

#[derive(Clone, Debug)]
pub struct Camera {
    pub position: Vec3,
    pub forward: Vec3,
    pub up: Vec3,
    pub aspect: f32,
    pub fov_y: f32,
    pub z_near: f32,
    pub z_far: f32,
    pub prev_view_proj: Mat4,
    pub jitter: Vec2,
}

impl Camera {
    pub fn look_at(
        position: Vec3,
        target: Vec3,
        up: Vec3,
        aspect: f32,
        fov_y: f32,
        z_near: f32,
        z_far: f32,
    ) -> Self {
        let forward = (target - position).normalize_or_zero();
        Self {
            position,
            forward,
            up,
            aspect,
            fov_y,
            z_near,
            z_far,
            prev_view_proj: Mat4::IDENTITY,
            jitter: Vec2::ZERO,
        }
    }

    pub fn view(&self) -> Mat4 {
        Mat4::look_at_rh(self.position, self.position + self.forward, self.up)
    }

    pub fn proj(&self) -> Mat4 {
        Mat4::perspective_rh(self.fov_y, self.aspect, self.z_near, self.z_far)
    }

    pub fn view_proj(&self) -> Mat4 {
        self.proj() * self.view()
    }

    pub fn uniform(&self, width: u32, height: u32) -> CameraUniform {
        let view = self.view();
        let proj = self.proj();
        let view_proj = proj * view;
        CameraUniform {
            view: view.to_cols_array_2d(),
            proj: proj.to_cols_array_2d(),
            view_proj: view_proj.to_cols_array_2d(),
            prev_view_proj: self.prev_view_proj.to_cols_array_2d(),
            inv_view: view.inverse().to_cols_array_2d(),
            inv_proj: proj.inverse().to_cols_array_2d(),
            position: [self.position.x, self.position.y, self.position.z, 1.0],
            resolution: [width as f32, height as f32, 1.0 / width.max(1) as f32, 1.0 / height.max(1) as f32],
            jitter: [self.jitter.x, self.jitter.y, 0.0, 0.0],
        }
    }

    pub fn commit_previous(&mut self) {
        self.prev_view_proj = self.view_proj();
    }
}

pub struct CameraController {
    pub speed: f32,
    pub sensitivity: f32,
    pub moving_forward: bool,
    pub moving_backward: bool,
    pub moving_left: bool,
    pub moving_right: bool,
    pub moving_up: bool,
    pub moving_down: bool,
    pub rotating: bool,
    pub yaw: f32,
    pub pitch: f32,
}

impl CameraController {
    pub fn process(&mut self, event: &WindowEvent, last_mouse: &mut Option<Vec2>) -> bool {
        match event {
            WindowEvent::KeyboardInput { event, .. } => {
                let pressed = event.state == ElementState::Pressed;
                match event.physical_key {
                    PhysicalKey::Code(KeyCode::KeyW) => self.moving_forward = pressed,
                    PhysicalKey::Code(KeyCode::KeyS) => self.moving_backward = pressed,
                    PhysicalKey::Code(KeyCode::KeyA) => self.moving_left = pressed,
                    PhysicalKey::Code(KeyCode::KeyD) => self.moving_right = pressed,
                    PhysicalKey::Code(KeyCode::KeyQ) => self.moving_down = pressed,
                    PhysicalKey::Code(KeyCode::KeyE) => self.moving_up = pressed,
                    _ => {}
                }
                true
            }
            WindowEvent::MouseInput { state, button: MouseButton::Right, .. } => {
                self.rotating = *state == ElementState::Pressed;
                true
            }
            WindowEvent::CursorMoved { position, .. } if self.rotating => {
                let pos = Vec2::new(position.x as f32, position.y as f32);
                if let Some(prev) = *last_mouse {
                    let delta = pos - prev;
                    self.yaw -= delta.x * self.sensitivity.max(0.002);
                    self.pitch -= delta.y * self.sensitivity.max(0.002);
                    self.pitch = self.pitch.clamp(-1.54, 1.54);
                }
                *last_mouse = Some(pos);
                true
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let amount = match delta {
                    MouseScrollDelta::LineDelta(_, y) => *y,
                    MouseScrollDelta::PixelDelta(p) => p.y as f32 * 0.1,
                };
                self.speed = (self.speed + amount * 0.2).clamp(1.0, 80.0);
                true
            }
            _ => false,
        }
    }

    pub fn update_camera(&self, camera: &mut Camera, dt: f32) {
        let speed = self.speed.max(6.0) * dt;
        let right = camera.forward.cross(camera.up).normalize_or_zero();

        if self.moving_forward { camera.position += camera.forward * speed; }
        if self.moving_backward { camera.position -= camera.forward * speed; }
        if self.moving_left { camera.position -= right * speed; }
        if self.moving_right { camera.position += right * speed; }
        if self.moving_up { camera.position += camera.up * speed; }
        if self.moving_down { camera.position -= camera.up * speed; }

        let cy = self.yaw.cos();
        let sy = self.yaw.sin();
        let cp = self.pitch.cos();
        let sp = self.pitch.sin();
        camera.forward = glam::Vec3::new(sy * cp, sp, -cy * cp).normalize_or_zero();
    }
}

impl Default for CameraController {
    fn default() -> Self {
        Self {
            speed: 8.0,
            sensitivity: 0.003,
            moving_forward: false,
            moving_backward: false,
            moving_left: false,
            moving_right: false,
            moving_up: false,
            moving_down: false,
            rotating: false,
            yaw: 0.0,
            pitch: 0.0,
        }
    }
}

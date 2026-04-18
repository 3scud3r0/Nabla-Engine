use std::{
    collections::VecDeque,
    net::UdpSocket,
    sync::mpsc::{self, Receiver, Sender},
};

use glam::{Vec3, Vec4};
use serde::{Deserialize, Serialize};

use crate::debug_tools::DebugDrawList;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ExternalCommand {
    #[serde(rename = "line_3d")]
    Line3d {
        from: [f32; 3],
        to: [f32; 3],
        color: [f32; 4],
    },
    #[serde(rename = "aabb")]
    Aabb {
        min: [f32; 3],
        max: [f32; 3],
        color: [f32; 4],
    },
    #[serde(rename = "fluid_particles")]
    FluidParticles {
        points: Vec<[f32; 3]>,
        radius: f32,
        color: [f32; 4],
    },
}

#[derive(Default)]
pub struct SharedFrameData {
    pub scalar_f32: Vec<f32>,
}

#[derive(Default)]
pub struct ImmediateApi {
    queue: VecDeque<ExternalCommand>,
}

impl ImmediateApi {
    pub fn draw_line(&mut self, from: Vec3, to: Vec3, color: Vec4) {
        self.queue.push_back(ExternalCommand::Line3d {
            from: from.to_array(),
            to: to.to_array(),
            color: color.to_array(),
        });
    }

    pub fn draw_fluid(&mut self, points: &[[f32; 3]], radius: f32, color: Vec4) {
        self.queue.push_back(ExternalCommand::FluidParticles {
            points: points.to_vec(),
            radius,
            color: color.to_array(),
        });
    }

    pub fn drain_into(&mut self, visualizer: &mut UniversalVisualizer) {
        while let Some(cmd) = self.queue.pop_front() {
            visualizer.push(cmd);
        }
    }
}

pub struct UniversalVisualizer {
    rx: Receiver<ExternalCommand>,
    tx: Sender<ExternalCommand>,
    backlog: VecDeque<ExternalCommand>,
    udp_socket: Option<UdpSocket>,
    pub dropped_packets: u64,
    pub shared_frame: SharedFrameData,
}

impl UniversalVisualizer {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel();
        Self {
            rx,
            tx,
            backlog: VecDeque::new(),
            udp_socket: None,
            dropped_packets: 0,
            shared_frame: SharedFrameData::default(),
        }
    }

    pub fn sender(&self) -> Sender<ExternalCommand> {
        self.tx.clone()
    }

    pub fn push(&mut self, cmd: ExternalCommand) {
        self.backlog.push_back(cmd);
    }

    pub fn push_json(&self, packet: &str) -> anyhow::Result<()> {
        let parsed: ExternalCommand = serde_json::from_str(packet)?;
        self.tx.send(parsed)?;
        Ok(())
    }

    pub fn bind_udp_ingest(&mut self, bind_addr: &str) -> anyhow::Result<()> {
        let socket = UdpSocket::bind(bind_addr)?;
        socket.set_nonblocking(true)?;
        self.udp_socket = Some(socket);
        Ok(())
    }

    pub fn poll_udp_ingest(&mut self, max_packets: usize) {
        let Some(socket) = &self.udp_socket else {
            return;
        };

        let mut buf = [0_u8; 4096];
        for _ in 0..max_packets {
            match socket.recv_from(&mut buf) {
                Ok((bytes, _from)) => {
                    let msg = match std::str::from_utf8(&buf[..bytes]) {
                        Ok(v) => v,
                        Err(_) => {
                            self.dropped_packets = self.dropped_packets.saturating_add(1);
                            continue;
                        }
                    };
                    match serde_json::from_str::<ExternalCommand>(msg) {
                        Ok(cmd) => self.backlog.push_back(cmd),
                        Err(_) => {
                            self.dropped_packets = self.dropped_packets.saturating_add(1);
                        }
                    }
                }
                Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => break,
                Err(_) => {
                    self.dropped_packets = self.dropped_packets.saturating_add(1);
                    break;
                }
            }
        }
    }

    pub fn consume_external(&mut self) {
        while let Ok(cmd) = self.rx.try_recv() {
            self.backlog.push_back(cmd);
        }
    }

    pub fn flush_into_debug(&mut self, debug_draw: &mut DebugDrawList, max_commands: usize) {
        for _ in 0..max_commands {
            let Some(cmd) = self.backlog.pop_front() else {
                break;
            };
            match cmd {
                ExternalCommand::Line3d { from, to, color } => {
                    debug_draw.add_line(
                        Vec3::from_array(from),
                        Vec3::from_array(to),
                        Vec4::from_array(color),
                    );
                }
                ExternalCommand::Aabb { min, max, color } => {
                    debug_draw.add_aabb(
                        Vec3::from_array(min),
                        Vec3::from_array(max),
                        Vec4::from_array(color),
                    );
                }
                ExternalCommand::FluidParticles {
                    points,
                    radius,
                    color,
                } => {
                    for p in points {
                        let center = Vec3::from_array(p);
                        let r = Vec3::splat(radius);
                        debug_draw.add_aabb(center - r, center + r, Vec4::from_array(color));
                    }
                }
            }
        }
    }
}

pub const HOT_X: i16 = 48;
pub const HOT_Y: i16 = 80;
use super::{Cat, Frame, Rectangle};
const S: usize = 3;
const W: usize = 64 * S;
#[derive(Clone, Copy)]
struct Sample {
    z: f32,
    part: u8,
    value: u8,
}
struct Scene {
    pixels: Vec<Sample>,
    yaw: f32,
    pitch: f32,
    tilt: f32,
}
impl Scene {
    // Orthographic camera. Intersect each view ray with a sphere and shade the front surface.
    fn ball(&mut self, id: u8, x: f32, y: f32, z: f32, r: f32) {
        let (a, b) = self.yaw.sin_cos();
        let (c, d) = self.pitch.sin_cos();
        let depth = z * b - x * a;
        let u = 32. + x * b + z * a;
        let v = 34. + y * d + depth * c;
        let w = depth * d - y * c;
        let (sn, cs) = self.tilt.sin_cos();
        let (u, v) = (
            32. + (u - 32.) * cs - (v - 34.) * sn,
            34. + (v - 34.) * cs + (u - 32.) * sn,
        );
        let index = |x: f32| (x * S as f32).clamp(0., W as f32) as usize;
        for j in index(v - r)..index(v + r + 1.) {
            let ny = ((j as f32 + 0.5) / S as f32 - v) / r;
            for i in index(u - r)..index(u + r + 1.) {
                let nx = ((i as f32 + 0.5) / S as f32 - u) / r;
                let q = 1. - nx * nx - ny * ny;
                if q < 0. {
                    continue;
                }
                let nz = q.sqrt();
                let p = &mut self.pixels[j * W + i];
                if w + r * nz > p.z {
                    let light = (-0.45 * nx - 0.78 * ny + 0.43 * nz).max(0.);
                    let shine = (-0.25 * nx - 0.41 * ny + 0.875 * nz).max(0.).powi(16);
                    *p = Sample {
                        z: w + r * nz,
                        part: id,
                        value: match id {
                            10 => 255,
                            12 => 255,
                            13 => 27,
                            14 => 44,
                            15 => 62,
                            11 => 5,
                            _ => (6. + light * 11. + shine * 5. + (1. - nz).powi(2) * 17.) as u8,
                        },
                    };
                }
            }
        }
    }
    // Average covered samples without adding contours.
    fn resolve(self) -> Frame {
        let mut frame = vec![];
        for y in 0..64i16 {
            for x in 0..64i16 {
                let mut sum = 0u32;
                let mut gold = 0;
                let mut count = 0;
                for j in 0..S {
                    for i in 0..S {
                        let n = (y as usize * S + j) * W + x as usize * S + i;
                        let p = self.pixels[n];
                        if p.part == 0 {
                            continue;
                        }
                        count += 1;
                        if p.part == 10 {
                            gold += 1;
                        }
                        sum += p.value as u32;
                    }
                }
                let value = if count >= 4 {
                    (sum / count / 4 * 4).max(4)
                } else {
                    continue;
                };
                frame.push((
                    if gold > 0 {
                        (value << 16) | ((value * 3 / 4) << 8) | (value / 5)
                    } else {
                        value * 0x010101
                    },
                    Rectangle {
                        x,
                        y,
                        width: 1,
                        height: 1,
                    },
                ));
            }
        }
        frame.sort_unstable_by_key(|item| item.0);
        frame
    }
}
impl Cat {
    pub(super) fn overlay(&self, t: f32) -> Frame {
        let mut frame = self.draw(t);
        // Keep at least two empty rows between the cat and the fixed hotspot.
        let bottom = frame.iter().map(|(_, r)| r.y).max().unwrap_or(63);
        let offset_y = (16 + self.lag[1].round() as i16).min(HOT_Y - 6 - bottom);
        for (_, r) in &mut frame {
            r.x += 16 + self.lag[0].round() as i16;
            r.y += offset_y;
        }
        for y in -3..=3 {
            for x in -3..=3 {
                let d = x * x + y * y;
                if d <= 10 {
                    frame.push((
                        if d <= 4 { 0xffffff } else { 0x101010 },
                        Rectangle {
                            x: HOT_X + x,
                            y: HOT_Y + y,
                            width: 1,
                            height: 1,
                        },
                    ));
                }
            }
        }
        frame
    }
    pub(super) fn draw(&self, t: f32) -> Frame {
        let run = ((self.speed - 300.) / 500.).clamp(0., 1.);
        let progress = 1. - self.roll / 0.52;
        let curl = (progress * std::f32::consts::PI).sin().max(0.);
        let topple = (self.fallen * 4.).min(1.) * ((1.45 - self.fallen) * 5.).min(1.);
        let tuck = curl.max(self.nap).max(topple);
        let gait = (self.speed / 75.).min(1.) * (1. - tuck);
        let beat = self.phase.sin() * gait;
        let sit = self.sit * (1. - tuck);
        let bob = beat * beat * (1. + run * 2.) + 0.45 * (t * 3.).sin();
        let mut scene = Scene {
            pixels: vec![
                Sample {
                    z: -100.,
                    part: 0,
                    value: 0
                };
                W * W
            ],
            yaw: self.heading + topple * 0.32 * (t * 18.).sin(),
            tilt: -self.spin * self.roll / 0.52 * std::f32::consts::TAU
                + topple * 1.52
                + self.nap * 0.22,
            pitch: 0.19 + gait * 0.40,
        };
        let mut ball = |id: u8, x: f32, y: f32, z: f32, r: f32| {
            let face = id == 3 || id >= 10;
            let legs = (4..=7).contains(&id);
            let y = y + if face {
                tuck * 12.
            } else if legs {
                -tuck * (y - 6.) * 0.82
            } else {
                tuck * 3.
            };
            let z = z + if face { run * 2. } else { 0. };
            let x = x + if face { -tuck * 5. } else { 0. };
            let y = y + if id == 2 {
                sit * (4. - z * 0.66)
            } else if face {
                sit * (x * 0.10 * (t * 2.).sin() - 1.)
            } else {
                0.
            };
            scene.ball(id, x, y, z, r)
        };
        // Tail and trunk
        for i in 0..32 {
            let u = i as f32 / 31.;
            ball(
                1,
                -20. * (1. + self.tail * 3.).clamp(-1., 1.) * (u * 1.85).sin()
                    + u * 3. * (t * 3. + u).sin(),
                (6. - 19. * u * u - bob) * (1. - self.sit)
                    + self.sit * (16. + 2. * (t * 2. + u * 4.).sin()),
                -10. - (9. + 8. * self.tail.abs()) * u + self.sit * 22. * u * u,
                2.35 - u * 0.82,
            );
        }
        for i in 0..12 {
            let u = i as f32 / 11.;
            ball(2, 0., 5. - bob - u * 2., -8. + u * 13., 10.4 - u * 2.);
        }
        for side in [-1., 1.] {
            ball(2, side * 5.8, 8. + sit * 4. - bob, -6., 6.2 + sit * 1.7);
        }
        let head = -6. - bob;
        ball(3, 0., head, 7., 12.8);
        for (i, s) in [-1., 1.].into_iter().enumerate() {
            for j in 0..18 {
                let u = j as f32 / 17.;
                ball(
                    3,
                    s * (7. + 3.6 * u),
                    head - 6. - 11. * u,
                    6. + u * 2.,
                    6. - 5. * u,
                );
            }
            // Curve each iris along the head so it disappears naturally in profile.
            let open = (1. - self.nap * 1.5).clamp(0., 1.) * ((t % 4.3 - 4.15).abs() * 8.).min(1.);
            for n in 0..34 {
                let angle = n as f32 * std::f32::consts::TAU / 34.;
                let x = s * 5.35 + 3.05 * angle.cos();
                let y = -2.1 + 3.48 * angle.sin() * open;
                let z = 7. + (12.8f32.powi(2) - x * x - y * y).sqrt();
                ball(if open > 0.08 { 10 } else { 13 }, x, head + y, z, 0.84);
            }
            if open > 0.6 {
                ball(
                    12,
                    s * 5.35 - 1.,
                    head - 3.2,
                    7. + (12.8f32.powi(2) - (s * 5.35 - 1.).powi(2) - 3.2f32.powi(2)).sqrt(),
                    0.71,
                );
            }
            let progress = 1. - self.paws[i] / 0.22;
            let u = if progress < 0.31 {
                progress / 0.31
            } else {
                (1. - progress) / 0.69
            };
            let hit = u * u * (3. - 2. * u);
            for leg in 0..2 {
                let front = leg == 0;
                let phase = self.phase + if front { 0. } else { 2.25 + run * 0.8 };
                let stride = phase.sin() * gait * s;
                let lift = (phase.cos() * s).max(0.) * gait * (4. + run * 4.);
                let swipe = if front { hit.max(self.grip * 0.88) } else { 0. };
                let base = if front { 6. } else { -7. };
                let id = 4 + (i * 2 + leg) as u8;
                for j in 0..12 {
                    let u = j as f32 / 11.;
                    ball(
                        id,
                        s * (5.5 + u * (1. + swipe * (9. - self.grip * 3.))),
                        6. - bob + (12. + bob - lift - swipe * (31. - self.grip * 12.)) * u,
                        base + u * (stride * (4. + run * 5.) + swipe * 14.),
                        3.3 - u * 0.6,
                    );
                }
                ball(
                    id,
                    s * (6.5 + swipe * (9. - self.grip * 3.)),
                    18. - lift - swipe * (31. - self.grip * 12.),
                    base + stride * (4. + run * 5.) + swipe * 14. + 1.6,
                    3.8 + swipe,
                );
                for toe in [-1., 0., 1.] {
                    ball(
                        id,
                        s * (6.5 + swipe * (9. - self.grip * 3.)) + toe * 2.,
                        19. - lift - swipe * (31. - self.grip * 12.),
                        base + stride * (4. + run * 5.) + swipe * 14. + 4.4 - toe.abs() * 0.5,
                        1.64,
                    );
                }
            }
        }
        ball(15, 0., head - 0.35, 20., 1.08);
        scene.resolve()
    }
}
#[test]
fn poses() {
    for (i, (vx, vy, speed, paws)) in [
        (0., 0., 0., [0., 0.]),
        (-0.85, 0., 150., [0., 0.]),
        (1., -0.3, 900., [0., 0.]),
        (0., 0., 0., [0., 0.11]),
    ]
    .into_iter()
    .enumerate()
    {
        let c = Cat {
            heading: vx * 1.45 + 0.25,
            vx,
            vy,
            speed,
            paws,
            phase: 1.3,
            ..Default::default()
        };
        let mut data = vec![123u8; 4096];
        for (k, r) in c.draw(0.) {
            data[r.y as usize * 64 + r.x as usize] = k as u8;
        }
        assert!(data.iter().filter(|&&v| v != 123).count() > 200);
        if std::env::var_os("PREVIEW").is_some() {
            std::fs::write(format!("/tmp/pose{i}.gray"), data).unwrap();
        }
    }
}

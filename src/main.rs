use std::{
    thread::sleep,
    time::{Duration, Instant},
};
use x11rb::{
    connection::Connection,
    protocol::{
        shape::{self, ConnectionExt as _},
        xfixes::ConnectionExt as _,
        xproto::*,
        Event,
    },
    CURRENT_TIME, NONE,
};

type Frame = Vec<(u32, Rectangle)>;
mod model;

#[derive(Default)]
struct Cat {
    vx: f32,
    vy: f32,
    speed: f32,
    phase: f32,
    paws: [f32; 2],
    heading: f32,
    sit: f32,
    tail: f32,
    idle: f32,
    nap: f32,
    grip: f32,
    roll: f32,
    spin: f32,
    shake: f32,
    fallen: f32,
    sign: f32,
    lag: [f32; 2],
    held: [bool; 2],
}
impl Cat {
    fn press(&mut self, button: u32) {
        self.idle = 0.;
        match button {
            1 => self.paws[0] = 0.22,
            3 => self.paws[1] = 0.22,
            2 => self.paws = [0.22; 2],
            4 | 5 => {
                if self.roll <= 0. {
                    self.spin = if button == 4 { -1. } else { 1. };
                    self.roll = 0.52;
                }
            }
            _ => {}
        }
    }
    fn advance(&mut self, dx: f32, dy: f32, dt: f32, buttons: [bool; 2]) {
        let k = 1. - (-dt * 16.).exp();
        let v = (dx.hypot(dy) / dt).min(1800.);
        self.speed += (v - self.speed) * k;
        self.vx += ((dx / dt / 180.).clamp(-1., 1.) - self.vx) * k;
        self.vy += ((dy / dt / 180.).clamp(-1., 1.) - self.vy) * k;
        let moving = dx.hypot(dy) > 0.1;
        self.idle = if moving || buttons.contains(&true) {
            0.
        } else {
            self.idle + dt
        };
        self.nap += ((self.idle > 4.) as u8 as f32 - self.nap)
            * (1. - (-dt * if moving { 20. } else { 5. }).exp());
        self.grip += ((buttons.contains(&true) && (moving || self.grip > 0.2 || self.speed > 30.))
            as u8 as f32
            - self.grip)
            * k;
        self.roll = (self.roll - dt).max(0.);
        self.fallen = (self.fallen - dt).max(0.);
        self.shake = (self.shake - 3. * dt).max(0.);
        if dx.abs() / dt > 550. {
            if self.sign * dx < 0. {
                self.shake += 1.;
            }
            self.sign = dx.signum();
            if self.shake > 3.2 {
                self.fallen = 1.45;
                self.shake = 0.;
            }
        }
        for (l, d) in self.lag.iter_mut().zip([dx, dy]) {
            *l = ((*l - d) * (-dt * 19.).exp()).clamp(-14., 14.);
        }
        let target = if self.speed < 18. || self.grip > 0.25 || self.paws.iter().any(|v| *v > 0.) {
            0.25
        } else {
            self.vx.atan2(self.vy)
        };
        let delta = target - self.heading;
        self.heading += delta.sin().atan2(delta.cos()) * k;
        self.sit += ((self.idle > 0.38) as u8 as f32 - self.sit) * (1. - (-dt * 8.).exp());
        self.tail += (self.vx - self.tail) * (1. - (-dt * 6.).exp());
        self.phase += dt * std::f32::consts::TAU * (1.15 + self.speed / 185.).min(5.3);
        for i in 0..2 {
            self.paws[i] = if buttons[i] && !self.held[i] {
                0.22
            } else {
                (self.paws[i] - dt).max(0.)
            };
        }
        self.held = buttons;
    }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    if std::env::var("XDG_SESSION_TYPE").as_deref() == Ok("wayland")
        || std::env::var_os("WAYLAND_DISPLAY").is_some()
    {
        return Err("Pilih sesi X11 saat login.".into());
    }
    let (c, n) = x11rb::connect(None)?;
    let screen = &c.setup().roots[n];
    let root = screen.root;
    let atom = c.intern_atom(false, b"_PAWCURSOR_RUNNING")?.reply()?.atom;
    if c.get_selection_owner(atom)?.reply()?.owner != NONE {
        c.set_selection_owner(NONE, atom, CURRENT_TIME)?.check()?;
        return Ok(());
    }
    c.xfixes_query_version(4, 0)?.reply()?;
    c.shape_query_version()?.reply()?;
    let w = c.generate_id()?;
    let pix = c.generate_id()?;
    let gc = c.generate_id()?;
    c.create_pixmap(screen.root_depth, pix, root, 96, 96)?
        .check()?;
    c.create_gc(gc, pix, &CreateGCAux::new())?.check()?;
    c.create_window(
        screen.root_depth,
        w,
        root,
        0,
        0,
        96,
        96,
        0,
        WindowClass::INPUT_OUTPUT,
        screen.root_visual,
        &CreateWindowAux::new()
            .override_redirect(1)
            .background_pixmap(pix),
    )?
    .check()?;
    c.shape_rectangles(
        shape::SO::SET,
        shape::SK::INPUT,
        ClipOrdering::UNSORTED,
        w,
        0,
        0,
        &[],
    )?
    .check()?;
    c.set_selection_owner(w, atom, CURRENT_TIME)?.check()?;
    let start = Instant::now();
    let mut last = start;
    let mut cat = Cat::default();
    use x11rb::protocol::xinput::{self, ConnectionExt as _};
    if c.xinput_xi_query_version(2, 0)
        .ok()
        .and_then(|q| q.reply().ok())
        .is_some()
    {
        c.xinput_xi_select_events(
            root,
            &[xinput::EventMask {
                deviceid: 1,
                mask: vec![xinput::XIEventMask::RAW_BUTTON_PRESS],
            }],
        )?
        .check()?;
    }
    let mut prev = None;
    let mut frame = vec![];
    loop {
        while let Some(e) = c.poll_for_event()? {
            match e {
                Event::XinputRawButtonPress(b) => cat.press(b.detail),
                Event::SelectionClear(_) => return Ok(()),
                Event::Error(err) => return Err(format!("{err:?}").into()),
                _ => {}
            }
        }
        let p = c.query_pointer(root)?.reply()?;
        let pos = (p.root_x as i32, p.root_y as i32);
        let old = prev.unwrap_or(pos);
        let now = Instant::now();
        let dt = (now - last).as_secs_f32().clamp(0.001, 0.1);
        last = now;
        cat.advance(
            (pos.0 - old.0) as f32,
            (pos.1 - old.1) as f32,
            dt,
            [
                p.mask.contains(KeyButMask::BUTTON1),
                p.mask.contains(KeyButMask::BUTTON3),
            ],
        );
        let next = cat.overlay(start.elapsed().as_secs_f32());
        let key = |(k, r): &(u32, Rectangle)| (*k, r.x, r.y, r.width);
        if next.iter().map(key).ne(frame.iter().map(key)) {
            let mut color = None;
            let mut batch = vec![];
            for &(k, r) in &next {
                if color != Some(k) {
                    if !batch.is_empty() {
                        c.poly_fill_rectangle(pix, gc, &batch)?;
                        batch.clear();
                    }
                    c.change_gc(gc, &ChangeGCAux::new().foreground(k))?;
                    color = Some(k);
                }
                batch.push(r);
            }
            c.poly_fill_rectangle(pix, gc, &batch)?;
            let mask: Vec<_> = next.iter().map(|a| a.1).collect();
            c.shape_rectangles(
                shape::SO::SET,
                shape::SK::BOUNDING,
                ClipOrdering::UNSORTED,
                w,
                0,
                0,
                &mask,
            )?;
            c.clear_area(false, w, 0, 0, 96, 96)?;
            frame = next;
        }
        if prev != Some(pos) || p.mask.contains(KeyButMask::BUTTON3) {
            c.configure_window(
                w,
                &ConfigureWindowAux::new()
                    .x(pos.0 - i32::from(model::HOT_X))
                    .y(pos.1 - i32::from(model::HOT_Y))
                    .stack_mode(StackMode::ABOVE),
            )?;
        }
        if prev.is_none() {
            c.map_window(w)?.check()?;
            c.xfixes_hide_cursor(root)?.check()?;
        }
        prev = Some(pos);
        c.flush()?;
        sleep(Duration::from_millis(10).saturating_sub(now.elapsed()));
    }
}

#[test]
fn movement_and_paws() {
    let mut cat = Cat::default();
    for _ in 0..40 {
        cat.advance(-1., 0., 0.01, [false; 2]);
    }
    assert!(cat.vx < 0. && cat.speed < 110.);
    for _ in 0..40 {
        cat.advance(14., -6., 0.01, [false; 2]);
    }
    assert!(cat.speed > 800. && cat.vx > 0. && cat.vy < 0.);
    cat.advance(0., 0., 0.01, [true, false]);
    assert_eq!(cat.paws, [0.22, 0.]);
    for _ in 0..60 {
        cat.advance(0., 0., 0.01, [true, false]);
    }
    assert!(cat.speed < 1. && cat.paws[0] == 0.);
    cat.advance(0., 0., 0.01, [false, true]);
    assert_eq!(cat.paws, [0., 0.22]);
}

#[test]
fn demo() {
    let mut cat = Cat::default();
    let export = std::env::var_os("PREVIEW").is_some();
    for i in 0..330 {
        let dx = match i {
            10..=43 => 2.,
            44..=65 => -8.,
            106..=128 => 3.,
            162..=181 => {
                if i % 3 == 0 {
                    26.
                } else {
                    -26.
                }
            }
            _ => 0.,
        };
        let dy = if (44..=57).contains(&i) { -6. } else { 0. };
        match i {
            77 => cat.press(1),
            90 => cat.press(3),
            101 => cat.press(2),
            137 => cat.press(5),
            _ => {}
        }
        cat.advance(dx, dy, 1. / 30., [(106..=128).contains(&i), false]);
        match i {
            120 => assert!(cat.grip > 0.9),
            140 => assert!(cat.roll > 0.),
            181 => assert!(cat.fallen > 0.),
            329 => assert!(cat.nap > 0.9),
            _ => {}
        }
        if export {
            let mut buf = vec![190u8; 96 * 96 * 3];
            for (color, r) in cat.overlay(i as f32 / 30.) {
                assert!((0..96).contains(&r.x) && (0..96).contains(&r.y));
                let n = 3 * (r.y as usize * 96 + r.x as usize);
                buf[n..n + 3].copy_from_slice(&color.to_be_bytes()[1..]);
            }
            assert_eq!(buf[3 * (80 * 96 + 48)], 255);
            std::fs::write(format!("/tmp/m{i:03}.rgb"), buf).unwrap();
        }
    }
}

use super::*;

// Game/Effects/BrokeCageEffect.xml. Keep the simulation independent of FPS.
const SIDE: usize = 6;
const FRAME: usize = 160;
const LAST_ROW_Y: f32 = 800.; // frame 15 of the 3 x 6 sheet
const GRAVITY: f32 = 800.;
const LIMIT: f32 = 100.;
const FADE: f32 = 20.;
const FREQUENCY: f32 = 300.;

pub(crate) struct Debris {
    pub(super) age: f32,
    center: Vec2,
    level: usize,
    pieces: [Piece; SIDE * SIDE],
}

struct Piece {
    src: Rect,
    delay: f32,
    velocity: Vec2,
    spin: f32,
    life: f32,
}

impl Debris {
    pub(crate) fn new(level: u8, bt: u8, pos: Vec2, age: f32) -> Self {
        let edge = |i: usize| (i * FRAME / SIDE) as f32;
        let pieces = std::array::from_fn(|i| {
            let (x, y) = (i % SIDE, i / SIDE);
            let angle = rand::gen_range(-90_f32, 90.).to_radians();
            let spin = rand::gen_range(100., 300.);
            Piece {
                src: Rect::new(edge(x), LAST_ROW_Y + edge(y),
                    edge(x+1) - edge(x), edge(y+1) - edge(y)),
                delay: i as f32 / FREQUENCY,
                velocity: vec2(angle.sin(), -angle.cos()) * 150.,
                spin: if angle < 0. { -spin } else { spin },
                life: rand::gen_range(0.6, 1.1),
            }
        });
        Self { age, center: pos + cage_offset(bt), level: level.min(3) as usize, pieces }
    }

    fn pose(&self, piece: &Piece) -> Option<(Vec2, f32, f32)> {
        // Until launched each cell stays in place, preserving the intact frame.
        let t = (self.age - piece.delay).max(0.);
        let delta = piece.velocity*t + vec2(0., 0.5*GRAVITY*t*t);
        if t >= piece.life || delta.y >= LIMIT { return None; }
        let src = piece.src;
        let base = self.center - vec2(80.,80.) +
            vec2(src.x + src.w/2., src.y - LAST_ROW_Y + src.h/2.);
        Some((base + delta, (piece.spin*t).to_radians(), ((LIMIT-delta.y)/FADE).min(1.)))
    }

    pub(crate) fn visible(&self) -> bool {
        self.pieces.iter().any(|piece| self.pose(piece).is_some())
    }

    pub(super) fn draw(&self, v: &View, assets: &Assets) {
        for piece in &self.pieces {
            let Some((pos, rotation, alpha)) = self.pose(piece) else { continue; };
            let src = piece.src;
            draw_texture_ex(&assets.cage_break[self.level],
                v.px(pos.x - src.w/2.), v.py(pos.y - src.h/2.),
                Color::new(1.,1.,1.,alpha), DrawTextureParams {
                    source: Some(src), rotation,
                    dest_size: Some(vec2(src.w,src.h)*v.scale),
                    ..Default::default()
                });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debris_slices_last_break_frame_once_for_every_upgrade() {
        for level in 0..4 {
            let d = Debris::new(level, 3, vec2(400., 300.), 0.);
            assert_eq!(d.level, level as usize);
            assert_eq!(d.pieces.len(), 36);
            for (i, piece) in d.pieces.iter().enumerate() {
                let (pos, rot, alpha) = d.pose(piece).unwrap();
                assert_eq!((rot, alpha), (0., 1.));
                assert_eq!(piece.src.x, ((i%6)*160/6) as f32);
                assert_eq!(piece.src.y, 800. + ((i/6)*160/6) as f32);
                assert_eq!(pos.x, 320. + piece.src.x + piece.src.w/2.);
                assert_eq!(pos.y, 226. + (piece.src.y-800.) + piece.src.h/2.);
                assert!((0.6..=1.1).contains(&piece.life));
                assert!((100.0..=300.).contains(&piece.spin.abs()));
            }
            assert_eq!(d.pieces.iter().map(|p| p.src.w*p.src.h).sum::<f32>(), 25600.);
        }
    }

    #[test]
    fn debris_ballistic_motion_fade_and_removal() {
        let mut d = Debris::new(0, 0, vec2(400.,310.), 0.);
        let piece = &mut d.pieces[0];
        piece.velocity = vec2(0., -150.);
        piece.spin = 200.;
        piece.life = 1.;
        let start = d.pose(&d.pieces[0]).unwrap().0;
        d.age = 0.25;
        let (pos, rot, _) = d.pose(&d.pieces[0]).unwrap();
        assert_eq!(pos, start - vec2(0.,12.5));
        assert!((rot.to_degrees()-50.).abs() < 0.001);
        d.age = 0.7;
        let alpha = d.pose(&d.pieces[0]).unwrap().2;
        assert!(alpha > 0. && alpha < 1.);
        d.age = 0.75;
        assert!(d.pose(&d.pieces[0]).is_none());
    }

    #[test]
    fn debris_field_cage_expiry_uses_only_remaining_time() {
        let mut p = Profile::new();
        let mut g = Game::new(0, false, &p);
        g.stage = GameStage::Playing;
        let pos = vec2(400., 300.);
        g.products.push(Product { prod: Prod::CagedBear(4), pos, age: 9.875,
            flying: None, from: pos, dest: Dest::Depot });
        g.update(0.25, &mut p);
        assert_eq!(g.debris.len(), 1);
        assert!((g.debris[0].age - 0.125).abs() < 0.0001);
        assert_eq!(g.debris[0].center, vec2(400., 306.));
        g.update(1.25, &mut p);
        assert!(g.debris.is_empty());
    }
}

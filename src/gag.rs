use super::*;

// 15 gags configured in the web data/Gags.xml (checkAwards() loops 19,
// so the 4 absent slots are treated as found when checking award 3).
const S: f32 = 1.875;

pub(super) struct Art {
    texs: Vec<Texture2D>,
}

// (file, virtual centre x, y, logical w, h, cols, rows)
const DEFS: [(&str, f32, f32, f32, f32, f32, f32); 15] = [
    ("wall_bear", 293.0, 300.0, 76.0, 54.0, 2.0, 12.0),
    ("side_white_bear", 765.0, 450.0, 90.0, 70.0, 2.0, 12.0),
    ("top_white_bear", 512.0, 72.0, 98.0, 78.0, 2.0, 12.0),
    ("hatch_bear", 400.0, 300.0, 70.0, 42.0, 1.0, 23.0),
    ("knitting_chicken", 350.0, 330.0, 36.0, 30.0, 1.0, 24.0),
    ("playing_pig", 560.0, 380.0, 54.0, 58.0, 1.0, 16.0),
    ("saltatory_cow", 430.0, 370.0, 92.0, 78.0, 2.0, 12.0),
    ("saltatory_ostrich", 610.0, 300.0, 40.0, 68.0, 2.0, 12.0),
    ("running_cat", 300.0, 420.0, 86.0, 78.0, 2.0, 8.0),
    ("map_panda", 625.0, 500.0, 98.0, 64.0, 2.0, 12.0),
    ("map_chicken", 820.0, 300.0, 68.0, 96.0, 3.0, 8.0),
    ("map_cow", 400.0, 500.0, 88.0, 100.0, 3.0, 8.0),
    ("map_cat_pig", 420.0, 450.0, 88.0, 96.0, 2.0, 8.0),
    ("map_cat_chicken", 380.0, 410.0, 118.0, 56.0, 2.0, 12.0),
    ("map_ostrich", 288.0, 500.0, 62.0, 100.0, 3.0, 8.0),
];

pub(super) const COUNT: usize = 15;

impl Art {
    pub(super) async fn load() -> Self {
        let mut texs = Vec::new();
        for d in DEFS {
            texs.push(tx(&format!("assets/web/gags/{}.png", d.0)).await);
        }
        Self { texs }
    }
}

pub(super) fn center(i: usize) -> Vec2 {
    vec2(DEFS[i].1, DEFS[i].2)
}

pub(super) fn hit(i: usize, m: Vec2) -> bool {
    let d = &DEFS[i];
    let r = (d.3.max(d.4) * S * 0.42).max(38.0);
    m.distance(center(i)) < r
}

pub(super) fn draw(v: &View, a: &Assets, i: usize, t: f32) {
    let d = &DEFS[i];
    let tex = &a.gag.texs[i];
    let cols = d.5;
    let rows = d.6;
    let total = (cols * rows) as usize;
    let cell = (t * 9.0) as usize % total;
    let col = (cell as f32) % cols;
    let row = ((cell as f32) / cols).floor();
    let cw = tex.width() / cols;
    let ch = tex.height() / rows;
    let w = d.3 * S;
    let h = d.4 * S;
    let c = center(i);
    v.tex_ex(
        tex,
        c.x - w / 2.0,
        c.y - h / 2.0,
        w,
        h,
        Some(Rect { x: col * cw, y: row * ch, w: cw, h: ch }),
        false,
        WHITE,
    );
}

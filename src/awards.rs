use super::*;

const S: f32 = 1.875; // web 480x320 -> 900x600

// addAwardIcon() positions in the web 480x320 stage, halved asset sizes.
// (logical x, y, width, height)
const POS: [(f32, f32, f32, f32); 19] = [
    (161.0, 252.0, 45.0, 85.0),   // all_levels
    (332.0, 252.0, 81.0, 84.0),   // all_levels_gold
    (243.0, 139.0, 90.0, 115.0),  // all_awards
    (46.0, 64.0, 45.0, 66.0),     // all_gags
    (432.0, 60.0, 30.0, 75.0),    // all_upgrades
    (237.0, 238.0, 47.0, 62.0),   // slowly
    (46.0, 246.0, 48.0, 87.0),    // 10_levels
    (417.0, 253.0, 44.0, 92.0),   // all_depot
    (340.5, 165.0, 50.0, 82.0),   // without_click
    (53.0, 152.0, 60.0, 80.0),    // all_bears
    (448.0, 155.0, 38.0, 86.0),   // without_hint
    (105.0, 217.0, 48.0, 75.0),   // millione
    (111.0, 58.0, 67.0, 70.0),    // all_endless
    (307.0, 78.0, 51.0, 87.0),    // all_houses_endless
    (369.0, 51.0, 64.0, 52.0),    // all_animals_endless
    (110.0, 139.0, 49.0, 76.0),   // best_time
    (391.0, 138.0, 45.0, 91.0),   // 300_products
    (169.0, 152.0, 30.0, 100.0),  // flying_product
    (186.0, 69.0, 74.0, 78.0),    // fast_product
];

const DESCRIPTION: [&str; 19] = [
    "For beating\nevery level.",
    "For earning a Gold ranking on every level.",
    "For collecting\nevery award.",
    "For finding\nevery gag.",
    "For purchasing\nevery upgrade.",
    "For deliberation.",
    "For beating 10\nlevels without\nlosing a single animal.",
    "For filling every\nslot in the warehouse.",
    "For completing a\nlevel without tapping\nany products or bears.",
    "For catching every\nbear on a level\nusing dogs.",
    "For completing a level\nwithout using any tips.",
    "For saving\none million coins!",
    "For making every\npossible purchase in\na Survival game.",
    "For protecting houses\nfrom bears during\na Survival game.",
    "For protecting your\nanimals from bears\nduring a Survival game.",
    "For completing\nthe level in\nrecord time.",
    "For collecting\n300 products.",
    "For catching\nfalling products.",
    "For expedient production.",
];

const RECEIVED: [&str; 19] = [
    "Congratulations!You've\nbeaten every level!",
    "Congratulations!You've\nearned a Gold ranking\non every level!",
    "Congratulations!You've\ncollected every award!",
    "Congratulations!You've\nfound every gag!",
    "Congratulations!You've\npurchased every upgrade!",
    "Congratulations!You've\nbeen playing this\nlevel for over\n30 minutes!",
    "Congratulations!You've\nbeaten 10 levels\nwithout losing\na single animal!",
    "Congratulations!You've\ncollected every possible\nproduct and animal!",
    "Congratulations!You\ncompleted the level\nwithout tapping any\nproducts or bears!",
    "Congratulations!Dogs\ncaught every bear\non the level!",
    "Congratulations!You\ncompleted a level\nwithout using any tips!",
    "Congratulations!You've\nsaved one million coins!",
    "Congratulations!You made\nevery possible purchase\nfor a Survival game!",
    "Congratulations!You've\nsuccessfully protected\nhouses from bears\nfor over 60 minutes!",
    "Congratulations!You've\nsuccessfully protected\nyour animals from\nbears for 30 minutes!",
    "Congratulations!You\ncompleted the level\nin record time!",
    "Congratulations!You\nhave collected\n300 products!",
    "Congratulations!You've\ncaught seven products\nin a row!",
    "Congratulations!You\nfilled 2 buildings\nto capacity\nduring production!",
];

pub(super) struct Art {
    back: Texture2D,
    lights: Vec<Texture2D>,
    tip: Texture2D,
    popup: Texture2D,
    rewards: Vec<Texture2D>,
}

impl Art {
    pub(super) async fn load() -> Self {
        let mut lights = Vec::new();
        let mut rewards = Vec::new();
        for i in 0..19 {
            lights.push(tx(&format!("assets/web/awards/award_light{}.png", i)).await);
            rewards.push(tx(&format!("assets/web/awards/award{}.png", i)).await);
        }
        Self {
            back: tx("assets/web/awards/back_award_2.png").await,
            lights,
            tip: tx("assets/web/help/tips_simple.png").await,
            popup: tx("assets/web/awards/back_new_award.png").await,
            rewards,
        }
    }
}

// showAward(e): back_new_award 169x217 at stage centre; award{e} TilesSprite
// at (0,-40) with 12 animation cells (2 layers x 6 frames); text at (0,35);
// button_6 Ok at (0,90).
pub(super) fn popup_ok_rect() -> Rect {
    results::button_rect(400.0, 300.0 + 90.0 * S)
}

pub(super) fn draw_popup(v: &View, a: &Assets, idx: usize, t: f32, mouse: Vec2) {
    let art = &a.awards;
    let pw = 169.0 * S;
    let ph = 217.0 * S;
    v.tex(&art.popup, 400.0 - pw / 2.0, 300.0 - ph / 2.0, pw, ph);
    // TilesSprite: image is 2 layers wide, 6 frames high; play all 12 cells
    // (animDelay=3 frames at ~25 fps -> 0.12 s per cell), stop on the last.
    let tex = &art.rewards[idx];
    let cell = usize::from((t / 0.12) as usize).min(11);
    let cols = 2.0;
    let rows = 6.0;
    let cw = tex.width() / cols;
    let ch = tex.height() / rows;
    let col = (cell % 2) as f32;
    let row = (cell / 2) as f32;
    let w = 80.0 * S;
    let h = 126.0 * S;
    let cx = 400.0;
    let cy = 300.0 - 40.0 * S;
    v.tex_ex(
        tex,
        cx - w / 2.0,
        cy - h / 2.0,
        w,
        h,
        Some(Rect { x: col * cw, y: row * ch, w: cw, h: ch }),
        false,
        WHITE,
    );
    let lines: Vec<&str> = RECEIVED[idx].lines().map(|l| l.trim()).collect();
    let cy_text = 300.0 + 35.0 * S;
    let start = cy_text - (lines.len() as f32 - 1.0) * 12.0;
    for (li, line) in lines.iter().enumerate() {
        results::web_text(
            v,
            a.results.futura.as_ref(),
            line,
            400.0,
            start + li as f32 * 24.0,
            17.0,
            WHITE,
            None,
        );
    }
    results::button(v, a, 400.0, 300.0 + 90.0 * S, "Ok", true, mouse, false);
}

pub(super) fn ok_rect() -> Rect {
    results::button_rect(400.0, 295.0 * S)
}

pub(super) fn hit_icon(p: &Profile, m: Vec2) -> Option<usize> {
    for i in 0..19 {
        if !award_unlocked(i, p) {
            continue;
        }
        let (x, y, w, h) = POS[i];
        let cx = x * S - 50.0;
        let cy = y * S;
        if in_rect(m, cx - w * S / 2.0, cy - h * S / 2.0, w * S, h * S) {
            return Some(i);
        }
    }
    None
}

pub(super) fn draw(v: &View, a: &Assets, p: &Profile, hint: Option<usize>, mouse: Vec2) {
    let art = &a.awards;
    // back_award_2 480x320 logical at stage centre.
    v.tex(&art.back, -50.0, 0.0, 900.0, 600.0);
    // textBold(0,-140,...,20,e,2,"bold","#8B4513",null,.5) relative to back.
    let stroke = Color::new(139. / 255., 69. / 255., 19. / 255., 1.);
    results::web_text(
        v,
        a.results.bold.as_ref(),
        "Awards",
        400.0,
        20.0 * S,
        20.0 * S,
        WHITE,
        Some((stroke, 1.6)),
    );
    for i in 0..19 {
        if !award_unlocked(i, p) {
            continue;
        }
        let (x, y, w, h) = POS[i];
        let cx = x * S - 50.0;
        let cy = y * S;
        v.tex(
            &art.lights[i],
            cx - w * S / 2.0,
            cy - h * S / 2.0,
            w * S,
            h * S,
        );
    }
    // buttons/button_6 at stage (240,295).
    results::button(v, a, 400.0, 295.0 * S, "Ok", true, mouse, false);

    // addAwardIcon() click: help/tips_simple at (clamp(x,75,405), y) with
    // the award description.
    if let Some(i) = hint {
        let (x, y, _, _) = POS[i];
        let cx = x.clamp(75.0, 405.0) * S - 50.0;
        let cy = y * S;
        let hw = 145.0 * S;
        let hh = 104.0 * S;
        v.tex(&art.tip, cx - hw / 2.0, cy - hh / 2.0, hw, hh);
        let lines: Vec<&str> = DESCRIPTION[i].lines().collect();
        let start = cy - (lines.len() as f32 - 1.0) * 12.0 + 6.0;
        for (li, line) in lines.iter().enumerate() {
            results::web_text(
                v,
                a.results.futura.as_ref(),
                line.trim(),
                cx,
                start + li as f32 * 24.0,
                17.0,
                WHITE,
                None,
            );
        }
    }
}

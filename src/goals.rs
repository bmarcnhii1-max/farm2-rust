use super::*;

pub(super) struct Art {
    pub(super) field: Texture2D,
    sheet: Texture2D,
}

impl Art {
    pub(super) async fn load() -> Self {
        Self {
            field: tx("assets/goals_field.png").await,
            sheet: tx("assets/goals_sheet.png").await,
        }
    }
}

// The web frame is 900px wide, centred on x=400 in game coordinates.
pub(super) fn value(v: &View, text: &str, x: f32, y: f32, size: f32, color: Color) {
    let shadow = Color::new(0.20, 0.09, 0.01, 0.8);
    v.text_c(text, x + 1., y + 1.5, size, shadow);
    v.text_c(text, x, y, size, color);
}

pub(super) fn draw(v: &View, a: &Assets, g: &Game, mouse: Vec2) {
    let d = g.def();
    clear_background(BLACK);
    v.tex(&a.goals.field, -50., 0., 900., 600.);
    hud::draw(v, a, g, mouse, 0., false);
    if !g.endless {
        v.tex(&a.goals.sheet, -50., 0., 900., 600.);
        for (i, (kind, count)) in d.goals.iter().enumerate() {
            let y = 261. + 46.6 * i as f32;
            draw_goal_icon(v, a, kind, 266., y - 18., 32.);
            value(v, &count.to_string(), 338., y, 20., WHITE);
        }
        rewards(v, d);
    } else {
        a.front.sheet(v, 400.);
        value(v, "Endless", 400., 149., 33., WHITE);
        v.text_c("Collect as many eggs as you can!", 400., 300., 17., BROWN);
    }
    let r = GOALS_OK;
    let frame = usize::from(in_rect(mouse, r.x, r.y, r.w, r.h));
    v.frame(
        &a.middlebutton,
        4.,
        1.,
        frame,
        r.x - 4.,
        r.y - 5.,
        r.w + 8.,
        r.h + 10.,
        WHITE,
    );
    v.text_c("Ok", 400., 466., 19., WHITE);
}

fn rewards(v: &View, d: &LevelDef90) {
    value(v, &d.prize.to_string(), 466., 260., 20., WHITE);
    for (time, bonus, y, color) in [
        (d.gold, d.gold_prize, 332., YELLOW),
        (d.silver, d.silver_prize, 389., WHITE),
    ] {
        value(v, &fmt_time(time), 438., y, 19., color);
        value(v, &bonus.to_string(), 523., y - 21., 20., color);
    }
}

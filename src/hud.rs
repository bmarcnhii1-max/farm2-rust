use super::*;

const S: f32 = 1.875; // web 480x320 -> 900x600
pub(super) const HUD_KINDS: [Kind; 6] = [
    Kind::Chicken, Kind::Pig, Kind::Cow, Kind::Dog, Kind::Cat, Kind::Ostrich,
];

pub(super) struct Art {
    bottom: Texture2D,
    buybar: Texture2D,
    goalpanel: Texture2D,
    clock: Texture2D,
    strip: Texture2D,
    road: Texture2D,
    btn_screen: Texture2D,
    btn_menu: Texture2D,
    buys: [Texture2D; 6],
    numbers_gold: Texture2D,
    numbers_silver: Texture2D,
    coin: Texture2D,
    icons: HashMap<&'static str, Texture2D>,
}

const ICON_NAMES: [&str; 29] = [
    "bear1", "bear2", "bear3", "bear4", "butter", "cake", "cheese",
    "cheese_ferment", "chicken", "cow", "dress", "dried_egg", "egg", "fan",
    "feather", "flourycake", "hat", "hat_feather", "meat", "meatpacket",
    "meatspice", "milk", "ostrich", "packet", "pig", "powder", "sourcream",
    "steak", "textile",
];

impl Art {
    pub(super) async fn load() -> Self {
        let mut icons = HashMap::new();
        for name in ICON_NAMES {
            icons.insert(name, tx(&format!("assets/web/depot_icon_{}.png", name)).await);
        }
        Self {
            bottom: tx("assets/web/hud_bottom.png").await,
            buybar: tx("assets/web/hud_buybar.png").await,
            goalpanel: tx("assets/web/hud_goalpanel.png").await,
            clock: tx("assets/web/hud_clock.png").await,
            strip: tx("assets/web/hud_strip.png").await,
            road: tx("assets/web/hud_road.png").await,
            btn_screen: tx("assets/web/hud_btn_screen.png").await,
            btn_menu: tx("assets/web/hud_btn_menu.png").await,
            buys: [
                tx("assets/web/hud_buy_chicken.png").await,
                tx("assets/web/hud_buy_pig.png").await,
                tx("assets/web/hud_buy_cow.png").await,
                tx("assets/web/hud_buy_dog.png").await,
                tx("assets/web/hud_buy_cat.png").await,
                tx("assets/web/hud_buy_ostrich.png").await,
            ],
            numbers_gold: tx("assets/web/numbers_gold.png").await,
            numbers_silver: tx("assets/web/numbers_silver.png").await,
            coin: tx("assets/web/gold_coin.png").await,
            icons,
        }
    }
}

// numbers_gold / numbers_silver: 12 vertical frames 8x10 logical (16x20 px at 2x).
// Matches SimpleText.write(): advance=(width+charSpacing)*scale, the width
// includes the spacing after the last glyph, and align centre adds width/2.
// align: 0 left, 1 right, 2 centre. x is the virtual anchor, cy the glyph centre.
// numbers_gold digits for callers outside hud (endless HousePlace prices).
pub(super) fn gold_digits(v: &View, a: &Assets, text: &str, x: f32, cy: f32, scale: f32, spacing: f32, align: u8) {
    digits(v, &a.hud.numbers_gold, text, x, cy, scale, spacing, align);
}

pub(super) fn digits(v: &View, tex: &Texture2D, text: &str, x: f32, cy: f32, scale: f32, spacing: f32, align: u8) {
    let cw = 8.0 * S * scale;
    let ch = 10.0 * S * scale;
    let adv = (8.0 + spacing) * S * scale;
    let n = text.chars().count() as f32;
    if n == 0. {
        return;
    }
    let first = match align {
        0 => x,
        1 => x - n * adv,
        _ => x - n * adv / 2.0 + 4.0 * S * scale,
    };
    for (i, c) in text.chars().enumerate() {
        let idx = match c {
            '0'..='9' => c as usize - '0' as usize,
            '+' => 10,
            ':' => 11,
            _ => continue,
        };
        let cx = first + i as f32 * adv;
        v.frame(tex, 1., 12., idx, cx - cw / 2.0, cy - ch / 2.0, cw, ch, WHITE);
    }
}

fn buy_center(i: usize) -> Vec2 {
    // GameUI.xml positions, used directly on the 480x320 stage: x=15+29.5*i, y=.533*34
    vec2((15.0 + 29.5 * i as f32) * S - 50.0, 0.533 * 34.0 * S)
}

pub(super) fn animal_hit(i: usize, m: Vec2) -> bool {
    let c = buy_center(i);
    in_rect(m, c.x - 15.0 * S, c.y - 16.0 * S, 30.0 * S, 32.0 * S)
}

fn screen_center(i: usize) -> Vec2 {
    // btn_big_screen at (35,300), btn_menu at (75,300) stage logical.
    vec2(if i == 0 { 35.0 } else { 75.0 } * S - 50.0, 300.0 * S)
}

pub(super) fn hit_button(i: usize, m: Vec2) -> bool {
    let c = screen_center(i);
    let (w, h) = (26.0 * S, 24.0 * S);
    in_rect(m, c.x - w / 2.0, c.y - h / 2.0, w, h)
}

pub(super) struct UpgradeButton {
    pub slot: usize,
    pub money: bool, // false = star opening, true = money upgrade
    pub cost: i32,
    pub pos: Vec2,
}

// Endless upgrade buttons: 4 tools (Well, Depot, Truck, Plane) and placed
// houses. After the star opening the button becomes a money upgrade
// (game.js starUp.onmouseup -> up.visible=true).
pub(super) fn star_buttons(g: &Game) -> Vec<UpgradeButton> {
    let mut out = Vec::new();
    if !g.endless { return out; }
    let tools = [vec2(415., 228.), vec2(363., 440.), vec2(213., 462.), vec2(522., 448.)];
    for (slot, pos) in tools.into_iter().enumerate() {
        if let Some((cost, money)) = g.upgrade_button_cost(slot) {
            out.push(UpgradeButton { slot, money, cost, pos });
        }
    }
    for h in &g.houses {
        let slot = 4 + h.kind as usize;
        if out.iter().any(|b| b.slot == slot) { continue; }
        if let Some((cost, money)) = g.upgrade_button_cost(slot) {
            let pos = SPOTS[h.spot] + vec2(0., -120. - h.drop * 220.);
            out.push(UpgradeButton { slot, money, cost, pos });
        }
    }
    out
}

pub(super) fn depot_key(g: &GoalKind) -> &'static str {
    match g {
        GoalKind::Money => "coin",
        GoalKind::Prod(p) => match p {
            Prod::Egg => "egg",
            Prod::DriedEggs => "dried_egg",
            Prod::Cake => "cake",
            Prod::FlouryCake => "flourycake",
            Prod::Meat => "meat",
            Prod::Sirloin => "steak",
            Prod::Bacon => "meatspice",
            Prod::Packet => "meatpacket",
            Prod::Milk => "milk",
            Prod::SourCream => "sourcream",
            Prod::Butter => "butter",
            Prod::Cheese => "cheese",
            Prod::Plume => "feather",
            Prod::Fan => "fan",
            Prod::PlumedHat => "hat_feather",
            Prod::CarnivalDress => "dress",
            Prod::Flour => "powder",
            Prod::MeatPack => "packet",
            Prod::CheeseFerment => "cheese_ferment",
            Prod::Hat => "hat",
            Prod::Textile => "textile",
            Prod::CagedBear(t) => match t {
                1 => "bear1",
                2 => "bear2",
                3 => "bear3",
                _ => "bear4",
            },
        },
        GoalKind::Animals(k) => match k {
            Kind::Chicken => "chicken",
            Kind::Pig => "pig",
            Kind::Cow => "cow",
            Kind::Ostrich => "ostrich",
            Kind::Dog => "chicken",
            Kind::Cat => "pig",
        },
        GoalKind::CagedBear(t) => match t {
            1 => "bear1",
            2 => "bear2",
            3 => "bear3",
            _ => "bear4",
        },
    }
}

fn goal_icon(v: &View, art: &Art, goal: &GoalKind, cx: f32, cy: f32) {
    if matches!(goal, GoalKind::Money) {
        let sz = 16.0 * S * 0.8;
        v.frame(&art.coin, 1., 16., 3, cx - sz / 2.0, cy - sz / 2.0, sz, sz, WHITE);
    } else if let Some(tex) = art.icons.get(depot_key(goal)) {
        let sz = 21.0 * S * 0.8;
        v.tex(tex, cx - sz / 2.0, cy - sz / 2.0, sz, sz);
    }
}

// Game Field HUD exactly as GameField.addUI(): coordinates are the web
// 480x320 stage scaled to 900x600, converted to virtual x = web x - 50.
pub(super) fn draw(v: &View, a: &Assets, g: &Game, mouse: Vec2, t: f32, playing: bool) {
    let art = &a.hud;
    // top-left buy bar: 179x33 logical, correctPosition -> x=0.6*178-0.1*179
    let bar_w = 179.0 * S;
    let bar_h = 33.0 * S;
    let bar_x = (0.6 * 178.0 - 0.1 * 179.0) * S;
    v.tex(&art.buybar, bar_x - bar_w / 2.0, 0.533 * 32.0 * S - bar_h / 2.0, bar_w, bar_h);

    let d = g.def();
    for i in 0..6 {
        let kind = HUD_KINDS[i];
        let price = kind.price();
        let affordable = g.money >= price;
        let c = buy_center(i);
        let frame = if !affordable {
            3
        } else if playing && animal_hit(i, mouse) {
            1
        } else {
            0
        };
        let w = 30.0 * S;
        let h = 32.0 * S;
        v.frame(&art.buys[i], 1., 4., frame, c.x - w / 2.0, c.y - h / 2.0, w, h, WHITE);
    }

    // top-right road/minimap: ui_level/road 155x41 logical.
    // addMiniMap: x=.6*647 + .1*155 = 403.7, y=.533*36.
    let road_w = 155.0 * S;
    let road_h = 41.0 * S;
    let road_cx = 403.7 * S - 50.0;
    let road_cy = 0.533 * 36.0 * S;
    v.tex(&art.road, road_cx - road_w / 2.0, road_cy - road_h / 2.0, road_w, road_h);
    // coin at (360,13) logical, money numbers centre (360,27) logical.
    let coin = 16.0 * S;
    let coin_cx = 360.0 * S - 50.0;
    let coin_cy = 13.0 * S;
    let cf = (t * 16.0) as usize % 16;
    v.frame(&art.coin, 1., 16., cf, coin_cx - coin / 2.0, coin_cy - coin / 2.0, coin, coin, WHITE);
    digits(v, &art.numbers_gold, &g.money.to_string(), 360.0 * S - 50.0, 27.0 * S, 1.0, -2.0, 2);
    if matches!(g.car_state, CarState::Away | CarState::Returning) {
        // 0x4eb8c0 + UI/Car/Minimap.xml: FarmPos "630 55" -> MarketPos "775 55"
        // on the first half of HorsePeriod and back on the second half.
        let prog = 1.0 - (2.0 * g.car_timer / g.car_period - 1.0).abs();
        let cx = CAR_FARM.x + prog * (CAR_MARKET.x - CAR_FARM.x);
        draw_car_marker(v, a, vec2(cx, CAR_FARM.y), 30.0);
    }
    crate::avia::draw_flight(v, a, g);

    // wooden bottom bar 480x64 logical at stage (240,288).
    v.tex(&art.bottom, -50.0, 288.0 * S - 32.0 * S, 480.0 * S, 64.0 * S);
    // fullscreen / menu buttons (26x24 logical, 4 frames).
    for i in 0..2 {
        let c = screen_center(i);
        let tex = if i == 0 { &art.btn_screen } else { &art.btn_menu };
        let w = 26.0 * S;
        let h = 24.0 * S;
        let frame = if playing && hit_button(i, mouse) { 1 } else if i == 1 && !playing { 3 } else { 0 };
        v.frame(tex, 1., 4., frame, c.x - w / 2.0, c.y - h / 2.0, w, h, WHITE);
    }

    // bottom-right goals panel: but_panel 144x62 logical at stage (408,289).
    let gp_w = 144.0 * S;
    let gp_h = 62.0 * S;
    let gp_cx = 408.0 * S - 50.0;
    let gp_cy = 289.0 * S;
    v.frame(&art.goalpanel, 1., 3., 0, gp_cx - gp_w / 2.0, gp_cy - gp_h / 2.0, gp_w, gp_h, WHITE);

    // goals created by addGoal(): centre (357+35*s, 273) logical, scale .8.
    let rows: Vec<(GoalKind, i32, i32)> = if g.endless {
        g.endless_goals.iter().map(|goal| (goal.0, g.endless_goal_current(goal), goal.1)).collect()
    } else {
        d.goals.iter().map(|goal| (goal.0, g.goal_current(goal), goal.1)).collect()
    };
    for (i, (kind, cur, max)) in rows.iter().enumerate() {
        let cx = (357.0 + 35.0 * i as f32) * S - 50.0;
        let cy = 273.0 * S;
        goal_icon(v, art, kind, cx, cy);
        // numbersGold(value, -2,20,.9, parent, 1 right), slash Futura 9 at (-2,20),
        // numbersSilver(max, 4,20,.9, parent, 0 left, -3).
        let val_y = cy + 20.0 * S;
        digits(v, &art.numbers_gold, &(*cur).max(0).to_string(), cx - 2.0 * S, val_y, 0.9, -2.0, 1);
        results::web_text(
            v,
            a.results.futura.as_ref(),
            "/",
            cx - 2.0 * S,
            val_y,
            9.0 * S,
            WHITE,
            None,
        );
        digits(v, &art.numbers_silver, &(*max).max(0).to_string(), cx + 4.0 * S, val_y, 0.9, -3.0, 0);
    }

    // timer row (normal levels): play_clock (-50,20), play_strip (30,20),
    // timePass silver numbers (-15,20) centre, gold time (30,20) centre.
    let row_y = gp_cy + 20.0 * S;
    if g.endless {
        let star_w = 20.0 * 0.8 * S;
        let star_h = 18.0 * 0.8 * S;
        let sx = gp_cx + 40.0 * S;
        v.tex(&a.results.star, sx - star_w / 2.0, row_y - star_h / 2.0, star_w, star_h);
        digits(v, &art.numbers_silver, &format!("{}", g.endless_stars), gp_cx - 15.0 * S, row_y, 1.2, -2.0, 2);
    } else {
        let clock_w = 12.0 * S;
        let clock_h = 14.0 * S;
        let ccx = gp_cx - 50.0 * S;
        v.tex(&art.clock, ccx - clock_w / 2.0, row_y - clock_h / 2.0, clock_w, clock_h);
        let strip_w = 38.0 * S;
        let strip_h = 16.0 * S;
        let scx = gp_cx + 30.0 * S;
        v.tex(&art.strip, scx - strip_w / 2.0, row_y - strip_h / 2.0, strip_w, strip_h);
        digits(v, &art.numbers_silver, &fmt_time(g.time), gp_cx - 15.0 * S, row_y, 0.9, -2.0, 2);
        digits(v, &art.numbers_gold, &fmt_time(d.gold), scx, row_y, 0.9, -2.0, 2);
    }
    if g.endless && playing {
        for b in star_buttons(g) {
            let pos = b.pos;
            let (w, h) = (90.0, 28.0);
            let afford = if b.money { g.money >= b.cost } else { g.endless_stars >= b.cost };
            let bg = if b.money {
                if afford { Color::new(0.2, 0.55, 0.3, 0.95) } else { Color::new(0.45, 0.45, 0.5, 0.9) }
            } else if afford { Color::new(0.2, 0.5, 0.9, 0.95) } else { Color::new(0.45, 0.45, 0.5, 0.9) };
            v.rect(pos.x - w / 2.0, pos.y - h / 2.0, w, h, bg);
            v.rect_lines(pos.x - w / 2.0, pos.y - h / 2.0, w, h, 1.5, WHITE);
            if b.money {
                let cs = 16.0;
                v.frame(&art.coin, 1., 16., 3, pos.x - 38.0, pos.y - cs / 2.0, cs, cs, WHITE);
            } else {
                v.tex(&a.results.star, pos.x - 38.0, pos.y - 11.0, 22.0, 20.0);
            }
            digits(v, &art.numbers_gold, &b.cost.to_string(), pos.x + 6.0, pos.y, 0.9, -2.0, 2);
        }
    }
}

fn draw_car_marker(v: &View, a: &Assets, at: Vec2, size: f32) {
    v.tex_ex(&a.car, at.x - size / 2.0, at.y - size / 2.0, size, size, None, true, WHITE);
}

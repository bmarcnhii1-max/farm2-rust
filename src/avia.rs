use super::*;

const S: f32 = 1.875;

pub(super) struct Art {
    back: Texture2D,
    menu: Texture2D,
    planes: [Texture2D; 4],
    boxes: [Texture2D; 4],
    cancel: Texture2D,
    ok: Texture2D,
    button3: Texture2D,
    coin: Texture2D,
    numbers: Texture2D,
    numbers_gold: Texture2D,
    box_icons: [Texture2D; 5],
    mini_planes: [Texture2D; 4],
    parachute: Texture2D,
}

impl Art {
    pub(super) async fn load() -> Self {
        Self {
            back: tx("assets/web/avia/avia_back_avia.png").await,
            menu: tx("assets/web/avia/avia_avia_menu.png").await,
            planes: [
                tx("assets/web/avia/avia_avia_menu_plane1.png").await,
                tx("assets/web/avia/avia_avia_menu_plane2.png").await,
                tx("assets/web/avia/avia_avia_menu_plane3.png").await,
                tx("assets/web/avia/avia_avia_menu_plane4.png").await,
            ],
            boxes: [
                tx("assets/web/avia/avia_avia_box1.png").await,
                tx("assets/web/avia/avia_avia_box2.png").await,
                tx("assets/web/avia/avia_avia_box3.png").await,
                tx("assets/web/avia/avia_avia_box4.png").await,
            ],
            cancel: tx("assets/web/avia/buttons_button_no.png").await,
            ok: tx("assets/web/avia/buttons_button_ok.png").await,
            button3: tx("assets/web/avia/buttons_button_3.png").await,
            coin: tx("assets/web/depot_menu_coin1.png").await,
            numbers: tx("assets/web/avia/depot_depot_menu_numbers.png").await,
            numbers_gold: tx("assets/web/numbers_gold.png").await,
            box_icons: [
                tx("assets/web/avia_box_powder.png").await,
                tx("assets/web/avia_box_meatpacket.png").await,
                tx("assets/web/avia_box_cheese_ferment.png").await,
                tx("assets/web/avia_box_hat.png").await,
                tx("assets/web/avia_box_textile.png").await,
            ],
            mini_planes: [
                tx("assets/web/mini_plane1.png").await,
                tx("assets/web/mini_plane2.png").await,
                tx("assets/web/mini_plane3.png").await,
                tx("assets/web/mini_plane4.png").await,
            ],
            parachute: tx("assets/web/parachute.png").await,
        }
    }
}

fn box_offsets(level: usize) -> &'static [f32] {
    match level {
        0 => &[-10., 10.],
        1 => &[-19., 0., 19.],
        2 => &[-38., -19., 0., 19., 38.],
        _ => &[-54., -36., -18., 0., 18., 36., 54.],
    }
}

fn box_center(i: usize, level: usize) -> Vec2 {
    let off = box_offsets(level).get(i).copied().unwrap_or(0.0);
    child(-120.0 + off, 55.0)
}

// numbersDepot bitmap: 11 vertical frames 6x8 logical, charSpacing -1.
fn depot_digits(v: &View, tex: &Texture2D, text: &str, x: f32, cy: f32, scale: f32, align: u8) {
    let cw = 6.0 * S * scale;
    let ch = 8.0 * S * scale;
    let adv = 5.0 * S * scale;
    let n = text.chars().count() as f32;
    if n == 0. { return; }
    let first = match align {
        0 => x,
        1 => x - n * adv,
        _ => x - n * adv / 2.0 + 3.0 * S * scale,
    };
    for (i, c) in text.chars().enumerate() {
        let idx = match c {
            '0'..='9' => c as usize - '0' as usize,
            ':' => 10,
            _ => continue,
        };
        let cx = first + i as f32 * adv;
        v.frame(tex, 1., 11., idx, cx - cw / 2.0, cy - ch / 2.0, cw, ch, WHITE);
    }
}

// Child position relative to menu centre (240,160) in the 480x320 stage.
fn child(ox: f32, oy: f32) -> Vec2 {
    vec2(400.0 + ox * S, 300.0 + oy * S)
}

fn ok_rect() -> Rect {
    let c = child(60.0, 120.0);
    Rect { x: c.x - 24.0 * S, y: c.y - 24.0 * S, w: 48.0 * S, h: 48.0 * S }
}

fn cancel_rect() -> Rect {
    let c = child(150.0, 120.0);
    Rect { x: c.x - 24.0 * S, y: c.y - 24.0 * S, w: 48.0 * S, h: 48.0 * S }
}

pub(super) fn box_icon_index(p: Prod) -> usize {
    match p {
        Prod::Flour => 0,
        Prod::MeatPack => 1,
        Prod::CheeseFerment => 2,
        Prod::Hat => 3,
        _ => 4,
    }
}

pub(super) fn shelf_row(s: usize) -> (f32, f32) {
    let c = child(-180.0, -73.0);
    (c.x, c.y + 23.0 * s as f32 * S)
}

fn button_rect(cx: f32, cy: f32) -> Rect {
    Rect { x: cx - 20.0 * S, y: cy - 11.0 * S, w: 40.0 * S, h: 22.0 * S }
}

pub(super) fn draw(v: &View, a: &Assets, g: &Game, _profile: &Profile, mouse: Vec2) {
    let art = &a.avia;
    // back_avia 570x320 logical centred on the menu centre.
    v.tex(&art.back, 400.0 - 570.0 * S / 2.0, 0.0, 570.0 * S, 600.0);
    let level = (g.plane_level as usize).min(3);
    let menu_cx = 400.0 - 120.0 * S;
    // avia_menu 198x285 logical at child (-120,0).
    v.tex(&art.menu, menu_cx - 99.0 * S, 300.0 - 142.5 * S, 198.0 * S, 285.0 * S);
    let (pc, pw, ph) = match level {
        0 => (child(100., 40.), 167., 86.),
        1 => (child(100., 40.), 164., 76.),
        2 => (child(100., 40.), 164., 89.),
        _ => (child(100., 40.), 155., 66.),
    };
    v.tex(&art.planes[level], pc.x - pw * S / 2.0, pc.y - ph * S / 2.0, pw * S, ph * S);
    let (bc, bw, bh) = (child(-120., 55.), [32., 49., 84., 119.][level], 14.0);
    v.tex(&art.boxes[level], bc.x - bw * 1.5 * S / 2.0, bc.y - bh * 1.5 * S / 2.0, bw * 1.5 * S, bh * 1.5 * S);
    // Loaded boxes along the shadow-mat: each cart box is separate, click cancels it.
    for (i, b) in g.avia_boxes.iter().enumerate().take(g.avia_car_len()) {
        let c = box_center(i, level);
        let bi = box_icon_index(b.prod);
        v.tex(&art.box_icons[bi], c.x - 11.0 * S, c.y - 9.5 * S, 22.0 * S, 19.0 * S);
        // Count indicator at the bottom-right of the box (replaces CountProgress bar).
        depot_digits(v, &art.numbers, &b.num.to_string(), c.x + 12.0 * S, c.y + 9.0 * S, 0.9, 2);
    }

    // Cancel / Ok round buttons at child (150,120) and (60,120).
    let cr = cancel_rect();
    let cf = usize::from(in_rect(mouse, cr.x, cr.y, cr.w, cr.h));
    v.frame(&art.cancel, 1., 3., cf, cr.x, cr.y, cr.w, cr.h, WHITE);
    let or = ok_rect();
    let debt = g.avia_debt();
    let of = if debt <= 0 { 2 } else { usize::from(in_rect(mouse, or.x, or.y, or.w, or.h)) };
    v.frame(&art.ok, 1., 3., of, or.x, or.y, or.w, or.h, WHITE);

    let yellow = Color::new(1.0, 1.0, 0.0, 1.0);
    let title = child(-120.0, -120.0);
    results::web_text(v, a.results.futura.as_ref(), "Dispatch goods", title.x, title.y, 13.0 * S, yellow, Some((yellow, 1.0)));
    for (txt, ox) in [("Goods", -180.0), ("Price", -125.0), ("Dispatch", -70.0)] {
        let c = child(ox, -93.0);
        results::web_text(v, a.results.futura.as_ref(), txt, c.x, c.y, 12.0 * S, yellow, Some((yellow, 1.0)));
    }
    // Debt: numbersGold(debt, -120, 90, 1.2, menu).
    let dc = child(-120.0, 90.0);
    hud::digits(v, &art.numbers_gold, &debt.to_string(), dc.x, dc.y, 1.2, -2.0, 2);

    // Product shelves (drawAviaProducts): row n at (-180, -73+23*s).
    let imports = import_list(g);
    for (s, prod) in imports.iter().enumerate() {
        let cost = prod.import_price();
        if cost > g.money - debt { continue; }
        let (rx, ry) = shelf_row(s);
        let bi = box_icon_index(*prod);
        v.tex(&art.box_icons[bi], rx - 11.0 * S, ry - 9.5 * S, 22.0 * S, 19.0 * S);
        depot_digits(v, &art.numbers, &cost.to_string(), rx + 60.0 * S, ry, 1.0, 1);
        let coin_x = rx + 35.0 * S;
        v.tex(&art.coin, coin_x - 7.0 * S, ry - 7.0 * S, 14.0 * S, 14.0 * S);
        // +1 button at row-relative (83,0), +5 at (125,0).
        let b1 = button_rect(rx + 83.0 * S, ry);
        let hov1 = in_rect(mouse, b1.x, b1.y, b1.w, b1.h);
        let f1 = if hov1 { 1 } else { 0 };
        v.frame(&art.button3, 1., 4., f1, b1.x, b1.y, b1.w, b1.h, WHITE);
        depot_digits(v, &art.numbers, "1", b1.x + b1.w / 2.0, ry, 1.0, 2);
        if 5 * cost <= g.money - debt {
            let b5 = button_rect(rx + 125.0 * S, ry);
            let hov5 = in_rect(mouse, b5.x, b5.y, b5.w, b5.h);
            let f5 = if hov5 { 1 } else { 0 };
            v.frame(&art.button3, 1., 4., f5, b5.x, b5.y, b5.w, b5.h, WHITE);
            depot_digits(v, &art.numbers, "5", b5.x + b5.w / 2.0, ry, 1.0, 2);
        }
    }
}

// Handles clicks in the web createMenuAvia layout. Returns true if an item was
// added or the order was dispatched (for the caller's sound).
pub(super) fn click(g: &mut Game, mouse: Vec2) -> ClickResult {
    let cr = cancel_rect();
    if in_rect(mouse, cr.x, cr.y, cr.w, cr.h) {
        g.avia_boxes.clear();
        g.plane_panel = false;
        return ClickResult::Closed;
    }
    let or = ok_rect();
    if in_rect(mouse, or.x, or.y, or.w, or.h) {
        if g.avia_dispatch() {
            g.plane_panel = false;
            return ClickResult::Dispatched;
        }
        return ClickResult::None;
    }
    // Click on a loaded box cancels just that box (web box onmouseup i()).
    let level = (g.plane_level as usize).min(3);
    for i in 0..g.avia_boxes.len() {
        let c = box_center(i, level);
        if mouse.distance(c) < 14.0 * S {
            g.avia_remove_box(i);
            return ClickResult::BoxCancel;
        }
    }
    let debt = g.avia_debt();
    let imports = import_list(g);
    for (s, prod) in imports.iter().enumerate() {
        let cost = prod.import_price();
        if cost > g.money - debt { continue; }
        let (rx, ry) = shelf_row(s);
        let b1 = button_rect(rx + 83.0 * S, ry);
        if in_rect(mouse, b1.x, b1.y, b1.w, b1.h) {
            if g.avia_add(*prod, 1) { return ClickResult::Added; }
        }
        if 5 * cost <= g.money - debt {
            let b5 = button_rect(rx + 125.0 * S, ry);
            if in_rect(mouse, b5.x, b5.y, b5.w, b5.h) {
                if g.avia_add(*prod, 5) { return ClickResult::Added; }
            }
        }
    }
    ClickResult::None
}

pub(super) enum ClickResult { None, Added, BoxCancel, Dispatched, Closed }

// Airplane trip (0x4e2aa0 + Minimap.xml): mini plane moves along FarmPos
// (630,14) -> MarketPos (775,14) in the first half of HorsePeriod and back
// in the second half; the big plane is hidden while away.
pub(super) fn draw_flight(v: &View, a: &Assets, g: &Game) {
    if g.avia_flight > 0 {
        let art = &a.avia;
        let level = (g.plane_level as usize).min(3);
        let (w, h) = [(22., 13.), (24., 14.), (32., 15.), (32., 14.)][level];
        let cx = g.avia_x;
        let cy = PLANE_FARM.y;
        v.tex_ex(
            &art.mini_planes[level],
            cx - w * S / 2.0,
            cy - h * S / 2.0,
            w * S,
            h * S,
            None,
            g.avia_flight == 1,
            WHITE,
        );
        // Currency carried by the mini plane (black Futura 7 logical).
        results::web_text(
            v,
            a.results.futura.as_ref(),
            &g.avia_currency.to_string(),
            cx + 8.0 * S,
            cy + 10.0 * S,
            7.0 * S,
            Color::new(0.0, 0.0, 0.0, 1.0),
            None,
        );
    }
}

pub(super) fn draw_cargo(v: &View, a: &Assets, g: &Game) {
    for c in &g.falling_cargo {
        let y = c.pos().y;
        let pw = 38.0 * 0.75 * S;
        let ph = 47.0 * 0.75 * S;
        v.tex(&a.avia.parachute, c.x - pw / 2.0, y - 24.0 - ph, pw, ph);
        draw_prod_icon_t(v, a, c.prod, c.x, y, 48.0, WHITE);
    }
}

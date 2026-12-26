use super::*;

const S: f32 = 1.875; // web 480x320 -> 900x600
pub(super) const OK: Rect = Rect { x: 340.0, y: 522.8, w: 120.0, h: 45.0 };

pub(super) struct Art {
    back: Texture2D,
    layer: Texture2D,
    star: Texture2D,
    ok: Texture2D,
    numbers: Texture2D,
    silver: Texture2D,
    button_star: Texture2D,
    button5: Texture2D,
    hint: Texture2D,
    icons: [Texture2D; 7],
    house_icons: [Texture2D; 12],
    red_arrow: Texture2D,
}

impl Art {
    pub(super) async fn load() -> Self {
        Self {
            back: tx("assets/web/shop/shop_back1.png").await,
            layer: tx("assets/web/shop/shop_layer.png").await,
            star: tx("assets/web/shop/shop_star.png").await,
            ok: tx("assets/web/shop/shop_ok.png").await,
            numbers: tx("assets/web/shop/shop_numbers.png").await,
            silver: tx("assets/web/numbers_silver.png").await,
            button_star: tx("assets/web/shop/button_star.png").await,
            button5: tx("assets/web/button_5.png").await,
            hint: tx("assets/web/help/tips_simple.png").await,
            icons: [
                tx("assets/web/shop/shop_well.png").await,
                tx("assets/web/shop/shop_depot.png").await,
                tx("assets/web/shop/shop_cage.png").await,
                tx("assets/web/shop/shop_car.png").await,
                tx("assets/web/shop/shop_avia.png").await,
                tx("assets/web/shop/shop_dog.png").await,
                tx("assets/web/shop/shop_cat.png").await,
            ],
            house_icons: [
                tx("assets/web/shop/shop_dried_eggs_house.png").await,
                tx("assets/web/shop/shop_cake_house.png").await,
                tx("assets/web/shop/shop_floury_cake_house.png").await,
                tx("assets/web/shop/shop_meat_house.png").await,
                tx("assets/web/shop/shop_meat_spice_house.png").await,
                tx("assets/web/shop/shop_meat_packet_house.png").await,
                tx("assets/web/shop/shop_sour_cream_house.png").await,
                tx("assets/web/shop/shop_butter_house.png").await,
                tx("assets/web/shop/shop_cheese_house.png").await,
                tx("assets/web/shop/shop_fan_house.png").await,
                tx("assets/web/shop/shop_plumed_hat_house.png").await,
                tx("assets/web/shop/shop_carnival_dress_house.png").await,
            ],
            red_arrow: tx("assets/web/red_arrow.png").await,
        }
    }
}

// 12 house cards: profile.house_upgrades index = Shop.xml item index - 7.
struct HouseSlot {
    hidx: usize,
    x: f32,
    y: f32,
    ix: f32,
    iy: f32,
    iw: f32,
    ih: f32,
    caption: &'static str,
}

const HOUSES: [HouseSlot; 12] = [
    HouseSlot { hidx: 0, x: 156., y: 142., ix: 10., iy: -2., iw: 48., ih: 34., caption: "Powdered" },
    HouseSlot { hidx: 1, x: 156., y: 254., ix: 10., iy: -2., iw: 48., ih: 36., caption: "Bakery" },
    HouseSlot { hidx: 2, x: 156., y: 367., ix: 10., iy: -10., iw: 48., ih: 36., caption: "Confectionery" },
    HouseSlot { hidx: 3, x: 280., y: 142., ix: 10., iy: -2., iw: 48., ih: 34., caption: "Meat Cutter" },
    HouseSlot { hidx: 4, x: 280., y: 254., ix: 10., iy: -2., iw: 48., ih: 34., caption: "Smokehouse" },
    HouseSlot { hidx: 5, x: 280., y: 367., ix: 10., iy: -2., iw: 48., ih: 34., caption: "Meat Packing" },
    HouseSlot { hidx: 6, x: 406., y: 142., ix: 10., iy: -2., iw: 48., ih: 34., caption: "Seperator" },
    HouseSlot { hidx: 7, x: 406., y: 254., ix: 10., iy: -2., iw: 48., ih: 34., caption: "Butter Mill" },
    HouseSlot { hidx: 8, x: 406., y: 367., ix: 10., iy: -2., iw: 48., ih: 34., caption: "Cheese Factory" },
    HouseSlot { hidx: 9, x: 530., y: 142., ix: 10., iy: -2., iw: 48., ih: 34., caption: "Fan Factory" },
    HouseSlot { hidx: 10, x: 530., y: 254., ix: 10., iy: -2., iw: 48., ih: 34., caption: "Hat studio" },
    HouseSlot { hidx: 11, x: 530., y: 367., ix: 10., iy: -2., iw: 48., ih: 34., caption: "Atelier" },
];

// idx = profile.upgrades index (Well, Warehouse, Cage, Truck, Plane, Dog, Cat),
// pos = Shop.xml <i position>, icon = <Icon position>, size = logical PNG size,
// caption = English en.json string for <CaptionText String>.
struct Slot {
    idx: usize,
    x: f32,
    y: f32,
    ix: f32,
    iy: f32,
    iw: f32,
    ih: f32,
    caption: &'static str,
}

const SLOTS: [Slot; 7] = [
    Slot { idx: 0, x: 648., y: 142., ix: 7., iy: -7., iw: 44., ih: 32., caption: "Well" },
    Slot { idx: 1, x: 648., y: 254., ix: 8., iy: -5., iw: 44., ih: 30., caption: "Warehouse" },
    Slot { idx: 2, x: 648., y: 367., ix: 12., iy: -6., iw: 38., ih: 34., caption: "Cage" },
    Slot { idx: 3, x: 156., y: 484., ix: 10., iy: -5., iw: 40., ih: 30., caption: "Truck" },
    Slot { idx: 4, x: 280., y: 484., ix: 10., iy: -9., iw: 48., ih: 32., caption: "Plane" },
    Slot { idx: 5, x: 523., y: 484., ix: 8., iy: -5., iw: 44., ih: 30., caption: "Dog" },
    Slot { idx: 6, x: 648., y: 484., ix: 8., iy: -7., iw: 42., ih: 28., caption: "Cat" },
];

pub(super) fn button_rect(profile: &Profile, idx: usize) -> Option<Rect> {
    let slot = SLOTS.iter().find(|s| s.idx == idx)?;
    if profile.upgrades[idx] >= 3 {
        return None;
    }
    let sx = 0.6 * slot.x * S - 50.0;
    let sy = 0.533 * (slot.y + 4.0) * S;
    let by = sy + (0.533 * 38.0 - 1.0) * S;
    let w = 44.0 * S;
    let h = 18.0 * S;
    Some(Rect { x: sx - w / 2.0, y: by - h / 2.0, w, h })
}

// shop/shop_numbers is a 12x16 logical bitmap (24x32 at 2x), 11 frames.
fn shop_digits(v: &View, tex: &Texture2D, text: &str, x: f32, cy: f32, spacing: f32) {
    let cw = 12.0 * S;
    let ch = 16.0 * S;
    let adv = (12.0 + spacing) * S;
    let n = text.chars().count() as f32;
    if n == 0. {
        return;
    }
    let first = x - n * adv / 2.0 + 6.0 * S;
    for (i, c) in text.chars().enumerate() {
        let idx = match c {
            '0'..='9' => c as usize - '0' as usize,
            '+' => 10,
            _ => continue,
        };
        let cx = first + i as f32 * adv;
        v.frame(tex, 1., 11., idx, cx - cw / 2.0, cy - ch / 2.0, cw, ch, WHITE);
    }
}

pub(super) fn draw(v: &View, a: &Assets, p: &mut Profile, mouse: Vec2, clicked: bool, t: f32) {
    let art = &a.shop;
    v.tex(&art.back, -50., 0., 900., 600.);

    // Background star at stage (240, .533*450), 15 frames 20x20 logical.
    let star_frame = (t * 15.0) as usize % 15;
    let star = 20.0 * S;
    let star_cx = 400.0;
    let star_cy = 0.533 * 450.0 * S;
    v.frame(&art.star, 1., 15., star_frame, star_cx - star / 2.0, star_cy - star / 2.0, star, star, WHITE);
    // numbersShop(gameData.stars, 240, .533*490, 1, stage, 2, -3)
    shop_digits(v, &art.numbers, &p.stars.to_string(), 400.0, 0.533 * 490.0 * S, -3.0);

    // textBold(240,20,I18.f("shop"),20,stage,2,"bold","#8B4513",null,.6)
    let stroke = Color::new(139. / 255., 69. / 255., 19. / 255., 1.);
    results::web_text(
        v,
        a.results.bold.as_ref(),
        "Shop",
        400.0,
        20.0 * S,
        20.0 * S,
        WHITE,
        Some((stroke, 1.6)),
    );

    // Ok: buttons/button_5 64x24 at .6*400, .533*555-5.
    let ok_cx = 0.6 * 400.0 * S - 50.0;
    let ok_cy = (0.533 * 555.0 - 5.0) * S;
    let hover_ok = in_rect(mouse, OK.x, OK.y, OK.w, OK.h);
    let bf = usize::from(hover_ok);
    let bw = 64.0 * S;
    let bh = 24.0 * S;
    v.frame(&art.button5, 1., 4., bf, ok_cx - bw / 2.0, ok_cy - bh / 2.0, bw, bh, WHITE);
    results::web_text(
        v,
        a.results.futura.as_ref(),
        "Ok",
        ok_cx,
        ok_cy - 2.0 * S,
        12.0 * S,
        WHITE,
        None,
    );

    let mut purchase: Option<usize> = None;
    for slot in &SLOTS {
        let idx = slot.idx;
        let upgrades = p.upgrades[idx];
        let sx = 0.6 * slot.x * S - 50.0;
        let sy = 0.533 * (slot.y + 4.0) * S;
        let iw = slot.iw * S;
        let ih = slot.ih * S;
        if upgrades < 3 {
            let cost = p.up_cost(idx).unwrap_or(0);
            let afford = p.stars >= cost;
            // CaptionText addSprite: (.6*0, .533*(-45)-2) relative to layer centre.
            results::web_text(
                v,
                a.results.futura.as_ref(),
                slot.caption,
                sx,
                sy + (0.533 * -45.0 - 2.0) * S,
                10.0 * S,
                WHITE,
                None,
            );
            let lw = 68.0 * S;
            let lh = 42.0 * S;
            v.frame(&art.layer, 1., 2., usize::from(!afford), sx - lw / 2.0, sy - lh / 2.0, lw, lh, WHITE);
            let icx = sx + 0.6 * slot.ix * S;
            let icy = sy + 0.533 * slot.iy * S;
            v.frame(&art.icons[idx], 1., 3., upgrades as usize, icx - iw / 2.0, icy - ih / 2.0, iw, ih, WHITE);
            // buttons/button_star 44x18 at (.6*0, .533*38-1) relative to layer.
            let bx = sx;
            let by = sy + (0.533 * 38.0 - 1.0) * S;
            let bw = 44.0 * S;
            let bh = 18.0 * S;
            let rect = Rect { x: bx - bw / 2.0, y: by - bh / 2.0, w: bw, h: bh };
            let hover = in_rect(mouse, rect.x, rect.y, rect.w, rect.h);
            let frame = if !afford { 3 } else if hover { 1 } else { 0 };
            v.frame(&art.button_star, 1., 4., frame, rect.x, rect.y, bw, bh, WHITE);
            // numbersSilver(s.cost, 11, 0, 1, s, 1 right, -3)
            hud::digits(v, &art.silver, &cost.to_string(), bx + 11.0 * S, by, 1.0, -3.0, 1);
            if afford && clicked && hover {
                purchase = Some(idx);
            }
        } else {
            // Maxed branch in createScene(): icon on the dark background with shop_ok.
            let icx = 0.6 * (slot.x + slot.ix) * S - 50.0;
            let icy = 0.533 * (slot.y + slot.iy) * S;
            v.frame(&art.icons[idx], 1., 3., 2, icx - iw / 2.0, icy - ih / 2.0, iw, ih, WHITE);
            let ox = icx;
            let oy = 0.533 * (slot.y + 38.0 - 4.0) * S;
            let ow = 13.0 * S;
            let oh = 10.0 * S;
            v.tex(&art.ok, ox - ow / 2.0, oy - oh / 2.0, ow, oh);
        }
    }

    // 12 production-house cards (Shop.xml items 7..18).
    let mut house_purchase: Option<usize> = None;
    let access = p.access_houses();
    for hs in &HOUSES {
        let hidx = hs.hidx;
        let acc = access[hidx];
        if acc == 0 {
            continue; // web: a >= 7 && 0 == accessHouses[a-7] -> visible=false
        }
        let upgrades = p.house_upgrades[hidx];
        let sx = 0.6 * hs.x * S - 50.0;
        let sy = 0.533 * (hs.y + 4.0) * S;
        let iw = hs.iw * S;
        let ih = hs.ih * S;
        if upgrades < 5 {
            let cost = p.house_cost(hidx).unwrap_or(0);
            let afford = p.stars >= cost;
            results::web_text(
                v,
                a.results.futura.as_ref(),
                hs.caption,
                sx,
                sy + (0.533 * -45.0 - 2.0) * S,
                10.0 * S,
                WHITE,
                None,
            );
            let lw = 68.0 * S;
            let lh = 42.0 * S;
            v.frame(&art.layer, 1., 2., usize::from(!afford), sx - lw / 2.0, sy - lh / 2.0, lw, lh, WHITE);
            let icx = sx + 0.6 * hs.ix * S;
            let icy = sy + 0.533 * hs.iy * S;
            v.frame(&art.house_icons[hidx], 1., 5., upgrades as usize, icx - iw / 2.0, icy - ih / 2.0, iw, ih, WHITE);
            let bx = sx;
            let by = sy + (0.533 * 38.0 - 1.0) * S;
            let bw = 44.0 * S;
            let bh = 18.0 * S;
            let rect = Rect { x: bx - bw / 2.0, y: by - bh / 2.0, w: bw, h: bh };
            let hover = in_rect(mouse, rect.x, rect.y, rect.w, rect.h);
            let frame = if !afford { 3 } else if hover { 1 } else { 0 };
            v.frame(&art.button_star, 1., 4., frame, rect.x, rect.y, bw, bh, WHITE);
            hud::digits(v, &art.silver, &cost.to_string(), bx + 11.0 * S, by, 1.0, -3.0, 1);
            // Red arrow while the level can still be upgraded for free/access.
            if upgrades < acc {
                let af = (t * 8.0) as usize % 8;
                let aw = 26.0 * S;
                let ah = 26.0 * S;
                let ax = sx + 20.0 * S;
                let ay = sy - 10.0 * S;
                v.frame(&art.red_arrow, 1., 8., af, ax - aw / 2.0, ay - ah / 2.0, aw, ah, WHITE);
            }
            if afford && clicked && hover {
                house_purchase = Some(hidx);
            }
        } else {
            let icx = 0.6 * (hs.x + hs.ix) * S - 50.0;
            let icy = 0.533 * (hs.y + hs.iy) * S;
            v.frame(&art.house_icons[hidx], 1., 5., 4, icx - iw / 2.0, icy - ih / 2.0, iw, ih, WHITE);
            let ox = icx;
            let oy = 0.533 * (hs.y + 38.0 - 4.0) * S;
            let ow = 13.0 * S;
            let oh = 10.0 * S;
            v.tex(&art.ok, ox - ow / 2.0, oy - oh / 2.0, ow, oh);
        }
    }

    // First visit hint: help/tips_simple, 145x104 logical at stage centre.
    if !p.seen_shop_tip {
        let hw = 145.0 * S;
        let hh = 104.0 * S;
        v.tex(&art.hint, 400.0 - hw / 2.0, 300.0 - hh / 2.0, hw, hh);
        for (i, line) in ["Here you can upgrade your", "buildings using the stars", "you collected."].iter().enumerate() {
            results::web_text(
                v,
                a.results.futura.as_ref(),
                line,
                400.0,
                255.0 + i as f32 * 33.0,
                21.0,
                WHITE,
                None,
            );
        }
    }

    if let Some(idx) = purchase {
        if let Some(cost) = p.up_cost(idx) {
            if p.stars >= cost {
                p.stars -= cost;
                p.upgrades[idx] += 1;
                play(&a.snd_coin);
                save_profile(p);
            }
        }
    }
    if let Some(hidx) = house_purchase {
        if p.buy_house(hidx) {
            play(&a.snd_coin);
            save_profile(p);
        }
    }
}

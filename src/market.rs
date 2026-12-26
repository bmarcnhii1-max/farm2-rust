use super::*;

pub(super) struct MarketArt {
    goods: Texture2D,
    animals: Texture2D,
    cars: [Texture2D; 4],
    ok: Texture2D,
    cancel: Texture2D,
    one: Texture2D,
    all: Texture2D,
    digits: Texture2D,
    coin: Texture2D,
}

impl MarketArt {
    pub(super) async fn load() -> Self {
        Self {
            goods: tx("assets/market_goods.png").await,
            animals: tx("assets/market_animals.png").await,
            cars: [
                tx("assets/market_car1.png").await,
                tx("assets/market_car2.png").await,
                tx("assets/market_car3.png").await,
                tx("assets/market_car4.png").await,
            ],
            ok: tx("assets/market_ok.png").await,
            cancel: tx("assets/market_cancel.png").await,
            one: tx("assets/market_one.png").await,
            all: tx("assets/market_all.png").await,
            digits: tx("assets/market_digits.png").await,
            coin: tx("assets/market_coin.png").await,
        }
    }
}

const VISIBLE: usize = 8;
const OK: Vec2 = Vec2 { x: 566., y: 495. };
const CANCEL: Vec2 = Vec2 { x: 716., y: 495. };

#[derive(Clone, Copy)]
enum Cargo {
    Product(Prod),
    Animal(Kind),
}

pub(super) struct Row {
    cargo: Cargo,
    remaining: i32,
    price: i32,
    y: f32,
}
impl Row {
    pub(super) fn one(&self) -> Rect {
        Rect {
            x: 255.,
            y: self.y - 20.,
            w: 65.,
            h: 40.,
        }
    }
    fn all(&self) -> Rect {
        Rect {
            x: 329.,
            y: self.y - 20.,
            w: 76.,
            h: 40.,
        }
    }
}

pub(super) fn market_rows(g: &Game) -> Vec<Row> {
    let mut rows = Vec::new();
    let mut keys: Vec<_> = g.depot.keys().copied().collect();
    keys.sort_by_key(|p| (p.value(), p.tex_key()));
    for p in keys {
        if matches!(p, Prod::CagedBear(_)) == g.car_tab_goods {
            continue;
        }
        let remaining = g.depot[&p] - g.load.get(&p).copied().unwrap_or(0);
        rows.push(Row {
            cargo: Cargo::Product(p),
            remaining,
            price: p.value(),
            y: 0.,
        });
    }
    if !g.car_tab_goods {
        for k in [Kind::Chicken, Kind::Pig, Kind::Cow, Kind::Ostrich] {
            let count = g.animals.iter().filter(|a| a.kind == k && !a.dead).count() as i32;
            if count == 0 {
                continue;
            }
            let remaining = count - g.load_animals.iter().filter(|&&a| a == k).count() as i32;
            rows.push(Row {
                cargo: Cargo::Animal(k),
                remaining,
                price: k.price() / 2,
                y: 0.,
            });
        }
    }
    for (i, r) in rows.iter_mut().enumerate() {
        r.y = 180. + (i as f32 - g.market_scroll as f32) * 46.;
    }
    rows
}

fn hit(p: Vec2, r: Rect) -> bool {
    in_rect(p, r.x, r.y, r.w, r.h)
}

fn market_click(g: &mut Game, profile: &Profile, p: Vec2) {
    if p.distance(OK) <= 38. {
        dispatch_truck(g, profile);
    } else if p.distance(CANCEL) <= 38. {
        g.load.clear();
        g.load_animals.clear();
        g.car_state = CarState::Parked;
    } else if in_rect(p, 0., 35., 800., 64.) {
        g.car_tab_goods = p.x < 400.;
        g.market_scroll = 0;
    } else {
        for r in market_rows(g).iter().skip(g.market_scroll).take(VISIBLE) {
            let amount = if hit(p, r.one()) {
                1
            } else if hit(p, r.all()) {
                r.remaining
            } else {
                continue;
            };
            let add = amount
                .min(r.remaining)
                .min(g.car_capacity(profile) - g.load_count());
            if add <= 0 {
                return;
            }
            match r.cargo {
                Cargo::Product(k) => *g.load.entry(k).or_default() += add,
                Cargo::Animal(k) => {
                    for _ in 0..add {
                        g.load_animals.push(k);
                    }
                }
            }
            if g.level == 0 && g.tip_step == 5 {
                g.tip_step = 99;
            }
            return;
        }
    }
}

pub(super) fn update_car_panel_input(
    _: &View,
    a: &Assets,
    g: &mut Game,
    p: &Profile,
    m: Vec2,
    clicked: bool,
) {
    let max = market_rows(g).len().saturating_sub(VISIBLE);
    let wheel = mouse_wheel().1;
    if wheel != 0. {
        g.market_scroll =
            (g.market_scroll as i32 - wheel.signum() as i32).clamp(0, max as i32) as usize;
    }
    if is_mouse_button_down(MouseButton::Left) && in_rect(m, 450., 159., 35., 366.) {
        g.market_scroll = (((m.y - 159.) / 366.) * max as f32).round() as usize;
    }
    if clicked {
        market_click(g, p, m);
        play(if g.car_state == CarState::Away {
            &a.snd_sell
        } else {
            &a.snd_click
        });
    }
}

fn number(v: &View, art: &MarketArt, value: i32, x: f32, y: f32, color: Color) {
    let s = value.to_string();
    let step = (58. / s.len() as f32).min(14.);
    for (i, d) in s.bytes().enumerate() {
        let cx = x + (i as f32 - (s.len() - 1) as f32 / 2.) * step;
        v.frame(
            &art.digits,
            12.,
            1.,
            (d - b'0') as usize,
            cx - 9.,
            y - 12.,
            18.,
            24.,
            color,
        );
    }
}

pub(super) fn draw_car_panel(v: &View, a: &Assets, g: &Game, p: &Profile, m: Vec2) {
    let art = &a.market;
    v.rect(
        -v.xoff(),
        -v.yoff(),
        v.vw,
        v.vh,
        Color::new(0., 0., 0., 0.38),
    );
    v.tex(
        if g.car_tab_goods {
            &art.goods
        } else {
            &art.animals
        },
        0.,
        35.,
        800.,
        530.,
    );
    v.tex(&art.cars[p.upgrades[3] as usize], 449., 120., 370., 357.);
    let rows = market_rows(g);
    if rows.len() > VISIBLE {
        let h = 366. * VISIBLE as f32 / rows.len() as f32;
        let y = 159. + (366. - h) * g.market_scroll as f32 / (rows.len() - VISIBLE) as f32;
        v.rect(461., y, 13., h, Color::new(0.97, 0.72, 0.3, 1.));
    }
    for r in rows.iter().skip(g.market_scroll).take(VISIBLE) {
        match r.cargo {
            Cargo::Product(k) => draw_prod_icon_t(v, a, k, 58., r.y, 42., WHITE),
            Cargo::Animal(k) => v.tex(&a.pics[&k], 37., r.y - 21., 42., 42.),
        }
        v.frame(&art.digits, 12., 1., 10, 83., r.y - 9., 13., 18., WHITE);
        number(v, art, r.remaining, 120., r.y, WHITE);
        number(v, art, r.price, 194., r.y, WHITE);
        v.tex(&art.coin, 225., r.y - 10., 20., 20.);
        for (rect, tex) in [(r.one(), &art.one), (r.all(), &art.all)] {
            let enabled = r.remaining > 0 && g.load_count() < g.car_capacity(p);
            let frame = if enabled && hit(m, rect) {
                if is_mouse_button_down(MouseButton::Left) {
                    2
                } else {
                    1
                }
            } else {
                0
            };
            let tint = if enabled {
                WHITE
            } else {
                Color::new(0.7, 0.7, 0.7, 0.65)
            };
            v.frame(tex, 1., 3., frame, rect.x, rect.y, rect.w, rect.h, tint);
        }
    }
    number(v, art, g.load_value(), 618., 368., YELLOW);
    for (pos, tex) in [(OK, &art.ok), (CANCEL, &art.cancel)] {
        let radius = if pos.distance(m) <= 38. {
            if is_mouse_button_down(MouseButton::Left) {
                36.
            } else {
                40.
            }
        } else {
            38.
        };
        v.tex(
            tex,
            pos.x - radius,
            pos.y - radius,
            radius * 2.,
            radius * 2.,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pack_truck_trip_depends_on_upgrade() {
        for (level, duration) in [(0,20.), (1,15.), (2,10.), (3,5.)] {
            for endless in [false, true] {
                let mut p = Profile::new();
                let mut g = Game::new(12, endless, &p);
                if endless { g.star_tools[2] = level; } else { p.upgrades[3] = level; }
                g.stage = GameStage::Playing;
                g.car_state = CarState::Panel;
                g.depot.insert(Prod::Egg, 1);
                g.load.insert(Prod::Egg, 1);
                market_click(&mut g, &p, OK);
                let money = g.money;
                for _ in 0..(duration * 4.) as usize - 1 { g.update(0.25, &mut p); }
                assert!(g.car_state != CarState::Parked, "early return: {level}, endless={endless}");
                g.update(0.25, &mut p);
                assert!(g.car_state == CarState::Parked);
                assert_eq!(g.money, money + 10);
                assert_eq!(p.money_earned_total, 10);
            }
        }
    }

    #[test]
    fn market_load_cancel_and_dispatch() {
        let p = Profile::new();
        let mut g = Game::new(12, false, &p);
        g.car_state = CarState::Panel;
        g.depot.insert(Prod::Egg, 15);
        market_click(&mut g, &p, vec2(282., 180.));
        assert_eq!(g.load_value(), 10);
        market_click(&mut g, &p, vec2(367., 180.));
        assert_eq!(g.load_count(), 10);
        market_click(&mut g, &p, vec2(716., 495.));
        assert_eq!((g.load_count(), g.depot_count()), (0, 15));
        g.car_state = CarState::Panel;
        market_click(&mut g, &p, vec2(600., 67.));
        market_click(&mut g, &p, vec2(282., 180.));
        assert_eq!(g.load_animals.len(), 1);
        market_click(&mut g, &p, vec2(566., 495.));
        assert!(g.car_state == CarState::Away);
        assert_eq!(g.car_pending, 50);
    }
}

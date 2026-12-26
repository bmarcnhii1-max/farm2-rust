use super::*;

pub(super) const OK: Rect = Rect { x: 340., y: 446., w: 120., h: 46. };
const S: f32 = 1.875; // web 480x320 -> 900x600

pub(super) struct Art {
    panel: Texture2D,
    coin: Texture2D,
    clock: Texture2D,
    pub(super) star: Texture2D,
    bank: Texture2D,
    numbers: Texture2D,
    gold_cup: Texture2D,
    silver_cup: Texture2D,
    button: Texture2D,
    pub(super) menu_back: Texture2D,
    pub(super) menu_logo: Texture2D,
    pub(super) menu_panel: Texture2D,
    pub(super) flag: Texture2D,
    button6: Texture2D,
    pub(super) option_popup: Texture2D,
    pub(super) checkbox: Texture2D,
    pub(super) futura: Option<Font>,
    pub(super) bold: Option<Font>,
}

impl Art {
    pub(super) async fn load() -> Self {
        Self {
            panel: tx("assets/web/level_complete.png").await,
            coin: tx("assets/web/gold_coin.png").await,
            clock: tx("assets/web/anim_clock.png").await,
            star: tx("assets/web/menu_star.png").await,
            bank: tx("assets/web/depot_menu_coin1.png").await,
            numbers: tx("assets/web/numbers_gold.png").await,
            gold_cup: tx("assets/web/complete_gold_cup.png").await,
            silver_cup: tx("assets/web/complete_silver_cup.png").await,
            button: tx("assets/web/button_5.png").await,
            menu_back: tx("assets/web/back_main_menu.png").await,
            menu_logo: tx("assets/web/logo_en.png").await,
            menu_panel: tx("assets/web/main_menu_panel.png").await,
            flag: tx("assets/web/en.png").await,
            button6: tx("assets/web/button_6.png").await,
            option_popup: tx("assets/web/option_send2.png").await,
            checkbox: tx("assets/web/checkbox.png").await,
            futura: load_ttf_font("assets/fonts/a_futuraround.ttf").await.ok(),
            bold: load_ttf_font("assets/fonts/bold.ttf").await.ok(),
        }
    }
}

pub(super) fn button_rect(cx: f32, cy: f32) -> Rect {
    let (w, h) = (84.0 * S, 24.0 * S);
    Rect { x: cx - w / 2.0, y: cy - h / 2.0, w, h }
}

// Web Sprite buttons: 4 frames (normal, hover, pressed, disabled).
pub(super) fn button(
    v: &View,
    a: &Assets,
    cx: f32,
    cy: f32,
    label: &str,
    enabled: bool,
    mouse: Vec2,
    clicked: bool,
) -> bool {
    let r = button_rect(cx, cy);
    let (x, y, w, h) = (r.x, r.y, r.w, r.h);
    let hovered = in_rect(mouse, x, y, w, h);
    let frame = if !enabled { 3 } else if hovered { if clicked { 2 } else { 1 } } else { 0 };
    v.frame(&a.results.button6, 1., 4., frame, x, y, w, h, WHITE);
    web_text(
        v,
        a.results.futura.as_ref(),
        label,
        cx,
        cy - 2.0 * S,
        12.0 * S,
        WHITE,
        None,
    );
    hovered && enabled && clicked
}

pub(super) fn counted(final_value: i32, t: f32) -> i32 {
    if final_value <= 0 {
        return 0;
    }
    (final_value as f32 * (t / 2.0).clamp(0.0, 1.0)).floor() as i32
}

pub(super) fn web_text(
    v: &View,
    font: Option<&Font>,
    text: &str,
    cx: f32,
    cy: f32,
    size: f32,
    fill: Color,
    stroke: Option<(Color, f32)>,
) {
    let px_size = (size * v.scale).round().max(1.0) as u16;
    let f = font.or(v.bold.as_ref()).or(v.font.as_ref());
    let width = measure_text(text, f, px_size, 1.0).width / v.scale;
    let x = v.px(cx - width / 2.0);
    let y = v.py(cy + size * 0.33);
    if let Some((c, rad)) = stroke {
        for (dx, dy) in [
            (-1., 0.),
            (1., 0.),
            (0., -1.),
            (0., 1.),
            (-0.7, -0.7),
            (0.7, -0.7),
            (-0.7, 0.7),
            (0.7, 0.7),
        ] {
            draw_text_ex(
                text,
                x + dx * rad * v.scale,
                y + dy * rad * v.scale,
                TextParams {
                    font: f,
                    font_size: px_size,
                    color: c,
                    ..Default::default()
                },
            );
        }
    }
    draw_text_ex(
        text,
        x,
        y,
        TextParams {
            font: f,
            font_size: px_size,
            color: fill,
            ..Default::default()
        },
    );
}

const DIGIT_W: f32 = 8.0 * S;
const DIGIT_H: f32 = 10.0 * S;
const DIGIT_GAP: f32 = -2.0 * S;

fn number(v: &View, art: &Art, text: &str, right_x: f32, cy: f32) {
    let n = text.chars().count() as f32;
    if n == 0. {
        return;
    }
    let mut x = right_x - (n * DIGIT_W + (n - 1.0) * DIGIT_GAP);
    let y = cy - DIGIT_H / 2.0;
    for ch in text.chars() {
        let idx = match ch {
            '0'..='9' => ch as usize - '0' as usize,
            '+' => 10,
            ':' => 11,
            _ => continue,
        };
        v.frame(&art.numbers, 1., 12., idx, x, y, DIGIT_W, DIGIT_H, WHITE);
        x += DIGIT_W + DIGIT_GAP;
    }
}

// The web timer tween runs for 2 s and counts down to 00:00.
pub(super) const COUNT_SECS: f32 = 2.0;

pub(super) fn countdown_time(final_secs: i32, t: f32) -> i32 {
    let left = 1.0 - (t / COUNT_SECS).clamp(0.0, 1.0);
    (final_secs as f32 * left).floor().max(0.0) as i32
}

pub(super) fn draw(v: &View, a: &Assets, g: &Game, profile: &Profile, mouse: Vec2) {
    let t = g.results_t;
    let cx = 400.0;
    let cy = 300.0;
    let art = &a.results;
    v.tex(
        &art.panel,
        cx - 238.0 * S / 2.0,
        cy - 258.0 * S / 2.0,
        238.0 * S,
        258.0 * S,
    );
    let title_stroke = Color::new(139. / 255., 69. / 255., 19. / 255., 1.);
    web_text(
        v,
        art.bold.as_ref(),
        "Level score",
        cx,
        cy - 110.0 * S,
        20.0 * S,
        WHITE,
        Some((title_stroke, 1.6)),
    );

    let icon_x = cx - 80.0 * S;
    let text_x = cx - 45.0 * S;
    let value_x = cx + 20.0 * S;
    let rows = [(-70.0, -68.0), (-40.0, -38.0), (-10.0, -8.0), (20.0, 22.0)];
    let frame = (t * 16.0) as usize % 16;
    let icon = 20.0 * S;

    // Coins row
    let r = rows[0];
    v.frame(&art.coin, 1., 16., frame, icon_x - icon / 2.0, cy + r.0 * S - icon / 2.0, icon, icon, WHITE);
    web_text(v, art.futura.as_ref(), "Coins:", text_x, cy + r.0 * S, 12.0 * S, WHITE, None);
    let money = counted(g.earned_coins, t);
    number(v, art, &money.to_string(), value_x, cy + r.1 * S);

    // Time row
    let r = rows[1];
    v.frame(&art.clock, 1., 16., frame, icon_x - icon / 2.0, cy + r.0 * S - icon / 2.0, icon, icon, WHITE);
    web_text(v, art.futura.as_ref(), "Time:", text_x, cy + r.0 * S, 12.0 * S, WHITE, None);
    let time_now = countdown_time(g.time.floor() as i32, t);
    number(v, art, &fmt_time(time_now as f32), value_x, cy + r.1 * S);

    // Bonus row
    let r = rows[2];
    let (bonus, medal, _) = g.stars_earned();
    let star_w = 20.0 * S;
    let star_h = 18.0 * S;
    v.tex(&art.star, icon_x - star_w / 2.0, cy + r.0 * S - star_h / 2.0, star_w, star_h);
    web_text(v, art.futura.as_ref(), "Bonus:", text_x, cy + r.0 * S, 12.0 * S, WHITE, None);
    number(v, art, &bonus.max(0).to_string(), value_x, cy + r.1 * S);

    // Bank row
    let r = rows[3];
    let bank_icon = 14.0 * S;
    v.tex(&art.bank, icon_x - bank_icon / 2.0, cy + r.0 * S - bank_icon / 2.0, bank_icon, bank_icon);
    web_text(v, art.futura.as_ref(), "Bank:", text_x, cy + r.0 * S, 12.0 * S, WHITE, None);
    let old_bank = (profile.money_earned_total - g.earned_coins).max(0);
    let bank = old_bank + money;
    number(v, art, &bank.to_string(), value_x, cy + r.1 * S);

    // Gold/silver cup appears when the time tween ends, as in showWin().
    if !g.endless && t >= COUNT_SECS {
        let cup = match medal {
            "GOLD" => Some((&art.gold_cup, "GOLD")),
            "SILVER" => Some((&art.silver_cup, "SILVER")),
            _ => None,
        };
        if let Some((tex, label)) = cup {
            let size = 86.0 * 0.9 * S;
            let cup_x = cx + 62.0 * S;
            let cup_y = cy - 35.0 * S;
            v.tex(tex, cup_x - size / 2.0, cup_y - size / 2.0, size, size);
            let yellow = Color::new(1.0, 1.0, 0.0, 1.0);
            web_text(
                v,
                art.futura.as_ref(),
                label,
                cx + 62.0 * S,
                cy + 15.0 * S,
                12.0 * S,
                yellow,
                Some((yellow, 1.0)),
            );
        }
    }

    // Ok button at web (450, 468.75), frame 0 normal / 1 hover.
    let hover = in_rect(mouse, OK.x, OK.y, OK.w, OK.h);
    let bf = usize::from(hover);
    let (bx, by, bw, bh) = (400.0 - 64.0 * S / 2.0, 300.0 + 90.0 * S - 24.0 * S / 2.0, 64.0 * S, 24.0 * S);
    v.frame(&art.button, 1., 4., bf, bx, by, bw, bh, WHITE);
    web_text(
        v,
        art.futura.as_ref(),
        "Ok",
        400.0,
        300.0 + 89.0 * S,
        10.0 * S,
        WHITE,
        None,
    );
}

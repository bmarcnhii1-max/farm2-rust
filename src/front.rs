use super::*;

pub(super) struct Front {
    panel: Texture2D,
    scenery: Texture2D,
    nodes: [Texture2D; 4],
}
impl Front {
    pub(super) fn sheet(&self, v: &View, cx: f32) {
        // Preserve the curls at both ends when stretching the parchment.
        for (sy, sh, y, h) in [
            (0., 60., 91., 57.),
            (60., 160., 148., 302.),
            (220., 60., 450., 57.),
        ] {
            v.tex_ex(
                &self.panel,
                cx - 162.,
                y,
                324.,
                h,
                Some(Rect {
                    x: 0.,
                    y: sy,
                    w: 372.,
                    h: sh,
                }),
                false,
                WHITE,
            );
        }
    }
    pub(super) async fn load() -> Self {
        Self {
            panel: tx("assets/front_panel.png").await,
            scenery: tx("assets/front_scenery.png").await,
            nodes: [
                tx("assets/front_new.png").await,
                tx("assets/front_gold.png").await,
                tx("assets/front_silver.png").await,
                tx("assets/front_passed.png").await,
            ],
        }
    }
}

// Exact web menu: stage 480x320 scaled to 900x600 (virtual x = web x - 50).
pub(super) fn draw_menu_bg(v: &View, a: &Assets, _t: f32) {
    clear_background(BLACK);
    let art = &a.results;
    // main/back_main_menu 570x320 logical, centred at stage (240,160)
    v.tex(&art.menu_back, 400. - 570. * 1.875 / 2., 0., 570. * 1.875, 600.);
    // main/logo_en 244x118 logical, centred at stage (240,65)
    v.tex(&art.menu_logo, 400. - 244. * 1.875 / 2., 65. * 1.875 - 118. * 1.875 / 2., 244. * 1.875, 118. * 1.875);
    // main/main_menu_panel 186x140, child of logo at (0,140)
    let panel_y = (65. + 140.) * 1.875;
    v.tex(&art.menu_panel, 400. - 186. * 1.875 / 2., panel_y - 140. * 1.875 / 2., 186. * 1.875, 140. * 1.875);
    // flags/en 32x32 at panel-relative (164,-170), scale 1.3
    let flag = 32. * 1.3 * 1.875;
    let fx = 400. + 164. * 1.875;
    let fy = panel_y - 170. * 1.875;
    v.tex(&art.flag, fx - flag / 2., fy - flag / 2., flag, flag);
}

fn available(p: &Profile, i: usize) -> bool {
    i == 0 || p.completed[i] || p.completed[ROUTE[i].2]
}
fn pick(p: &Profile, m: Vec2) -> Option<usize> {
    (0..ROUTE.len())
        .filter(|&i| available(p, i) && m.distance(map_marker_pos(i)) < 24.)
        .min_by(|&i, &j| {
            m.distance(map_marker_pos(i))
                .total_cmp(&m.distance(map_marker_pos(j)))
        })
}

pub(super) fn draw_route(
    v: &View,
    a: &Assets,
    p: &Profile,
    m: Vec2,
    clicked: bool,
    t: f32,
) -> Option<usize> {
    clear_background(BLACK);
    v.tex(&a.map_back, 0., 0., 800., 600.);
    let active = |i: usize| i == 0 || p.completed.get(i).copied().unwrap_or(false);
    for &(start, end, src, d) in SCENERY {
        if active(start) && !active(end) {
            v.tex_ex(
                &a.front.scenery,
                d.x,
                d.y,
                d.w,
                d.h,
                Some(src),
                false,
                WHITE,
            );
        }
    }
    v.tex(&a.map_panel, 0., 541., 800., 60.);
    let hover = pick(p, m);
    for (i, def) in LEVELS90.iter().enumerate() {
        if !available(p, i) {
            continue;
        }
        let pos = map_marker_pos(i);
        let state = if !p.completed[i] {
            0
        } else {
            match p.best[i] {
                Some(time) if time < def.gold => 1,
                Some(time) if time < def.silver => 2,
                _ => 3,
            }
        };
        let r = if state == 0 {
            27. + 2. * (t * 3.).sin()
        } else {
            24.
        };
        let frame = if hover == Some(i) { 1 } else { 0 };
        v.frame(
            &a.front.nodes[state],
            1.,
            3.,
            frame,
            pos.x - r,
            pos.y - r,
            2. * r,
            2. * r,
            WHITE,
        );
    }
    if clicked {
        hover
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn map_buttons_leave_level_centers_clear() {
        for i in 0..90 {
            let pos = map_marker_pos(i);
            for center in [SHOP_X,MENU_X] {
                assert!(!in_rect(pos,center-80.,537.,160.,70.),"level {}",i+1);
            }
        }
    }
    #[test]
    fn branches_and_clicks() {
        let mut p = Profile::new();
        assert_eq!(pick(&p, vec2(310., 495.)), Some(0));
        assert_eq!(pick(&p, vec2(345., 525.)), None);
        p.completed[..6].fill(true);
        assert!(available(&p, 6) && available(&p, 60));
        assert!(!available(&p, 61));
        p.completed.fill(true);
        for i in 0..90 {
            assert_eq!(pick(&p, map_marker_pos(i)), Some(i));
        }
    }
}

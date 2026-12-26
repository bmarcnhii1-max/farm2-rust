use super::*;
mod debris;
pub(super) use debris::Debris;

pub(super) const DEPOT: Vec2 = Vec2::new(363., 500.);
const RUN_SPEED: f32 = 600.; // RunningBearSpeed for all four bears

// Game.xml BuildingPlaces p0..p5: BuildingPos + BearCollisionRect = world rect.
// Left escape uses places 0,1,2; right escape uses places 3,4,5.
const PLACE_RECT: [[f32; 4]; 6] = [
    [94., 182., 214., 232.], [75., 324., 195., 374.], [75., 461., 195., 511.],
    [561., 180., 681., 230.], [600., 315., 720., 365.], [600., 462., 720., 512.],
];

// 0x412a50: occupied building row for the escape side and y, or detour point 0x412b40.
fn occupied_row(origin: Vec2, right: bool, occupied: &[bool; 6]) -> Option<(usize, f32)> {
    let base = if right { 3 } else { 0 };
    let mid01 = (PLACE_RECT[base][3] + PLACE_RECT[base + 1][1]) * 0.5;
    let mid12 = (PLACE_RECT[base + 1][3] + PLACE_RECT[base + 2][1]) * 0.5;
    let slot = if origin.y < mid01 { base } else if origin.y <= mid12 { base + 1 } else { base + 2 };
    occupied[slot].then_some((base, mid01))
}

fn detour_point(origin: Vec2, right: bool, occupied: &[bool; 6], u: f32) -> Option<Vec2> {
    let (base, mid01) = occupied_row(origin, right, occupied)?;
    let (a, b): (usize, usize) = if origin.y < mid01 { (base, base + 1) } else { (base + 1, base + 2) };
    let (ra, rb) = (PLACE_RECT[a], PLACE_RECT[b]);
    let x = (ra[0] + ra[2] + rb[0] + rb[2]) * 0.25;
    // 0x412b40: y = y2(a) + (0.2 + 0.8*u) * (y1(b) - y2(a)).
    let y = ra[3] + (0.2 + 0.8 * u.clamp(0., 1.)) * (rb[1] - ra[3]);
    Some(vec2(x, y))
}

// Departing bears are visual only; they cannot be targeted or damage the farm.
pub(super) struct Escape {
    pub(super) btype: u8,
    origin: Vec2,
    elapsed: f32,
    right: bool,
    path: Vec<Vec2>,
    total: f32,
}

impl Escape {
    fn build(btype: u8, origin: Vec2, elapsed: f32, right: bool,
             occupied: &[bool; 6], u: f32) -> Self {
        let edge = vec2(if right { 850. } else { -50. }, 0.);
        let mut path = Vec::new();
        // Panda/Brown detour (0x412a50) only when its selected building place is occupied.
        if let Some(d) = if btype <= 1 { detour_point(origin, right, occupied, u) } else { None } {
            path.push(d);
            path.push(vec2(edge.x, d.y));
        } else {
            path.push(vec2(edge.x, origin.y));
        }
        let mut prev = origin;
        let mut total = 0.;
        for &p in &path { total += prev.distance(p); prev = p; }
        Self { btype, origin, elapsed, right, path, total }
    }

    pub(super) fn new(btype: u8, origin: Vec2, elapsed: f32, occupied: &[bool; 6]) -> Self {
        // cGame::startRunningBearEffect: random side, no preference for nearest edge.
        let right = rand::gen_range(0, 2) == 0;
        let u = rand::gen_range(0., 1.);
        Self::build(btype, origin, elapsed, right, occupied, u)
    }

    #[cfg(test)]
    fn with_direction(btype: u8, origin: Vec2, elapsed: f32, right: bool) -> Self {
        Self::build(btype, origin, elapsed, right, &[false; 6], 0.)
    }

    #[cfg(test)]
    fn with_scenario(btype: u8, origin: Vec2, elapsed: f32, right: bool,
                     occupied: &[bool; 6], u: f32) -> Self {
        Self::build(btype, origin, elapsed, right, occupied, u)
    }

    pub(super) fn right(&self) -> bool { self.right }

    pub(super) fn pos(&self) -> Vec2 {
        let mut left = RUN_SPEED * self.elapsed;
        let mut prev = self.origin;
        for &p in &self.path {
            let d = prev.distance(p);
            if left <= d { return prev + (p - prev).normalize_or_zero() * left; }
            left -= d;
            prev = p;
        }
        prev
    }

    // Target edge is x=-50 or x=850; the effect ends at the end of its route.
    pub(super) fn visible(&self) -> bool {
        self.elapsed * RUN_SPEED < self.total
    }
}

fn break_frame(remaining: f32) -> usize {
    pet_frame(0.5 - remaining, 0.5, false)
}

fn cage_offset(bt: u8) -> Vec2 {
    let height = [40., 40., 44., 46.][bt.min(3) as usize];
    vec2(0., height - if bt == 3 { 40. } else { 50. })
}

pub(super) fn draw_break(v: &View, a: &Assets, p: &Profile, bt: u8, pos: Vec2, remaining: f32) {
    let sheet = &a.cage_break[p.upgrades[2].min(3) as usize];
    let y = pos.y + cage_offset(bt).y;
    v.frame(sheet, 3., 6., break_frame(remaining), pos.x - 80., y - 80., 160., 160., WHITE);
}

pub(super) fn draw_escapes(v: &View, a: &Assets, p: &Profile, g: &Game) {
    for pr in &g.products {
        if pr.flying.is_some() { continue; }
        if let Prod::CagedBear(n) = pr.prod {
            let remaining = pr.prod.field_times().0 - pr.age;
            if !(0. ..=0.5).contains(&remaining) { continue; }
            let bt = n - 1;
            let (s, cols, rows, _) = Bear::animation(bt, Motion::Idle);
            v.frame(&a.caged[&n], cols, rows, break_frame(remaining),
                pr.pos.x - s/2., pr.pos.y - s/2., s, s, WHITE);
            draw_break(v, a, p, bt, pr.pos, remaining);
        }
    }
    for d in &g.debris { d.draw(v, a); }
    for e in &g.fleeing {
        let pos = e.pos();
        let (s, cols, rows, period) = Bear::animation(e.btype, Motion::Left);
        let sheet = &a.bear_by_type[&(e.btype, "left")];
        v.frame_ex(sheet, cols, rows, pet_frame(e.elapsed, period, true),
            pos.x - s/2., pos.y - s/2., s, s, e.right(), WHITE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scheduled_panda() -> (Game, Profile) {
        let mut p = Profile::new();
        let mut g = Game::new(2, false, &p);
        g.stage = GameStage::Playing;
        g.animals.clear();
        g.time = 39.75;
        g.update(0.25, &mut p);
        assert_eq!(g.bears.len(), 1);
        let b = &mut g.bears[0];
        b.pos = vec2(400.,300.);
        b.fall_delay = 1.0;
        b.arrival_age = 0.0;
        (g,p)
    }

    #[test]
    fn bear_fall_prevents_early_click_and_freezes_on_pause() {
        let (mut g, mut p) = scheduled_panda();
        let pos = g.bears[0].pos;
        assert!(!g.bears[0].hit(pos,&p));
        g.paused_menu = true;
        g.update(5., &mut p);
        g.paused_menu = false;
        g.update(1.375, &mut p);
        assert!(!g.bears[0].hit(pos,&p));
        g.update(0.025, &mut p);
        assert!(g.bears[0].hit(pos,&p));
    }

    #[test]
    fn bear_fall_dog_only_counts_ground_contact() {
        let (mut g, mut p) = scheduled_panda();
        g.spawn_animal(Kind::Dog, true);
        g.animals[0].pos = g.bears[0].pos;
        g.update(1.25, &mut p);
        assert!(!g.bears[0].held);
        g.update(0.25, &mut p);
        // Landing at 1.0 + (600-30)/1500 = 1.38; 1.50 - 1.38 = 0.12 s.
        assert!((g.bears[0].scare_time - 0.12).abs() < 0.0001);
    }

    #[test]
    fn bear_fall_does_not_kill_until_landing() {
        let (mut g, mut p) = scheduled_panda();
        g.update(1.3, &mut p);
        g.spawn_animal(Kind::Chicken, true);
        g.animals[0].pos = g.bears[0].pos;
        g.update(0.05, &mut p);
        assert!(!g.pets_lost);
        g.update(0.2, &mut p);
        assert!(g.pets_lost);
    }

    #[test]
    fn bear_fall_lands_on_same_tick_with_split_steps() {
        let (mut g,mut p) = scheduled_panda();
        for dt in [1.,0.20,0.10,0.08] { g.update(dt,&mut p); }
        let b = &g.bears[0];
        assert!(b.hit(b.pos,&p), "arrival age {}",b.arrival_age);
        assert_eq!(b.draw_pos(),b.pos);
    }

    #[test]
    fn bear_fall_uses_xml_delay_range_and_exact_positions() {
        let mut p = Profile::new();
        let mut g = Game::new(0, false, &p);
        let allowed = [vec2(280.,220.), vec2(400.,200.), vec2(400.,300.)];
        for _ in 0..64 {
            g.add_bear(0, 0.);
            let b = g.bears.pop().unwrap();
            assert!(allowed.contains(&b.pos), "unexpected fall position {:?}", b.pos);
            assert!((0.0..2.0).contains(&b.fall_delay), "delay {}", b.fall_delay);
        }
        g.add_bear(0, 0.);
        let b = &mut g.bears[0];
        b.fall_delay = 0.5;
        b.arrival_age = 0.49;
        assert!(b.falling() && !b.hit(b.pos, &p));
        b.arrival_age = 0.5;
        assert!(!b.falling() && !b.landed());
    }

    #[test]
    fn bear_fall_offsets_and_linear_speed_for_each_type() {
        let (mut g, _) = scheduled_panda();
        for (bt,offset,duration) in [(0,30.,0.38),(1,40.,560./1500.),(2,44.,556./1500.),(3,46.,554./1500.)] {
            let b = &mut g.bears[0];
            b.btype = bt;
            b.fall_delay = 1.;
            let ground = 300. + offset;
            b.arrival_age = 1.;
            assert_eq!(b.draw_pos().y, ground - 600.);
            b.arrival_age = 1.2;
            assert!((b.draw_pos().y - (ground - 600. + 1500.*0.2)).abs() < 0.001);
            b.arrival_age = 1. + duration - 0.001;
            assert!((b.draw_pos().y - (300. - 1.5)).abs() < 0.001, "type {bt}");
            b.arrival_age = 1. + duration;
            assert!(b.landed());
            assert_eq!(b.draw_pos(), b.pos);
        }
    }

    #[test]
    fn bear_fall_endless_and_level_preserve_time_past_spawn() {
        for endless in [false,true] {
            let mut p = Profile::new();
            let mut g = Game::new(2,endless,&p);
            g.stage = GameStage::Playing;
            g.animals.clear();
            if endless { g.spawn_animal(Kind::Chicken, true); }
            g.time = 39.75;
            g.endless_bear_t = 0.25;
            g.update(1.5,&mut p);
            if endless {
                // Timer decrements while positive; the wave spawns when it is
                // already <= 0 (next frame), count 1..=2 (BearCount "1 3").
                assert!(g.bears.is_empty());
                g.update(0.01,&mut p);
                assert!((1..=2).contains(&g.bears.len()));
                assert!((60.0..=300.0).contains(&g.endless_bear_t));
            } else {
                assert_eq!(g.bears.len(),1);
            }
            assert!((0.0..2.0).contains(&g.bears[0].fall_delay));
        }
    }

    #[test]
    fn endless_bear_wave_types_follow_farm_animal_lists() {
        // 0x41fce0 / 0x418290: candidate bear types depend on the highest
        // farm animal kind present (Chicken -> [0,1], Pig -> [0,1,2],
        // Cow -> [1,2,3], Ostrich -> [2,3], none -> empty).
        let cases: [(Option<Kind>, &[u8]); 5] = [
            (None, &[]),
            (Some(Kind::Chicken), &[0, 1]),
            (Some(Kind::Pig), &[0, 1, 2]),
            (Some(Kind::Cow), &[1, 2, 3]),
            (Some(Kind::Ostrich), &[2, 3]),
        ];
        for (animal, allowed) in cases {
            let mut p = Profile::new();
            let mut g = Game::new(0, true, &p);
            g.stage = GameStage::Playing;
            g.animals.clear();
            if let Some(k) = animal { g.spawn_animal(k, true); }
            g.endless_bear_t = 0.0;
            g.update(0.01, &mut p);
            assert!((60.0..=300.0).contains(&g.endless_bear_t));
            if allowed.is_empty() {
                assert!(g.bears.is_empty(), "no farm animals -> no endless bears");
            } else {
                assert!(!g.bears.is_empty());
                assert!(g.bears.iter().all(|b| allowed.contains(&b.btype)),
                    "{animal:?}: {:?} not in {allowed:?}", g.bears.iter().map(|b| b.btype).collect::<Vec<_>>());
            }
        }
    }

    #[test]
    fn bear_fall_uses_standalone_pictures() {
        for (folder,size) in [("Bear0Panda",100),("Bear1Brown",128),
                              ("Bear2Grizzly",162),("Bear3White",160)] {
            let bytes = std::fs::read(format!("assets/Game_Pets_{folder}_pic.png")).unwrap_or_default();
            assert!(bytes.len()>24,"missing {folder} picture");
            assert_eq!(u32::from_be_bytes(bytes[16..20].try_into().unwrap()),size);
            assert_eq!(u32::from_be_bytes(bytes[20..24].try_into().unwrap()),size);
        }
    }

    #[test]
    fn bear_fall_shadow_dimensions() {
        for (folder,w,h) in [("Bear0Panda",60,28),("Bear1Brown",88,32),
                             ("Bear2Grizzly",122,36),("Bear3White",102,36)] {
            let bytes = std::fs::read(format!("assets/Game_Pets_{folder}_shadow.png")).unwrap_or_default();
            assert!(bytes.len()>24,"missing {folder} shadow");
            assert_eq!(u32::from_be_bytes(bytes[16..20].try_into().unwrap()),w);
            assert_eq!(u32::from_be_bytes(bytes[20..24].try_into().unwrap()),h);
        }
    }

    fn goods(prod: Prod, x: f32) -> Product {
        let pos = vec2(x, 300.);
        Product { prod, pos, age: 0., flying: None, from: pos, dest: Dest::Depot }
    }

    fn cat_game(level: u8) -> (Game, Profile) {
        let mut p = Profile::new();
        p.upgrades[6] = level;
        let mut g = Game::new(0, false, &p);
        g.stage = GameStage::Playing;
        g.animals.clear();
        g.spawn_animal(Kind::Cat, true);
        g.animals[0].pos = vec2(300., 300.);
        g.products = vec![goods(Prod::Egg, 330.), goods(Prod::Milk, 450.)];
        (g, p)
    }

    #[test]
    fn cat_stupid_is_random_and_smart_is_nearest() {
        // ML layout from Cat.xml: first ProbStupid zeros, then ProbSmart ones.
        for (level, ordinary, smart) in [(0,1,0), (1,2,1), (2,1,2), (3,0,1)] {
            let (mut g, p) = cat_game(level);
            // Vec order differs from distance: Milk is first/random, Egg is nearest.
            g.products = vec![goods(Prod::Milk, 450.), goods(Prod::Egg, 330.)];
            let mut eggs = 0;
            for ticket in 0..ordinary + smart {
                let i = g.cat_target(&g.animals[0], &p,
                    |limit| { assert_eq!(limit, ordinary + smart); ticket },
                    |limit| { assert_eq!(limit, 2); 0 }).unwrap();
                if g.products[i].prod == Prod::Egg { eggs += 1; }
            }
            assert_eq!(eggs, smart, "level {level}");
        }
    }

    #[test]
    fn cat_level3_smart_uses_first_product_of_nearest_type() {
        for (level, ticket, expected_x) in [(2, 1, 330.), (3, 0, 360.)] {
            let (mut g, p) = cat_game(level);
            // Nearest is Milk at 330; Cat3 collects all Milk in container order,
            // where the older Milk at 360 comes first.
            g.products = vec![goods(Prod::Milk, 360.), goods(Prod::Milk, 330.), goods(Prod::Egg, 400.)];
            let i = g.cat_target(&g.animals[0], &p, |_| ticket, |_| panic!("smart never rolls random")).unwrap();
            assert_eq!(g.products[i].pos, vec2(expected_x, 300.), "level {level}");
        }
    }

    #[test]
    fn cat_keeps_target_until_removed_then_reselects() {
        let (mut g, mut p) = cat_game(3);
        g.update(0.1, &mut p);
        g.products.push(goods(Prod::Cake, 315.));
        g.update(0.1, &mut p);
        assert_eq!(g.animals[0].target, Some(vec2(330., 300.)));
        g.products.remove(0);
        g.update(0.1, &mut p);
        assert_eq!(g.animals[0].target, Some(vec2(315., 300.)));
    }

    #[test]
    fn cat_rechecks_space_and_skips_goods_in_transit() {
        let (mut g, mut p) = cat_game(3);
        g.update(0.1, &mut p);
        assert_eq!(g.animals[0].target, Some(vec2(330., 300.)));
        let mut cake = goods(Prod::Cake, 310.);
        cake.flying = Some(0.);
        g.products.push(cake);
        g.depot.insert(Prod::Egg, 20);
        g.update(0.1, &mut p);
        assert_eq!(g.animals[0].target, Some(vec2(330., 300.)));
        g.depot.insert(Prod::Egg, 56);
        g.update(0.1, &mut p);
        assert!(g.animals[0].target.is_none());
    }

    #[test]
    fn cat_skips_caged_bears_and_other_cats_claims() {
        let (mut g, mut p) = cat_game(3);
        g.products = vec![goods(Prod::CagedBear(1), 310.), goods(Prod::Egg, 330.), goods(Prod::Milk, 450.)];
        g.update(0.1, &mut p);
        assert_eq!(g.animals[0].target, Some(vec2(330., 300.)));
        let first = g.animals[0].id;
        g.spawn_animal(Kind::Cat, true);
        g.animals[1].pos = vec2(300., 300.);
        g.animals[1].target = None;
        g.animals[1].cat_product = None;
        g.update(0.1, &mut p);
        assert_eq!(g.animals[0].id, first);
        assert_eq!(g.animals[0].cat_product, Some(Prod::Egg));
        assert_eq!(g.animals[1].cat_product, Some(Prod::Milk));
    }

    #[test]
    fn cat_does_not_reroll_or_confuse_overlapping_goods() {
        let (mut g, mut p) = cat_game(3);
        g.products[0].pos = g.products[1].pos;
        g.update(0.1, &mut p);
        let i = g.cat_target(&g.animals[0], &p, |_| panic!("unexpected behavior reroll"), |_| panic!("unexpected product reroll"));
        assert_eq!(i, Some(0));
        g.products[1].flying = Some(0.);
        g.update(0.1, &mut p);
        assert_eq!(g.animals[0].cat_product, Some(Prod::Egg));
    }

    #[test]
    fn dog_selects_random_available_bear_not_nearest() {
        let mut p = Profile::new();
        let mut g = Game::new(0, false, &p);
        g.stage = GameStage::Playing;
        g.animals.clear();
        g.spawn_animal(Kind::Dog, true);
        g.animals[0].pos = vec2(200., 300.);
        g.spawn_bear(0);
        g.spawn_bear(0);
        g.bears[0].pos = vec2(220., 300.); // nearest
        g.bears[1].pos = vec2(700., 300.); // far
        g.bears[0].arrival_age = 10.;
        g.bears[1].arrival_age = 10.;
        assert_eq!(g.dog_target(&g.animals[0], &p, 0.1, 0., |_| 0), Some(0));
        assert_eq!(g.dog_target(&g.animals[0], &p, 0.1, 0., |_| 1), Some(1));
        // The container order, not distance, decides the random index.
        let mut seen = [false; 2];
        for _ in 0..64 {
            seen[g.dog_target(&g.animals[0], &p, 0.1, 0., |n| rand::gen_range(0, n)).unwrap()] = true;
        }
        assert_eq!(seen, [true, true]);
        // Helpers do not target held/caged/falling bears.
        g.bears[1].held = true;
        assert_eq!(g.dog_target(&g.animals[0], &p, 0.1, 0., |_| 1), Some(0));
    }

    #[test]
    fn dog_sleep_sheets_match_pack() {
        for (level, width, height) in [(0,225,450), (1,288,576), (2,380,380), (3,360,360)] {
            let path = format!("assets/Game_Pets_Dog{level}_gaw.png");
            let png = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
            assert_eq!(u32::from_be_bytes(png[16..20].try_into().unwrap()), width);
            assert_eq!(u32::from_be_bytes(png[20..24].try_into().unwrap()), height);
        }
    }

    #[test]
    fn helpers_remain_active_after_former_sleep_interval() {
        // farm2.exe writes SleepingTimePeriod/MaxVigilTime into cServicePet but
        // no executable code reads them or links cSleepingTask to a helper.
        for level in 0..4 {
            let mut p = Profile::new();
            p.upgrades[5] = level;
            p.upgrades[6] = level;
            let mut g = Game::new(0, false, &p);
            g.stage = GameStage::Playing;
            g.animals.clear();
            g.spawn_animal(Kind::Cat, true);
            g.spawn_animal(Kind::Dog, true);
            let cat_pos = g.animals[0].pos;
            g.animals[1].pos = vec2(300., 300.);
            g.update(33., &mut p);
            g.products.push(Product { prod: Prod::Egg, pos: cat_pos, age: 0., flying: None,
                from: cat_pos, dest: Dest::Depot });
            g.spawn_bear(0);
            g.bears[0].pos = vec2(420., 300.);
            g.update(3., &mut p);
            assert!(g.products.iter().any(|pr| pr.prod == Prod::Egg && pr.flying.is_some())
                || g.depot.contains_key(&Prod::Egg), "cat level {level} stopped working");
            assert!(g.animals[1].pos.x > 300., "dog level {level} stopped working");
        }
    }

    #[test]
    fn cage_progress_and_separate_pickup_match_tutorial() {
        for (level, clicks) in [10, 6, 4, 2].into_iter().enumerate() {
            let mut p = Profile::new();
            p.upgrades[2] = level as u8;
            let mut g = Game::new(0, false, &p);
            g.spawn_bear(level as u8);
            for _ in 1..clicks {
                assert_eq!(g.cage_click(0, &mut p), Click::Building);
                assert!((1..8).contains(&g.bears[0].cage_frame(&p)), "partial cage must be visible");
            }
            assert_eq!(g.cage_click(0, &mut p), Click::Caught);
            assert_eq!(p.bears_caged, 1);
            assert!(g.bears.is_empty());
            assert_eq!(g.products.len(), 1);
            assert_eq!(g.products[0].prod, Prod::CagedBear(level as u8 + 1));
            let pos = g.products[0].pos;
            g.stage = GameStage::Playing;
            g.update(0.02, &mut p);
            g.depot.insert(Prod::Egg, 60);
            field_click(&mut g, &p, pos, None);
            assert_eq!(g.products.len(), 1, "full warehouse rejects the cage");
            g.depot.clear();
            field_click(&mut g, &p, pos, None);
            assert!(g.products.is_empty());
            assert_eq!(g.depot.get(&Prod::CagedBear(level as u8 + 1)), Some(&1));
        }
    }

    #[test]
    fn caged_bear_breaks_on_field_at_own_product_lifespan() {
        for level in 0..4u8 {
            let mut p = Profile::new();
            p.upgrades[2] = level;
            let mut g = Game::new(0, false, &p);
            g.stage = GameStage::Playing;
            g.animals.clear();
            g.spawn_bear(0);
            for _ in 0..10 {
                if g.cage_click(0, &mut p) == Click::Caught { break; }
            }
            assert_eq!(g.products.len(), 1, "cage level {level}");
            g.update(9.9, &mut p);
            assert_eq!(g.products.len(), 1, "lifespan is 10 s at cage level {level}");
            g.update(0.2, &mut p);
            assert!(g.products.is_empty());
            assert!(g.bears.is_empty(), "escaped bear cannot return to combat");
            assert_eq!(g.bears_scared, 0);
        }
    }

    #[test]
    fn field_cage_warning_sound_starts_at_6_67_and_escape_only_at_expiry() {
        // cCagedBear::process: BrokeCageSound (+0x2f8, cage_breaking.wav)
        // from OwnProductLifespan - OwnProductWarningTime = 10 - 3.33 = 6.67 s
        // (0x48ccdf); at 10 s only RunningBearSound (0x48cdb0) is played.
        let mut p = Profile::new();
        let mut g = Game::new(0, false, &p);
        g.stage = GameStage::Playing;
        g.animals.clear();
        g.spawn_bear(0);
        for _ in 0..10 { if g.cage_click(0, &mut p) == Click::Caught { break; } }
        assert_eq!(g.products.len(), 1);
        g.sfx.clear();
        g.update(6.6, &mut p);
        assert!(!g.sfx.iter().any(|s| matches!(s, Sfx::CageWarning(..))), "no warning before 6.67 s");
        g.update(0.1, &mut p);
        assert_eq!(g.sfx.iter().filter(|s| matches!(s, Sfx::CageWarning(..))).count(), 1);
        assert!(!g.sfx.iter().any(|s| matches!(s, Sfx::CageEscape)));
        g.update(3.4, &mut p);
        assert!(g.products.is_empty());
        assert_eq!(g.sfx.iter().filter(|s| matches!(s, Sfx::CageWarning(..))).count(), 1, "warning fires once");
        assert_eq!(g.sfx.iter().filter(|s| matches!(s, Sfx::CageEscape)).count(), 1);
    }

    #[test]
    fn cage_encloses_panda_and_click_tracks_lower_edge() {
        let (mut g, mut p) = cat_game(0);
        g.products.clear();
        g.spawn_bear(0);
        g.bears[0].arrival_age = 10.;
        let pos = g.bears[0].pos;
        assert_eq!(g.bears[0].cage_center().y, pos.y - 10.);
        for _ in 0..10 { g.cage_click(0, &mut p); }
        assert!(g.bears.is_empty());
        assert_eq!(g.products[0].pos, pos);
        assert_eq!(g.products[0].prod, Prod::CagedBear(1));
    }

    #[test]
    fn escape_speed_random_side_and_edge_cleanup() {
        for bt in 0..4 {
            let left = Escape::with_direction(bt, vec2(300.,320.), 0.25, false);
            let right = Escape::with_direction(bt, vec2(300.,320.), 0.25, true);
            assert_eq!(left.pos(), vec2(150.,320.));
            assert_eq!(right.pos(), vec2(450.,320.));
            assert!(left.right() == false && right.right());
        }
        let left = Escape::with_direction(0, vec2(300.,300.), 0.55, false);
        assert!(left.visible());
        let left = Escape::with_direction(0, vec2(300.,300.), 0.59, false);
        assert!(!left.visible());
        // Random side must occur on both sides over repeated spawns.
        let mut sides = [false; 2];
        for _ in 0..64 {
            let e = Escape::new(0, vec2(400.,300.), 0., &[false; 6]);
            sides[usize::from(e.right())] = true;
        }
        assert_eq!(sides, [true, true]);
        for frame in 0..16 {
            assert_eq!(break_frame(0.5 - frame as f32 / 32.), frame);
        }
        assert_eq!(break_frame(0.), 15);
    }

    #[test]
    fn escape_detour_0x412a50_for_panda_and_brown_only_when_house_blocks() {
        // Panda, left edge, y=250 -> top-left place 0 occupied -> upper gap 0/1.
        let occ0 = [true, false, false, false, false, false];
        let e = Escape::with_scenario(0, vec2(400., 250.), 0.25, false, &occ0, 0.);
        assert_eq!(e.path, vec![vec2(144.5, 250.4), vec2(-50., 250.4)]);
        let p = e.pos();
        assert!(p.x > 249. && p.x < 251. && p.y > 250. && p.y < 250.5);
        let e2 = Escape::with_scenario(0, vec2(400., 250.), 0.5, false, &occ0, 0.);
        assert!((e2.pos().x - 100.00027).abs() < 0.01);
        assert!((e2.pos().y - 250.4).abs() < 0.001);

        // Brown, left, y=300 -> middle-left place 1 -> lower gap 1/2.
        let occ1 = [false, true, false, false, false, false];
        let e = Escape::with_scenario(1, vec2(400., 300.), 0., false, &occ1, 0.);
        assert_eq!(e.path, vec![vec2(135., 391.4), vec2(-50., 391.4)]);

        // Brown, right, y=340 -> middle-right place 4 -> lower gap 4/5.
        let occ4 = [false, false, false, false, true, false];
        let e = Escape::with_scenario(1, vec2(400., 340.), 0., true, &occ4, 0.);
        assert_eq!(e.path, vec![vec2(660., 384.4), vec2(850., 384.4)]);

        // Grizzly/White ignore blockers and run straight to the edge.
        for bt in [2, 3] {
            let e = Escape::with_scenario(bt, vec2(400., 250.), 0., false, &occ0, 0.);
            assert_eq!(e.path, vec![vec2(-50., 250.)]);
        }
        // Unoccupied selected row also keeps the straight route.
        let e = Escape::with_scenario(0, vec2(400., 250.), 0., false, &[false; 6], 0.);
        assert_eq!(e.path, vec![vec2(-50., 250.)]);

        // Full route ends at the final waypoint and is removed there.
        let total = e.total;
        let ended = Escape::with_scenario(0, vec2(400., 250.), (total + 1.) / RUN_SPEED,
            false, &occ0, 0.);
        assert!(!ended.visible());
        assert_eq!(ended.pos(), vec2(-50., 250.4));
    }

    #[test]
    fn cage_progress_decays_proportionally_to_broke_time() {
        // Up0: max=100, BuildSpeed=10, BrokeTime=6 -> 10 progress decays in 0.6 s.
        let mut p = Profile::new();
        let mut g = Game::new(0, false, &p);
        g.stage = GameStage::Playing;
        g.animals.clear();
        g.spawn_bear(0);
        g.cage_click(0, &mut p);
        assert_eq!(g.bears[0].cage_progress, 10);
        assert!((g.bears[0].cage_time - 0.6).abs() < 0.0001);
        g.update(0.59, &mut p);
        assert_eq!(g.bears[0].cage_progress, 10);
        g.update(0.02, &mut p);
        assert_eq!(g.bears[0].cage_progress, 0);
        // Up1: max=60, BrokeTime=8 -> 10 progress decays in 10/60*8 s.
        p.upgrades[2] = 1;
        g.spawn_bear(0);
        g.bears[0].cage_progress = 0;
        g.cage_click(1, &mut p);
        assert!((g.bears[1].cage_time - (10.0 / 60.0 * 8.0)).abs() < 0.0001);
    }

    #[test]
    fn escape_partial_cage_pause_overshoot_and_cleanup() {
        let mut p = Profile::new();
        let mut g = Game::new(0, false, &p);
        g.stage = GameStage::Playing;
        g.animals.clear();
        g.spawn_bear(0);
        g.cage_click(0, &mut p);
        g.update(6., &mut p);
        assert_eq!(g.bears[0].cage_progress, 0);
        assert!(g.debris.is_empty());
        assert!(g.fleeing.is_empty());
        g.bears[0].pos = vec2(300.,300.);
        for _ in 0..10 { g.cage_click(0, &mut p); }
        assert!(g.bears.is_empty());
        assert_eq!(g.products.len(), 1);
        g.products[0].age = 9.75;
        g.update(0.25, &mut p);
        let origin = g.fleeing[0].origin;
        assert_eq!(origin, vec2(300.,300.));
        assert_eq!(g.fleeing[0].pos(), vec2(300., 300.));
        assert_eq!(g.debris.len(), 1);
        assert_eq!(g.debris[0].age, 0.0);
        g.paused_menu = true;
        g.update(1., &mut p);
        assert_eq!(g.fleeing[0].pos(), vec2(300., 300.));
        assert_eq!(g.debris[0].age, 0.0);
        g.paused_menu = false;
        g.update(1.0, &mut p);
        assert!(g.fleeing.is_empty());
        assert!(matches!(g.sfx.as_slice(), [Sfx::CageEscape]));
    }

    #[test]
    fn escape_assets_for_every_cage() {
        for level in 1..=4 {
            let path = format!("assets/Game_Cages_break{level:02}.png");
            let png = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
            assert_eq!(u32::from_be_bytes(png[16..20].try_into().unwrap()), 480);
            assert_eq!(u32::from_be_bytes(png[20..24].try_into().unwrap()), 960);
        }
    }

    #[test]
    fn escape_does_not_attack_or_count_as_dog_capture() {
        let mut p = Profile::new();
        p.upgrades[2] = 3;
        let mut g = Game::new(0, false, &p);
        g.stage = GameStage::Playing;
        g.animals.clear();
        g.spawn_bear(2);
        g.bears[0].pos = vec2(400., 300.);
        g.cage_click(0, &mut p);
        g.cage_click(0, &mut p);
        g.update(11.75, &mut p);
        g.spawn_animal(Kind::Chicken, true);
        g.animals[0].pos = vec2(400., 300.);
        g.update(0.25, &mut p);
        assert!(!g.pets_lost);
        assert!(g.bears.is_empty());
        assert_eq!(g.bears_scared, 0);
        assert_eq!(p.bears_caged, 1);
    }

    #[test]
    fn sold_bear_cannot_escape() {
        let mut p = Profile::new();
        let mut g = Game::new(0, false, &p);
        g.stage = GameStage::Playing;
        let bear = Prod::CagedBear(1);
        g.depot.insert(bear, 1);
        g.load.insert(bear, 1);
        dispatch_truck(&mut g, &p);
        g.update(25.0, &mut p);
        assert!(g.bears.is_empty());
        assert!(g.debris.is_empty());
    }

    #[test]
    fn dog_chase_speed_is_twice_xml_speed() {
        // cDog::taskScareBear 0x47aed7..0x47af3d: step = Speed * (2*dt).
        for (lvl, speed) in [(0u8, 80.0f32), (1, 90.0), (2, 130.0), (3, 140.0)] {
            let mut p = Profile::new();
            p.upgrades[5] = lvl;
            let mut g = Game::new(0, false, &p);
            g.stage = GameStage::Playing;
            g.animals.clear();
            g.spawn_animal(Kind::Dog, true);
            g.animals[0].pos = vec2(100.0, 300.0);
            g.spawn_bear(0);
            let b = &mut g.bears[0];
            b.fall_delay = 0.0;
            b.arrival_age = 10.0;
            b.pos = vec2(500.0, 300.0);
            g.update(1.0, &mut p);
            assert!((g.animals[0].pos.x - (100.0 + speed)).abs() < 0.01,
                "level {lvl}: dog x {} expected {}", g.animals[0].pos.x, 100.0 + speed);
        }
    }

    #[test]
    fn dog_latches_target_bear_until_scare_finishes() {
        // cDog+0x3d4 target latch: process 0x47d280 re-evaluates only in state
        // 2 (every 0.5 s), task 0x47ade0 moves to the same bear, taskScareBear
        // 0x479b20 accumulates ScareTime on it and taskEndScareBear 0x47bbd0
        // resets state only after the scare completes.
        let mut p = Profile::new();
        p.upgrades[5] = 1; // Dog1: scare finishes with startRunningBearEffect
        let mut g = Game::new(0, false, &p);
        g.stage = GameStage::Playing;
        g.animals.clear();
        g.spawn_animal(Kind::Dog, true);
        g.animals[0].pos = vec2(100.0, 300.0);
        for x in [250.0, 620.0] {
            g.spawn_bear(0);
            let b = g.bears.last_mut().unwrap();
            b.fall_delay = 0.0;
            b.arrival_age = 10.0;
            b.pos = vec2(x, 300.0);
        }
        let ids: Vec<u64> = g.bears.iter().map(|b| b.id).collect();
        g.update(0.01, &mut p);
        let latched = g.animals[0].dog_target.expect("dog picks a target");
        assert!(ids.contains(&latched));
        for _ in 0..100 {
            g.update(0.01, &mut p);
            assert_eq!(g.animals[0].dog_target, Some(latched), "target switched mid-run");
        }
        let bp = g.bears.iter().find(|b| b.id == latched).unwrap().pos;
        let sign = if bp.x > 100.0 { 1.0 } else { -1.0 };
        // Dog1: Speed 45*2 = 90 px/s.
        assert!((g.animals[0].pos.x - (100.0 + sign * 90.0 * 1.01)).abs() < 1.0,
            "dog x {} target {:?}", g.animals[0].pos.x, bp);
        // Put the dog beside the latched bear: it holds that exact bear and
        // keeps it while the scare timer (Dog1 Panda ScareTime=3 s) runs.
        g.animals[0].pos = bp + vec2(50.0, 0.0);
        g.update(0.01, &mut p);
        assert_eq!(g.animals[0].dog_target, Some(latched));
        let b = g.bears.iter().find(|b| b.id == latched).unwrap();
        assert!(b.held && b.scare_time > 0.0);
        for _ in 0..250 { g.update(0.01, &mut p); }
        assert_eq!(g.animals[0].dog_target, Some(latched), "still latched during scare");
        for _ in 0..60 { g.update(0.01, &mut p); }
        assert!(g.bears.iter().all(|b| b.id != latched), "bear scared away");
        assert_eq!(g.animals[0].dog_target, None, "latch cleared after scare");
        assert_eq!(g.bears_scared, 1);
    }

    #[test]
    fn dog_holds_only_one_bear_and_reloads_before_next() {
        let mut p = Profile::new();
        p.upgrades[5] = 1; // Dog1: fleeing resolves the hold
        let mut g = Game::new(0, false, &p);
        g.stage = GameStage::Playing;
        g.animals.clear();
        g.spawn_animal(Kind::Dog, true);
        for _ in 0..2 {
            g.spawn_bear(0);
            g.bears.last_mut().unwrap().pos = g.animals[0].pos;
        }
        // Dog1 Panda ScareTime = 3 s; the second bear is not held until the
        // 0.5 s reload after the first hold finishes.
        g.update(3.0, &mut p);
        assert_eq!(g.bears.len(), 1);
        assert_eq!(g.bears_scared, 1);
        assert_eq!(g.bears[0].scare_time, 0.);
        for _ in 0..360 { g.update(0.01, &mut p); }
        assert!(g.bears.is_empty());
        assert_eq!(g.bears_scared, 2);
        assert!(g.debris.is_empty());
        assert_eq!(g.sfx.iter().filter(|s| matches!(s, Sfx::BearScared(0))).count(), 2);
    }

    #[test]
    fn bear_animal_table_matches_isbearcatch_0x48fd50() {
        // 2 = animal destroyed by bearDestroy (vtable+4),
        // 0 = ignored, 1 = bear flees (0x4267f0 + ScareFleeSound 0x424).
        let table: [[u8; 4]; 4] = [
            [2, 0, 1, 1], // Panda
            [2, 2, 0, 1], // Brown
            [2, 2, 2, 0], // Grizzly
            [2, 2, 2, 2], // White
        ];
        let kinds = [Kind::Chicken, Kind::Pig, Kind::Cow, Kind::Ostrich];
        for bt in 0..4u8 {
            for (k, kind) in kinds.iter().enumerate() {
                let mut p = Profile::new();
                let mut g = Game::new(0, false, &p);
                g.stage = GameStage::Playing;
                g.animals.clear();
                g.spawn_bear(bt);
                g.bears[0].pos = vec2(300., 300.);
                g.bears[0].fall_delay = 0.;
                g.bears[0].arrival_age = 10.;
                g.spawn_animal(*kind, true);
                g.animals[0].pos = vec2(320., 300.);
                // Trigger the 0.5 s reload scan right away so the animal
                // cannot wander out of the 30 px radius first.
                g.bears[0].eat_timer = 0.5;
                g.update(0.01, &mut p);
                match table[bt as usize][k] {
                    2 => {
                        assert!(g.animals.is_empty(), "bear {bt} {kind:?} should destroy");
                        assert!(g.pets_lost);
                        assert_eq!(g.bears.len(), 1);
                    }
                    0 => {
                        assert!(g.animals[0].alive(), "bear {bt} {kind:?} should ignore");
                        assert!(!g.pets_lost);
                        assert_eq!(g.bears.len(), 1);
                    }
                    _ => {
                        assert!(g.animals[0].alive(), "bear {bt} {kind:?} animal survives");
                        assert!(g.bears.is_empty(), "bear {bt} {kind:?} should flee");
                        assert_eq!(g.fleeing.len(), 1);
                        assert_eq!(g.sfx.iter().filter(|s| matches!(s, Sfx::BearScared(_))).count(), 1);
                    }
                }
            }
        }
    }
    #[test]
    fn bear_destroys_cat_within_radius_but_not_dog() {
        // cCat::isBearCatch 0x4723d0 returns 2 for any bear within radius 30
        // and cCat::bearDestroy 0x476d70 clears claims/target and removes the
        // cat; cDog has no cBearDestroying subobject and is never a reactor.
        for kind in [Kind::Cat, Kind::Dog] {
            let mut p = Profile::new();
            let mut g = Game::new(0, false, &p);
            g.stage = GameStage::Playing;
            g.animals.clear();
            g.spawn_bear(0); // Panda
            g.bears[0].pos = vec2(300., 300.);
            g.bears[0].fall_delay = 0.;
            g.bears[0].arrival_age = 10.;
            g.bears[0].eat_timer = 0.5;
            g.bears[0].spawn_time = g.time;
            g.spawn_animal(kind, true);
            g.animals[0].pos = vec2(320., 300.);
            if kind == Kind::Cat {
                // Cat claims this product during the same tick before the
                // bear destroys it; bearDestroy must clear that claim.
                let ppos = vec2(400., 300.);
                g.products.push(Product { prod: Prod::Egg, pos: ppos, age: 0.,
                    flying: None, from: ppos, dest: Dest::Depot });
            }
            g.update(0.01, &mut p);
            match kind {
                Kind::Cat => {
                    assert!(g.animals.is_empty(), "cat within 30 px must be destroyed");
                    assert!(g.pets_lost);
                    assert!(g.cat_claims.is_empty(), "cat claims must be cleared");
                    assert_eq!(g.spin_fx.len(), 1, "cCat::bearDestroy 0x4120a0 effect");
                    assert!(matches!(g.spin_fx[0].target, SpinTarget::Pet(Kind::Cat)));
                }
                _ => {
                    assert_eq!(g.animals.len(), 1, "dog is not destroyed by a bear");
                    assert_eq!(g.animals[0].kind, Kind::Dog);
                    assert!(!g.pets_lost);
                }
            }
        }
    }

    #[test]
    fn bear_landing_plays_bear_boom_sound_once() {
        // 0x486e90 (bear landing/bounce task finish, kind+0x3d0 == 6):
        // plays game+0x5cc = Game.xml BearBoomSound (bear_landing.wav).
        let (mut g, mut p) = scheduled_panda();
        g.sfx.clear();
        g.update(1.3, &mut p);
        assert!(!g.sfx.iter().any(|s| matches!(s, Sfx::BearLanding)), "still falling");
        g.update(0.08, &mut p); // landing at fall_delay 1.0 + 0.38
        assert_eq!(g.sfx.iter().filter(|s| matches!(s, Sfx::BearLanding)).count(), 1);
        g.update(1.5, &mut p);
        assert_eq!(g.sfx.iter().filter(|s| matches!(s, Sfx::BearLanding)).count(), 1,
            "landing sound fires only once");
    }
}

#[derive(Debug, PartialEq)]
pub(super) enum Click { Building, Caught, Sent, Full }

impl Bear {
    // Bear.xml cPet::loadXML + Game.xml: HeightOffset=600, FallingTime=0.4,
    // FallingSpeed=0 => speed = 600/0.4 = 1500. BearFallDelay="0 2".
    const HEIGHT: f32 = 600.;
    const FALLING_TIME: f32 = 0.4;
    const FALL_SPEED: f32 = Self::HEIGHT / Self::FALLING_TIME;

    pub(super) fn fall_duration(bt: u8) -> f32 {
        let final_height = [30.,40.,44.,46.][bt.min(3) as usize];
        (Self::HEIGHT - final_height) / Self::FALL_SPEED
    }

    fn landing_age(&self) -> f32 { self.fall_delay + Self::fall_duration(self.btype) }

    pub(super) fn advance_arrival(&mut self, dt: f32) {
        self.arrival_age += dt;
        // Keep exact boundaries stable when a frame is subdivided.
        for boundary in [self.fall_delay, self.landing_age()] {
            if (self.arrival_age - boundary).abs() < 0.00001 {
                self.arrival_age = boundary;
            }
        }
    }

    pub(super) fn falling(&self) -> bool { self.arrival_age < self.fall_delay }
    pub(super) fn landed(&self) -> bool { self.arrival_age >= self.landing_age() }

    pub(super) fn shadow_pos(&self) -> Vec2 {
        self.pos + vec2(0., [30.,40.,44.,46.][self.btype.min(3) as usize])
    }

    pub(super) fn draw_pos(&self) -> Vec2 {
        if self.landed() { return self.pos; }
        let dt = (self.arrival_age - self.fall_delay).clamp(0., Self::fall_duration(self.btype));
        // cPet::taskFalling: height -= dt * FallingSpeed; linear, no acceleration.
        let height = Self::HEIGHT - Self::FALL_SPEED * dt;
        vec2(self.pos.x, self.shadow_pos().y - height)
    }

    pub(super) fn ground_time(&self, dt: f32) -> f32 {
        let ground = self.arrival_age - self.landing_age();
        if ground >= dt - 0.00001 { dt } else { ground.clamp(0., dt) }
    }

    fn cage_max(p: &Profile) -> u8 {
        [100, 60, 40, 20][p.upgrades[2].min(3) as usize]
    }

    pub(super) fn caged(&self, p: &Profile) -> bool {
        self.cage_progress >= Self::cage_max(p)
    }

    pub(super) fn cage_center(&self) -> Vec2 {
        self.pos + cage_offset(self.btype)
    }

    pub(super) fn cage_frame(&self, p: &Profile) -> usize {
        // Cell 0 is transparent. Cell 8 is reserved for a finished cage.
        if self.caged(p) { return 8; }
        if self.cage_progress == 0 { return 0; }
        (self.cage_progress as usize * 8 / Self::cage_max(p) as usize).max(1)
    }

    pub(super) fn hit(&self, mouse: Vec2, p: &Profile) -> bool {
        if !self.landed() { return false; }
        let center = self.cage_center();
        mouse.distance(self.pos) <= Self::animation(self.btype, Motion::Idle).0 / 2.
            || (self.caged(p) && in_rect(mouse, center.x - 80., center.y - 80., 160., 160.))
    }

    pub(super) fn scare_duration(&self, p: &Profile) -> f32 {
        [[4.,6.,8.,10.], [3.,5.,7.,9.], [2.,4.,6.,8.], [1.,3.,5.,6.]]
            [p.upgrades[5].min(3) as usize][self.btype.min(3) as usize]
    }
}

impl Game {
    pub(super) fn update_field_cages(&mut self, p: &Profile, dt: f32) {
        for e in &mut self.fleeing { e.elapsed += dt; }
        for d in &mut self.debris { d.age += dt; }
        let occupied = self.occupied_slots();
        self.bears.retain_mut(|b| {
            b.held = false;
            if b.cage_progress == 0 { return true; }
            b.cage_time -= dt;
            if b.cage_time > 0. { return true; }
            if !b.caged(p) {
                b.cage_progress = 0;
                return true;
            }
            self.fleeing.push(Escape::new(b.btype, b.pos, -b.cage_time, &occupied));
            self.debris.push(Debris::new(p.upgrades[2], b.btype, b.pos, -b.cage_time));
            self.sfx.push(Sfx::CageEscape);
            false
        });
    }

    pub(super) fn cage_click(&mut self, i: usize, p: &mut Profile) -> Click {
        // cBear::clicked() sets only game+0x656 (bear click); cProduction::clicked()
        // is what sets game+0x652 (product click).
        self.without_bear_click = false;
        if !self.bears[i].caged(p) {
            self.bears[i].cage_progress += 10;
            // cBear::process decays cage progress continuously in
            // BrokeTime seconds for a full bar: remaining = progress/max*BrokeTime.
            let max = Bear::cage_max(p) as f32;
            let broke = [6.,8.,10.,12.][p.upgrades[2].min(3) as usize];
            self.bears[i].cage_time = (self.bears[i].cage_progress as f32 / max) * broke;
            self.shake = 0.7;
            if !self.bears[i].caged(p) { return Click::Building; }
            // cBear cage completion (0x4861b0) removes the bear and creates a
            // cCagedBear field product (type 21+btype) at the same position.
            p.bears_caged += 1;
            let b = self.bears.remove(i);
            let prod = Prod::CagedBear(b.btype + 1);
            self.products.push(Product { prod, pos: b.pos, age: 0., flying: None,
                from: b.pos, dest: Dest::Depot });
            self.say("Bear caged! Click the cage to send it to the storehouse.");
            return Click::Caught;
        }
        let prod = Prod::CagedBear(self.bears[i].btype + 1);
        if !self.depot_fits(p, prod) {
            self.say("Storehouse is full!");
            return Click::Full;
        }
        let pos = self.bears.remove(i).pos;
        self.products.push(Product { prod, pos, age: 0., flying: None, from: pos, dest: Dest::Depot });
        Click::Sent
    }

    pub(super) fn update_helper(&mut self, a: &mut Animal, p: &Profile, dt: f32) {
        self.work_helper(a, p, dt, 0.);
    }

    fn cat_target(&self, a: &Animal, p: &Profile,
                  roll_behavior: impl FnOnce(i32) -> i32,
                  roll_product: impl FnOnce(i32) -> i32) -> Option<usize> {
        let free = self.depot_free(p);
        // cCat::goToProduct: active ground products, no caged bears (type >= 21),
        // depot has room, and another cat has not already claimed the product.
        let candidates: Vec<usize> = self.products.iter().enumerate()
            .filter(|(_, pr)| pr.flying.is_none()
                && !matches!(pr.prod, Prod::CagedBear(_))
                && pr.prod.depot_size() <= free
                && !self.cat_claims.iter().any(|(id, pos, prod)| *id != a.id
                    && *pos == pr.pos && *prod == pr.prod))
            .map(|(i, _)| i).collect();
        if let Some((pos, prod)) = a.target.zip(a.cat_product) {
            if let Some(&i) = candidates.iter().find(|&&i| {
                self.products[i].pos == pos && self.products[i].prod == prod
            }) {
                return Some(i);
            }
        }
        if candidates.is_empty() { return None; }
        let (ordinary, smart) = [(1,0), (2,1), (1,2), (0,1)][p.upgrades[6].min(3) as usize];
        let smart_choice = roll_behavior(ordinary + smart) >= ordinary;
        if !smart_choice {
            let pick = roll_product(candidates.len() as i32).rem_euclid(candidates.len() as i32);
            return Some(candidates[pick as usize]);
        }
        let nearest = *candidates.iter().min_by(|&&x, &&y|
            self.products[x].pos.distance_squared(a.pos)
                .total_cmp(&self.products[y].pos.distance_squared(a.pos))).unwrap();
        if p.upgrades[6].min(3) == 3 {
            let prod = self.products[nearest].prod;
            // getAllProductsOnPlace + set<cProduct*> (allocation/container order).
            return Some(candidates.iter().copied().find(|&i| self.products[i].prod == prod).unwrap_or(nearest));
        }
        Some(nearest)
    }

    // cDog::findRandomBear (0x47c8e3): collect all bears inside the moving
    // zone, then pick one uniformly at random (rand() % count), not nearest.
    // The chosen bear is latched in cDog+0x3d4: cDog::process (0x47d280)
    // only re-evaluates it every 0.5 s in state 2, while cDog::taskScareBear
    // (0x479b20) and cDog::taskEndScareBear (0x47bbd0) keep the same target
    // until the scare timer finishes.
    fn dog_target(&self, a: &Animal, p: &Profile, dt: f32, time_after_step: f32,
                  roll: impl Fn(usize) -> usize) -> Option<usize> {
        let available = |b: &Bear| (b.arrival_age - b.landing_age() - time_after_step).min(dt);
        if let Some(id) = a.dog_target {
            if let Some(i) = self.bears.iter().position(|b| b.id == id && !b.caged(p) && available(b) > 0.) {
                return Some(i);
            }
        }
        let candidates: Vec<usize> = self.bears.iter().enumerate()
            .filter(|(_, b)| !b.held && !b.caged(p) && available(b) > 0.)
            .map(|(i, _)| i).collect();
        if candidates.is_empty() { return None; }
        let pick = roll(candidates.len()).rem_euclid(candidates.len());
        Some(candidates[pick])
    }

    fn work_helper(&mut self, a: &mut Animal, p: &Profile, dt: f32, time_after_step: f32) {
        if a.kind == Kind::Dog {
            a.target = None;
            let dt = dt - a.dog_reload;
            a.dog_reload = (-dt).max(0.);
            if dt <= 0. { return; }
            let Some(bi) = self.dog_target(a, p, dt, time_after_step,
                |n| rand::gen_range(0, n)) else { a.dog_target = None; return; };
            a.dog_target = Some(self.bears[bi].id);
            let available = |b: &Bear| (b.arrival_age - b.landing_age() - time_after_step).min(dt);
            let b = &mut self.bears[bi];
            let dt = available(b);
            // cDog::taskScareBear 0x47aed7..0x47af3d: displacement =
            // unit_dir * (Speed * (2 * dt)) = 2 * Speed px/s
            // (Dog.xml Speed 40/45/65/70 -> 80/90/130/140).
            let speed = [80.,90.,130.,140.][p.upgrades[5].min(3) as usize];
            let gap = (a.pos.distance(b.pos) - 55.).max(0.);
            let travel = (gap / speed).min(dt);
            a.pos += (b.pos - a.pos).normalize_or_zero() * speed * travel;
            if gap > speed * dt {
                a.target = Some(b.pos);
            } else {
                b.held = true;
                b.scare_time += dt - travel;
                // cDog::taskScareBear 0x479bf9: Dog0 ([dog+0x430] <= 0)
                // returns 0 and keeps holding the bear forever; upgrades 1..3
                // finish when accumulated time reaches ScareTime.
                if p.upgrades[5] > 0 && b.scare_time >= b.scare_duration(p) {
                    a.dog_reload = (0.5 - (b.scare_time - b.scare_duration(p))).max(0.);
                    a.dog_target = None; // taskScareBear finished (0x47bbd0)
                }
            }
            return;
        }

        self.cat_claims.retain(|(id, _, _)| *id != a.id);
        let choice = self.cat_target(a, p,
            |total| rand::gen_range(0, total),
            |total| rand::gen_range(0, total));
        a.target = None;
        a.cat_product = None;
        let Some(i) = choice else { return; };
        let (item_pos, prod) = (self.products[i].pos, self.products[i].prod);
        let speed = [38.,30.,40.,40.][p.upgrades[6].min(3) as usize];
        let d = item_pos - a.pos;
        if d.length() > speed * dt {
            a.target = Some(item_pos);
            a.cat_product = Some(prod);
            a.pos += d.normalize() * speed * dt;
            self.cat_claims.push((a.id, item_pos, prod));
        } else {
            a.pos = item_pos;
            let item = &mut self.products[i];
            item.from = item.pos;
            item.dest = Dest::Depot;
            item.flying = Some(0.);
            self.mark_harvest();
        }
    }
}

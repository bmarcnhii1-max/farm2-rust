//! farm2-rust: Rust remake of Farm Frenzy 2 (2008, Alawar/Gaijin),
//! desktop flow: Main Menu (Career/Endless/Options/Awards) -> Career opens
//! the local map or first level directly; browser-only splash, leaderboard and
//! cloud/save-choice screens are intentionally absent.
//! Map -> Shop/Options/Awards -> level Goals
//! panel -> gameplay (grow grass at the well, buy animals, dispatch
//! products to the storehouse, sell via the car panel) -> Level score
//! -> Map. Virtual 800x600 stage scaled to a 1920x1020 window (F11 =
//! fullscreen). Assets are converted from the original packs by
//! tools/convert_assets.py (JNG/DDS -> PNG in assets/).

use macroquad::audio::{load_sound, play_sound, stop_sound, PlaySoundParams, Sound};
use macroquad::prelude::*;
use std::collections::HashMap;

const VW: f32 = 800.0;
const VH: f32 = 600.0;

// ------------------------------------------------------------------ view
#[derive(Clone)]
struct View {
    scale: f32,
    vw: f32,
    vh: f32,
    font: Option<Font>,
    bold: Option<Font>,
}
impl View {
    fn new(font: Option<Font>, bold: Option<Font>) -> Self {
        let s = (screen_width() / VW).min(screen_height() / VH);
        Self { scale: s, vw: screen_width() / s, vh: screen_height() / s, font, bold }
    }
    fn xoff(&self) -> f32 { (self.vw - VW) / 2.0 }
    fn yoff(&self) -> f32 { (self.vh - VH) / 2.0 }
    fn to_virtual(&self, p: Vec2) -> Vec2 {
        vec2(p.x / self.scale - self.xoff(), p.y / self.scale - self.yoff())
    }
    fn px(&self, x: f32) -> f32 { (x + self.xoff()) * self.scale }
    fn py(&self, y: f32) -> f32 { (y + self.yoff()) * self.scale }
    fn rect(&self, x: f32, y: f32, w: f32, h: f32, c: Color) {
        draw_rectangle(self.px(x), self.py(y), w * self.scale, h * self.scale, c);
    }
    fn rect_lines(&self, x: f32, y: f32, w: f32, h: f32, t: f32, c: Color) {
        draw_rectangle_lines(self.px(x), self.py(y), w * self.scale, h * self.scale, t * self.scale, c);
    }
    fn circle(&self, x: f32, y: f32, r: f32, c: Color) {
        draw_circle(self.px(x), self.py(y), r * self.scale, c);
    }
    fn circle_lines(&self, x: f32, y: f32, r: f32, t: f32, c: Color) {
        draw_circle_lines(self.px(x), self.py(y), r * self.scale, t * self.scale, c);
    }
    fn line(&self, a: Vec2, b: Vec2, t: f32, c: Color) {
        draw_line(self.px(a.x), self.py(a.y), self.px(b.x), self.py(b.y), t * self.scale, c);
    }
    fn text(&self, s: &str, x: f32, y: f32, size: f32, c: Color) {
        self.text_f(s, x, y, size, c, self.font.as_ref());
    }
    fn text_b(&self, s: &str, x: f32, y: f32, size: f32, c: Color) {
        self.text_f(s, x, y, size, c, self.bold.as_ref().or(self.font.as_ref()));
    }
    fn text_f(&self, s: &str, x: f32, y: f32, size: f32, c: Color, f: Option<&Font>) {
        draw_text_ex(s, self.px(x), self.py(y), TextParams {
            font: f,
            font_size: (size * self.scale) as u16,
            color: c,
            ..Default::default()
        });
    }
    fn text_w(&self, s: &str, size: f32) -> f32 {
        measure_text(s, self.font.as_ref(), (size * self.scale) as u16, 1.0).width / self.scale
    }
    fn text_wb(&self, s: &str, size: f32) -> f32 {
        let f = self.bold.as_ref().or(self.font.as_ref());
        measure_text(s, f, (size * self.scale) as u16, 1.0).width / self.scale
    }
    // y is the visual center of the text (baseline = y + 0.35*size)
    fn text_c(&self, s: &str, cx: f32, y: f32, size: f32, c: Color) {
        self.text(s, cx - self.text_w(s, size) / 2.0, y + size * 0.35, size, c);
    }
    fn text_cb(&self, s: &str, cx: f32, y: f32, size: f32, c: Color) {
        self.text_b(s, cx - self.text_wb(s, size) / 2.0, y + size * 0.35, size, c);
    }
    fn tex(&self, t: &Texture2D, x: f32, y: f32, w: f32, h: f32) {
        self.tex_ex(t, x, y, w, h, None, false, WHITE);
    }
    fn tex_ex(&self, t: &Texture2D, x: f32, y: f32, w: f32, h: f32, src: Option<Rect>, flip: bool, tint: Color) {
        draw_texture_ex(t, self.px(x), self.py(y), tint, DrawTextureParams {
            dest_size: Some(vec2(w * self.scale, h * self.scale)),
            source: src,
            flip_x: flip,
            ..Default::default()
        });
    }
    fn frame(&self, t: &Texture2D, cols: f32, rows: f32, frame: usize, x: f32, y: f32, w: f32, h: f32, tint: Color) {
        self.frame_ex(t, cols, rows, frame, x, y, w, h, false, tint);
    }
    // frame with optional horizontal mirror (web scaleX = -1 around the centre)
    #[allow(clippy::too_many_arguments)]
    fn frame_ex(&self, t: &Texture2D, cols: f32, rows: f32, frame: usize, x: f32, y: f32, w: f32, h: f32, flip: bool, tint: Color) {
        let tw = t.width() / cols;
        let th = t.height() / rows;
        let f = (frame % (cols * rows) as usize) as f32;
        let src = Rect { x: (f % cols) * tw, y: (f / cols).floor() * th, w: tw, h: th };
        self.tex_ex(t, x, y, w, h, Some(src), flip, tint);
    }
    // Sprite rotated around its centre (macroquad pivot=None = texture centre).
    #[allow(clippy::too_many_arguments)]
    fn frame_rot(&self, t: &Texture2D, cols: f32, rows: f32, frame: usize,
                 cx: f32, cy: f32, w: f32, h: f32, rotation: f32, tint: Color) {
        let tw = t.width() / cols;
        let th = t.height() / rows;
        let f = (frame % (cols * rows) as usize) as f32;
        let src = Rect { x: (f % cols) * tw, y: (f / cols).floor() * th, w: tw, h: th };
        draw_texture_ex(t, self.px(cx - w / 2.0), self.py(cy - h / 2.0), tint, DrawTextureParams {
            dest_size: Some(vec2(w * self.scale, h * self.scale)),
            source: Some(src),
            rotation,
            ..Default::default()
        });
    }
    fn star(&self, cx: f32, cy: f32, r: f32, c: Color) {
        let center = vec2(self.px(cx), self.py(cy));
        let mut pts = Vec::new();
        for i in 0..10 {
            let rad = if i % 2 == 0 { r } else { r * 0.45 };
            let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
            pts.push(vec2(self.px(cx + rad * a.cos()), self.py(cy + rad * a.sin())));
        }
        for i in 0..10 {
            let a = pts[i];
            let b = pts[(i + 1) % 10];
            draw_triangle(center, a, b, c);
        }
    }
}

// ------------------------------------------------------------------ data
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Kind { Chicken, Pig, Cow, Ostrich, Dog, Cat }

struct PetArt { level: u8, size: f32, cols: f32, rows: f32 }

// Game/Pets XML order: s1IDLE through s6MOVE_DOWN.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Motion { Idle, Up, UpLeft, Left, DownLeft, Down }

impl Motion {
    fn facing(d: Vec2) -> (Self, bool) {
        let (x, y) = (d.x.abs(), d.y.abs());
        if x == 0. && y == 0. { return (Self::Idle, false); }
        // Split the eight directions at 22.5 degrees.
        let slope = std::f32::consts::SQRT_2 - 1.;
        if x < y * slope {
            return (if d.y < 0. { Self::Up } else { Self::Down }, false);
        }
        let state = if y < x * slope { Self::Left }
            else if d.y < 0. { Self::UpLeft } else { Self::DownLeft };
        (state, d.x > 0.)
    }

    fn sheet(self, idle: &'static str) -> &'static str {
        [idle, "up", "up_left", "left", "down_left", "down"][self as usize]
    }
}

// A 3x6 atlas still has only 16 playable frames.
fn pet_frame(seconds: f32, duration: f32, looping: bool) -> usize {
    let index = (seconds / duration * 16.) as usize;
    if looping { index % 16 } else { index.min(15) }
}

impl Kind {
    // web HUD order: Chicken, Pig, Cow, Ostrich, Dog, Cat
    const ALL: [Kind; 6] = [Kind::Chicken, Kind::Pig, Kind::Cow, Kind::Ostrich, Kind::Dog, Kind::Cat];
    fn size(self) -> f32 {
        match self { Kind::Chicken => 64.0, Kind::Pig => 112.0, Kind::Cow | Kind::Ostrich => 150.0, Kind::Dog => 75.0, Kind::Cat => 78.0 }
    }
    fn price(self) -> i32 {
        // GameUI.xml Buy*Button Cost: Chicken 100, Pig 1000, Cow 10000, Dog 2600, Cat 2500, Ostrich 70000.
        match self { Kind::Chicken => 100, Kind::Pig => 1000, Kind::Cow => 10000, Kind::Ostrich => 70000, Kind::Dog => 2600, Kind::Cat => 2500 }
    }
    fn period(self) -> f32 { 20.0 } // ProductionPeriod=20 in all pet XMLs
    // data/pets/*.xml (stage units -> virtual px = x1.875; Movement duration is
    // 2*dist*1000/Speed ms, so the on-screen speed is Speed/2 stage units/s).
    fn speed(self) -> f32 {
        match self { Kind::Chicken => 46.9, Kind::Pig => 46.9, Kind::Cow => 37.5, Kind::Ostrich => 51.6, Kind::Dog => 40.0, Kind::Cat => 38.0 }
    }
    // ProductionPet hunger model from data/pets/*.xml:
    // Chicken: HungryValue 50, HungrySpeed 3, OneTimeBite 10, HungryPart 0.4, HungryMovingSpeed 110
    // Pig: 200 / 10; Cow: 500 / 20 (HungryMovingSpeed 80); Ostrich: 500 / 20.
    fn hungry_value(self) -> f32 {
        match self { Kind::Chicken => 50.0, Kind::Pig => 200.0, Kind::Cow | Kind::Ostrich => 500.0, _ => 0.0 }
    }
    fn hungry_part(self) -> f32 { 0.4 }
    fn hungry_speed(self) -> f32 {
        match self { Kind::Chicken => 3.0, Kind::Pig => 10.0, Kind::Cow | Kind::Ostrich => 20.0, _ => 0.0 }
    }
    fn one_time_bite(self) -> f32 { 10.0 }
    // cProductionPet::loadXML 0x4960a4..0x4960c6 overwrites HungryMovingSpeed
    // (+0x3f0) with 2 * Speed (+0x244); goToGrass 0x49291d uses ratio 2.0.
    // So hungry speed is exactly 2x normal speed: Chicken/Pig 2*46.875=93.75,
    // Cow 2*37.5=75, Ostrich 2*51.5625=103.125 px/s.
    fn hungry_move_speed(self) -> f32 {
        match self { Kind::Chicken | Kind::Pig => 93.75, Kind::Cow => 75.0, Kind::Ostrich => 103.125, _ => 90.0 }
    }
    // AnimationStates s1EAT anim_length: Cow 2 s, others 1.5 s (16 frames).
    fn eat_duration(self) -> f32 { if self == Kind::Cow { 2.0 } else { 1.5 } }
    // AnimationStates s2Death anim_length: Chicken 3 s, Pig 1 s, Cow 1.7 s, Ostrich 1 s.
    fn death_duration(self) -> f32 {
        match self { Kind::Chicken => 3.0, Kind::Pig => 1.0, Kind::Cow => 1.7, Kind::Ostrich => 1.0, _ => 1.0 }
    }
    fn death_frame(self, seconds: f32) -> usize { pet_frame(seconds, self.death_duration(), false) }
    // Life position in data/pets/*.xml (0 5 for Chicken/Cow/Ostrich, 0 10 for
    // Pig); ProductionPet does addSprite(misc/life, 1.5*pos[0], 1.5*pos[1]),
    // so the runtime local offset is 7.5 / 15 stage units (x1.875 px).
    fn life_y(self) -> f32 { if self == Kind::Pig { 15.0 } else { 7.5 } }
    fn cols(self) -> f32 {
        match self { Kind::Cow | Kind::Ostrich | Kind::Dog | Kind::Cat => 3.0, _ => 4.0 }
    }
    fn rows(self) -> f32 {
        match self { Kind::Cow | Kind::Ostrich | Kind::Dog | Kind::Cat => 6.0, _ => 4.0 }
    }
    fn is_guard(self) -> bool { matches!(self, Kind::Dog | Kind::Cat) }
    fn idle_sheet(self) -> &'static str {
        match self { Kind::Dog => "gaw", Kind::Cat => "left", _ => "eat" }
    }
    fn art(self, p: &Profile) -> PetArt {
        let (level, sizes, square_from) = match self {
            Kind::Dog => (p.upgrades[5].min(3), [75.,96.,95.,90.], 2),
            Kind::Cat => (p.upgrades[6].min(3), [78.,90.,100.,90.], 1),
            _ => return PetArt { level: 0, size: self.size(), cols: self.cols(), rows: self.rows() },
        };
        let (cols, rows) = if level >= square_from { (4.,4.) } else { (3.,6.) };
        PetArt { level, size: sizes[level as usize], cols, rows }
    }
    #[cfg(test)]
    fn anim_frame(self, anim: f32, motion: Motion) -> usize {
        self.level_frame(0, anim, motion)
    }
    fn level_frame(self, level: u8, anim: f32, motion: Motion) -> usize {
        let durations = match (self, level) {
            (Kind::Chicken, _) => [2., 0.7, 0.6, 0.7, 0.7, 0.7],
            (Kind::Cow, _) => [1.5, 1.2, 1.5, 1.7, 1.5, 1.2],
            (Kind::Cat, 3) => [1., 1., 1.2, 1., 1.2, 1.],
            (Kind::Cat, _) => [1., 1.5, 1.2, 1., 1.2, 1.5],
            (Kind::Dog, 1) => [2., 2.2, 2.1, 2., 2.1, 2.2],
            (Kind::Dog, 2 | 3) => [1., 2.6, 2.5, 2.4, 2.5, 2.6],
            _ => [1.; 6],
        };
        pet_frame(anim, durations[motion as usize], true)
    }
    fn name(self) -> &'static str {
        match self { Kind::Chicken => "Chicken", Kind::Pig => "Pig", Kind::Cow => "Cow", Kind::Ostrich => "Ostrich", Kind::Dog => "Dog", Kind::Cat => "Cat" }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Prod {
    Egg, DriedEggs, Cake, FlouryCake, Meat, Sirloin, Bacon, Packet, Milk, SourCream,
    Butter, Cheese, Plume, Fan, PlumedHat, CarnivalDress, Flour, MeatPack, CheeseFerment,
    Hat, Textile, CagedBear(u8),
}
impl Prod {
    // Game/Products/*.xml: DepotSize, in storage units (including halves).
    fn depot_size(self) -> f32 {
        use Prod::*;
        match self {
            Egg => 1.,
            DriedEggs | Flour => 2.5,
            Cake => 3.5,
            FlouryCake | Plume | MeatPack | Hat | Textile => 5.,
            Meat | Fan => 8.,
            Sirloin | Bacon | Packet | CheeseFerment => 10.,
            PlumedHat => 12.,
            CarnivalDress => 16.,
            Cheese => 20.,
            Butter => 30.,
            Milk | SourCream => 40.,
            CagedBear(n) => [25., 35., 40., 45.][(n.clamp(1, 4) - 1) as usize],
        }
    }
    // Game.xml: lifespan and warning time remaining on the field.
    fn field_times(self) -> (f32, f32) {
        if self.import_price() > 0 { (20., 6.66) } else { (10., 3.33) }
    }
    fn from_kind(k: Kind) -> Prod {
        match k { Kind::Chicken => Prod::Egg, Kind::Pig => Prod::Meat, Kind::Cow => Prod::Milk, Kind::Ostrich => Prod::Plume, _ => Prod::Egg }
    }
    fn value(self) -> i32 {
        // Cost= from the original Products/*.xml
        match self {
            Prod::Egg => 10, Prod::DriedEggs => 40, Prod::Cake => 80, Prod::FlouryCake => 200,
            Prod::Meat => 200, Prod::Sirloin => 250, Prod::Bacon => 350, Prod::Packet => 500,
            Prod::Milk => 1000, Prod::SourCream => 1500, Prod::Butter => 2500, Prod::Cheese => 5000,
            Prod::Plume => 7000, Prod::Fan => 1400 * 10, Prod::PlumedHat => 30000, Prod::CarnivalDress => 60000,
            Prod::Flour => 10, Prod::MeatPack => 20, Prod::CheeseFerment => 30, Prod::Hat => 35, Prod::Textile => 40,
            Prod::CagedBear(n) => [0, 60, 120, 180, 240][n.clamp(1, 4) as usize],
        }
    }
    fn import_price(self) -> i32 {
        match self {
            Prod::Flour => 10, Prod::MeatPack => 20, Prod::CheeseFerment => 30, Prod::Hat => 35, Prod::Textile => 40,
            _ => 0,
        }
    }
    fn name(self) -> &'static str {
        match self {
            Prod::Egg => "Egg", Prod::DriedEggs => "Dried Eggs", Prod::Cake => "Cake", Prod::FlouryCake => "Floury Cake",
            Prod::Meat => "Meat", Prod::Sirloin => "Sirloin", Prod::Bacon => "Bacon", Prod::Packet => "Meat Packet",
            Prod::Milk => "Milk", Prod::SourCream => "Sour Cream", Prod::Butter => "Butter", Prod::Cheese => "Cheese",
            Prod::Plume => "Plume", Prod::Fan => "Fan", Prod::PlumedHat => "Plumed Hat", Prod::CarnivalDress => "Carnival Dress",
            Prod::Flour => "Flour", Prod::MeatPack => "Meat Pack", Prod::CheeseFerment => "Cheese Ferment",
            Prod::Hat => "Hat", Prod::Textile => "Textile", Prod::CagedBear(_) => "Caged Bear",
        }
    }
    fn tex_key(self) -> &'static str {
        // key into Assets.products / caged textures
        match self {
            Prod::Egg => "Egg", Prod::DriedEggs => "DriedEggs", Prod::Cake => "Cake", Prod::FlouryCake => "FlouryCake",
            Prod::Meat => "Meat", Prod::Sirloin => "MeatSirloin", Prod::Bacon => "MeatBacon", Prod::Packet => "MeatPacket",
            Prod::Milk => "Milk", Prod::SourCream => "SourCream", Prod::Butter => "Butter", Prod::Cheese => "Cheese",
            Prod::Plume => "Plume", Prod::Fan => "Fan", Prod::PlumedHat => "PlumedHat", Prod::CarnivalDress => "CarnivalDress",
            Prod::Flour => "Flour", Prod::MeatPack => "MeatPack", Prod::CheeseFerment => "CheeseFerment",
            Prod::Hat => "Hat", Prod::Textile => "Textile", Prod::CagedBear(_) => "CagedBear",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum HouseKind { DriedEggs, Cake, FlouryCake, Meat, MeatSpice, MeatPacket, SourCream, Butter, Cheese, Fan, PlumedHat, CarnivalDress }
impl HouseKind {
    const ALL: [HouseKind; 12] = [
        HouseKind::DriedEggs, HouseKind::Cake, HouseKind::FlouryCake, HouseKind::Meat,
        HouseKind::MeatSpice, HouseKind::MeatPacket, HouseKind::SourCream, HouseKind::Butter,
        HouseKind::Cheese, HouseKind::Fan, HouseKind::PlumedHat, HouseKind::CarnivalDress,
    ];
    // ingredients from the house Tips icons in Houses/*.xml
    //   Cake <- DriedEggs;  FlouryCake <- Cake + Flour;  Cheese <- Butter + CheeseFerment
    //   MeatPacket <- Bacon + MeatPack;  PlumedHat <- Fan + Hat;  CarnivalDress <- PlumedHat + Textile
    fn inputs(self) -> &'static [Prod] {
        match self {
            HouseKind::DriedEggs => &[Prod::Egg],
            HouseKind::Cake => &[Prod::DriedEggs],
            HouseKind::FlouryCake => &[Prod::Cake, Prod::Flour],
            HouseKind::Meat => &[Prod::Meat],
            HouseKind::MeatSpice => &[Prod::Sirloin],
            HouseKind::MeatPacket => &[Prod::Bacon, Prod::MeatPack],
            HouseKind::SourCream => &[Prod::Milk],
            HouseKind::Butter => &[Prod::SourCream],
            HouseKind::Cheese => &[Prod::Butter, Prod::CheeseFerment],
            HouseKind::Fan => &[Prod::Plume],
            HouseKind::PlumedHat => &[Prod::Fan, Prod::Hat],
            HouseKind::CarnivalDress => &[Prod::PlumedHat, Prod::Textile],
        }
    }
    fn input(self) -> Prod { self.inputs()[0] }
    fn output(self) -> Prod {
        match self {
            HouseKind::DriedEggs => Prod::DriedEggs, HouseKind::Cake => Prod::Cake, HouseKind::FlouryCake => Prod::FlouryCake,
            HouseKind::Meat => Prod::Sirloin, HouseKind::MeatSpice => Prod::Bacon, HouseKind::MeatPacket => Prod::Packet,
            HouseKind::SourCream => Prod::SourCream, HouseKind::Butter => Prod::Butter, HouseKind::Cheese => Prod::Cheese,
            HouseKind::Fan => Prod::Fan, HouseKind::PlumedHat => Prod::PlumedHat, HouseKind::CarnivalDress => Prod::CarnivalDress,
        }
    }
    fn name(self) -> &'static str {
        match self {
            HouseKind::DriedEggs => "Dried Eggs", HouseKind::Cake => "Cake", HouseKind::FlouryCake => "Floury Cake",
            HouseKind::Meat => "Meat", HouseKind::MeatSpice => "Meat Spice", HouseKind::MeatPacket => "Meat Packet",
            HouseKind::SourCream => "Sour Cream", HouseKind::Butter => "Butter", HouseKind::Cheese => "Cheese",
            HouseKind::Fan => "Fan", HouseKind::PlumedHat => "Plumed Hat", HouseKind::CarnivalDress => "Carnival Dress",
        }
    }
    fn folder(self) -> &'static str {
        match self {
            HouseKind::DriedEggs => "DriedEggs", HouseKind::Cake => "Cake", HouseKind::FlouryCake => "FlouryCake",
            HouseKind::Meat => "Meat", HouseKind::MeatSpice => "MeatSpice", HouseKind::MeatPacket => "MeatPacket",
            HouseKind::SourCream => "SourCream", HouseKind::Butter => "Butter", HouseKind::Cheese => "Cheese",
            HouseKind::Fan => "Fan", HouseKind::PlumedHat => "PlumedHat", HouseKind::CarnivalDress => "CarnivalDress",
        }
    }
    // build/upgrade money costs from Game.xml <Costs> (Up0..Up4 per house, index = build lvl)
    fn cost(self, lvl: u8) -> i32 {
        const COSTS: [[i32; 5]; 12] = [
            [150, 250, 350, 450, 550],       // DriedEggs (Cake order per Costs list)
            [200, 300, 400, 500, 600],       // Cake
            [400, 500, 600, 700, 800],       // FlouryCake
            [1500, 2500, 3500, 4500, 5500],  // Meat
            [2000, 3000, 4000, 5000, 6000],  // MeatSpice
            [4000, 5000, 6000, 7000, 8000],  // MeatPacket
            [10000, 12500, 15000, 17500, 20000], // SourCream
            [12500, 15000, 17500, 20000, 22500], // Butter
            [15000, 17500, 20000, 22500, 25000], // Cheese
            [20000, 25000, 30000, 35000, 40000], // Fan
            [25000, 30000, 35000, 40000, 45000], // PlumedHat
            [30000, 35000, 40000, 45000, 50000], // CarnivalDress
        ];
        COSTS[self as usize][(lvl.min(4)) as usize]
    }
    fn max_level(self) -> u8 {
        // Original Data.pack: all 12 Game/Houses/*House.xml define Up0..Up4.
        4
    }
    fn prod_time(self, lvl: u8) -> f32 {
        // MaxProductionTime per upgrade level in Houses/*.xml
        let l = lvl.min(4) as usize;
        if l == 4 {
            // Houses/*.xml Up4 MaxProductionTime:
            // Meat 7; Fan/FlouryCake/MeatPacket/MeatSpice/PlumedHat/SourCream
            // 7.5; Butter/Cake/CarnivalDress/Cheese/DriedEggs 8.
            match self {
                HouseKind::Meat => 7.0,
                HouseKind::Fan | HouseKind::FlouryCake | HouseKind::MeatPacket
                | HouseKind::MeatSpice | HouseKind::PlumedHat | HouseKind::SourCream => 7.5,
                _ => 8.0,
            }
        } else {
            [15.0, 14.0, 13.0, 11.0][l]
        }
    }
    fn inputs_needed(self, lvl: u8) -> i32 { lvl as i32 + 1 } // ProductionNum 1..5
    // Houses/*.xml Up0: frames_count=16, anim_length=0.7.
    fn anim_frame(anim: f32) -> usize { (anim * (16.0 / 0.7) + 0.001) as usize }
    // Overload (deltaTimePart, clicksNumMax, recoverySpeed) from Houses/*.xml.
    fn overload_params(self, lvl: u8) -> (f32, i32, f32) {
        let l = lvl.min(4) as usize;
        let delta = [0.25, 0.3, 0.5, 0.7, 1.0][l];
        if matches!(self, HouseKind::MeatSpice) || (matches!(self, HouseKind::MeatPacket) && l >= 1) {
            (delta, 150, 6.0)
        } else {
            (delta, [150, 130, 110, 90, 70][l], [2.0, 4.0, 6.0, 8.0, 10.0][l])
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum GoalKind { Money, Prod(Prod), Animals(Kind), CagedBear(u8) }

struct LevelDef90 {
    name: &'static str,
    money: i32,
    start: &'static [(Kind, usize)],
    goals: &'static [(GoalKind, i32)],
    gold: f32,
    silver: f32,
    prize: i32,
    silver_prize: i32,
    gold_prize: i32,
    houses: &'static [HouseKind],
    houses_pre: &'static [(HouseKind, u8, u8)], // (kind, spot, upgrade)
    animals: &'static [Kind],
    bears: &'static [(f32, u8)], // (spawn second, bear type 0..3)
    imports: &'static [Prod],
}
include!("levels.rs");

// shop upgrade order: Well, Warehouse, Cage, Truck, Plane, Dog, Cat
const UP_NAMES: [&str; 7] = ["Well", "Warehouse", "Cage", "Truck", "Plane", "Dog", "Cat"];
// Exact web Shop.xml prices per upgrade level (i0, i1, i2 states).
const UP_COSTS: [[i32; 3]; 7] = [
    [200, 400, 8000], [150, 300, 2000], [100, 500, 5000], [100, 500, 2000],
    [100, 500, 2000], [100, 500, 5000], [100, 500, 5000],
];
// Exact Shop.xml house prices for 5 upgrade states (i0..i4).
// EndlessMode/OpeningCosts from web Game.xml: 4 tool rows + 12 house rows.
const STAR_TOOL_COSTS: [[i32; 4]; 4] = [
    [30, 60, 120, 500], [15, 50, 100, 1200], [30, 80, 150, 500], [30, 80, 150, 500],
];
// Game.xml Costs items 0..3 (money upgrade after a star opening).
const TOOL_MONEY_COSTS: [[i32; 4]; 4] = [
    [300, 600, 1200, 5000], [150, 500, 1000, 12000],
    [300, 800, 1500, 5000], [300, 800, 1500, 5000],
];
const STAR_HOUSE_COSTS: [[i32; 5]; 12] = [
    [15, 25, 35, 45, 55], [20, 30, 40, 50, 60], [40, 50, 60, 70, 80],
    [150, 250, 350, 450, 550], [200, 300, 400, 500, 600], [400, 500, 600, 700, 800],
    [1000, 1250, 1500, 1750, 2000], [1250, 1500, 1750, 2000, 2250],
    [1500, 1750, 2000, 2250, 2500], [2000, 2500, 3000, 3500, 4000],
    [2500, 3000, 3500, 4000, 4500], [3000, 3500, 4000, 4500, 5000],
];
const HOUSE_COSTS: [[i32; 5]; 12] = [
    [100, 120, 130, 140, 150], [120, 130, 140, 150, 160],
    [120, 130, 140, 150, 160], [1000, 1200, 1300, 1400, 1500],
    [1200, 1300, 1400, 1500, 1600], [1200, 1300, 1400, 1500, 1600],
    [10000, 12000, 13000, 14000, 15000], [10000, 12000, 13000, 14000, 15000],
    [12000, 13000, 14000, 15000, 16000], [10000, 12000, 13000, 14000, 15000],
    [10000, 12000, 13000, 14000, 15000], [12000, 13000, 14000, 15000, 16000],
];

#[derive(Clone)]
struct Profile {
    name: String,
    stars: i32,
    completed: Vec<bool>,
    best: Vec<Option<f32>>,
    upgrades: [u8; 7],
    endless_unlocked: bool,
    seen_map_tip: bool,
    seen_shop_tip: bool,
    // lifetime stats (awards)
    bears_caged: i32,
    money_earned_total: i32,
    banked_money: i32,
    gold_count: i32,
    silver_count: i32,
    houses_built: i32,
    products_dispatched: i32,
    products_harvested: i32,
    playtime_sec: f32,
    stars_earned_total: i32,
    awards: [bool; 19],
    gags: [bool; 19],
    no_pets_lost: Vec<bool>,
    house_upgrades: [u8; 12],
    destroyed_houses: i32,
    // cAwardManager stat counters incremented by cGame::preFinishLevel.
    no_death_levels: i32,
    no_click_bear_levels: i32,
    dog_catch_bear_levels: i32,
    no_hint_levels: i32,
    // settings
    sound_vol: f32,
    music_vol: f32,
    fullscreen: bool,
}

const SAVE_FILE: &str = "profile.json";
fn save_profile(p: &Profile) {
    let comp: Vec<String> = p.completed.iter().map(|c| if *c { "1".into() } else { "0".into() }).collect();
    let best: Vec<String> = p.best.iter().map(|b| b.map(|v| format!("{:.0}", v)).unwrap_or_else(|| "-1".into())).collect();
    let up: Vec<String> = p.upgrades.iter().map(|u| u.to_string()).collect();
    let txt = format!(
        "{{\"name\":\"{}\",\"stars\":{},\"completed\":\"{}\",\"best\":\"{}\",\"upgrades\":\"{}\",\"endless\":{},\"map_tip\":{},\"shop_tip\":{},\"bears\":{},\"earned\":{},\"bank\":{},\"gold\":{},\"silver\":{},\"houses\":{},\"products\":{},\"harvested\":{},\"playtime\":{},\"stars_total\":{},\"sound\":{},\"music\":{},\"fullscreen\":{}}}",
        p.name.replace('"', ""), p.stars, comp.join(","), best.join(","), up.join(","),
        if p.endless_unlocked { 1 } else { 0 }, if p.seen_map_tip { 1 } else { 0 }, if p.seen_shop_tip { 1 } else { 0 },
        p.bears_caged, p.money_earned_total, p.banked_money, p.gold_count, p.silver_count, p.houses_built,
        p.products_dispatched, p.products_harvested, p.playtime_sec as i32, p.stars_earned_total,
        p.sound_vol, p.music_vol, if p.fullscreen { 1 } else { 0 },
    );
    let bits = |v: &[bool]| -> String { v.iter().map(|b| if *b { '1' } else { '0' }).collect() };
    let hu: Vec<String> = p.house_upgrades.iter().map(|u| u.to_string()).collect();
    let txt = txt.trim_end_matches('}').to_string()
        + &format!(",\"awards\":\"{}\",\"gags\":\"{}\",\"nopets\":\"{}\",\"house_up\":\"{}\",\"destroyed\":{},\"nodeath\":{},\"noclick\":{},\"dogcatch\":{},\"nohint\":{}}}",
            bits(&p.awards), bits(&p.gags), bits(&p.no_pets_lost), hu.join(","), p.destroyed_houses,
            p.no_death_levels, p.no_click_bear_levels, p.dog_catch_bear_levels, p.no_hint_levels);
    let _ = std::fs::write(SAVE_FILE, txt);
}
fn load_profile() -> Profile {
    let mut p = Profile::new();
    let txt = match std::fs::read_to_string(SAVE_FILE) { Ok(s) => s, Err(_) => return p };
    let get = |k: &str| -> String {
        let key = format!("\"{}\":", k);
        if let Some(i) = txt.find(&key) {
            let rest = txt[i + key.len()..].trim_start();
            if let Some(q) = rest.strip_prefix('"') {
                if let Some(e) = q.find('"') { return q[..e].to_string(); }
            } else {
                let end = rest.find(|c: char| c == ',' || c == '}').unwrap_or(rest.len());
                return rest[..end].trim().to_string();
            }
        }
        String::new()
    };
    let gi = |k: &str| -> i32 { get(k).parse().unwrap_or(0) };
    p.name = get("name");
    p.stars = gi("stars");
    for (i, s) in get("completed").split(',').enumerate() {
        if i < p.completed.len() && s == "1" { p.completed[i] = true; }
    }
    for (i, s) in get("best").split(',').enumerate() {
        if i < p.best.len() {
            if let Ok(v) = s.parse::<f32>() { if v >= 0.0 { p.best[i] = Some(v); } }
        }
    }
    for (i, s) in get("upgrades").split(',').enumerate() {
        if i < 7 { if let Ok(v) = s.parse::<u8>() { p.upgrades[i] = v.min(3); } }
    }
    p.endless_unlocked = gi("endless") != 0;
    p.seen_map_tip = gi("map_tip") != 0;
    p.seen_shop_tip = gi("shop_tip") != 0;
    p.bears_caged = gi("bears");
    p.money_earned_total = gi("earned");
    p.banked_money = gi("bank");
    p.gold_count = gi("gold");
    p.silver_count = gi("silver");
    p.houses_built = gi("houses");
    p.products_dispatched = gi("products");
    p.products_harvested = gi("harvested");
    p.playtime_sec = gi("playtime") as f32;
    p.stars_earned_total = gi("stars_total");
    for (i, c) in get("awards").chars().enumerate() { if i < 19 && c == '1' { p.awards[i] = true; } }
    for (i, c) in get("gags").chars().enumerate() { if i < 19 && c == '1' { p.gags[i] = true; } }
    for (i, c) in get("nopets").chars().enumerate() { if i < p.no_pets_lost.len() && c == '1' { p.no_pets_lost[i] = true; } }
    for (i, s) in get("house_up").split(',').enumerate() { if i < 12 { if let Ok(v) = s.parse::<u8>() { p.house_upgrades[i] = v.min(5); } } }
    p.destroyed_houses = gi("destroyed");
    p.no_death_levels = gi("nodeath");
    p.no_click_bear_levels = gi("noclick");
    p.dog_catch_bear_levels = gi("dogcatch");
    p.no_hint_levels = gi("nohint");
    p.sound_vol = get("sound").parse().unwrap_or(1.0);
    p.music_vol = get("music").parse().unwrap_or(1.0);
    p.fullscreen = gi("fullscreen") != 0;
    p
}
impl Profile {
    fn new() -> Self {
        Self {
            name: String::new(), stars: 0,
            completed: vec![false; LEVELS90.len()], best: vec![None; LEVELS90.len()],
            upgrades: [0; 7], endless_unlocked: false, seen_map_tip: false, seen_shop_tip: false,
            bears_caged: 0, money_earned_total: 0, banked_money: 0, gold_count: 0, silver_count: 0,
            houses_built: 0, products_dispatched: 0, products_harvested: 0, playtime_sec: 0.0, stars_earned_total: 0,
            awards: [false; 19], gags: {
                // Gags.xml only configures 15 gags; the 4 absent slots are
                // treated as found so checkAwards() can unlock award 3.
                let mut g = [true; 19];
                for i in 0..15 { g[i] = false; }
                g
            }, no_pets_lost: vec![false; LEVELS90.len()],
            house_upgrades: [0; 12], destroyed_houses: 0,
            no_death_levels: 0, no_click_bear_levels: 0, dog_catch_bear_levels: 0, no_hint_levels: 0,
            sound_vol: 1.0, music_vol: 1.0, fullscreen: false,
        }
    }
    fn up_cost(&self, i: usize) -> Option<i32> {
        let lvl = self.upgrades[i];
        if lvl >= 3 { None } else { Some(UP_COSTS[i][lvl as usize]) }
    }
    fn house_cost(&self, i: usize) -> Option<i32> {
        let lvl = self.house_upgrades[i] as usize;
        if lvl >= 5 { None } else { Some(HOUSE_COSTS[i][lvl]) }
    }
    fn buy_house(&mut self, i: usize) -> bool {
        if let Some(c) = self.house_cost(i) {
            if self.stars >= c {
                self.stars -= c;
                self.house_upgrades[i] += 1;
                return true;
            }
        }
        false
    }
    // Mirrors getAccesses(): start at level 0, add children of every completed
    // level (ROUTE[i].2 is the predecessor arc), then apply Accessibility.
    fn access_houses(&self) -> [u8; 12] {
        let mut out = [0u8; 12];
        let mut accessible = [false; 90];
        accessible[0] = true;
        for i in 1..90 {
            let parent = ROUTE[i].2;
            if parent < 90 && self.completed[parent] { accessible[i] = true; }
        }
        for i in 0..90 {
            if accessible[i] {
                for &(crit, val) in access::ACCESS[i] {
                    let ci = crit as usize;
                    if ci < 12 && val > out[ci] { out[ci] = val; }
                }
            }
        }
        out
    }
    // Depot.xml Up0..Up3 Capacity: 60/100/200/800.
    fn depot_capacity(&self) -> i32 { [60, 100, 200, 800][self.upgrades[1] as usize] }
    fn car_capacity(&self) -> i32 { [10, 20, 30, 50][self.upgrades[3] as usize] }
}

// ------------------------------------------------------------------ assets
struct Assets {
    goals: goals::Art,
    results: results::Art,
    hud: hud::Art,
    shop: shop::Art,
    awards: awards::Art,
    gag: gag::Art,
    avia: avia::Art,
    front: Front,
    market: MarketArt,
    back: Texture2D,
    grass: Texture2D,
    car: Texture2D,
    depot: Texture2D,
    well: Texture2D,
    airplane: Texture2D,
    menu_panel: Texture2D,
    mainbutton: Texture2D,
    middlebutton: Texture2D,
    options_panel: Texture2D,
    game_menu_panel: Texture2D,
    map_back: Texture2D,
    map_panel: Texture2D,
    shop_back: Texture2D,
    awards_back: Texture2D,
    cage: [Texture2D; 4],
    cage_break: [Texture2D; 4],
    snd_break: Option<Sound>,
    snd_escape: Option<Sound>,
    snd_scared: [Option<Sound>; 2],
    bear: HashMap<&'static str, Texture2D>,
    animals: HashMap<(Kind, u8, &'static str), Texture2D>,
    products: HashMap<Prod, Texture2D>,
    houses: HashMap<(HouseKind, u8), Texture2D>,
    bear_by_type: HashMap<(u8, &'static str), Texture2D>,
    caged: HashMap<u8, Texture2D>,
    awards_tex: Vec<Texture2D>,
    snd_sell: Option<Sound>,
    snd_error: Option<Sound>,
    snd_house: Option<Sound>,
    snd_product: Option<Sound>,
    snd_upgrade: Option<Sound>,
    snd_fanfare: Option<Sound>,
    snd_voices: HashMap<Kind, Option<Sound>>,
    snd_music_menu: Option<Sound>,
    snd_music_game: Option<Sound>,
    snd_bear_scream: Vec<Option<Sound>>,
    pics: HashMap<Kind, Texture2D>,
    well_icon: Texture2D,
    well_steps: [Texture2D; 4],
    grass_new: Texture2D,
    water_drops_fx: Texture2D,
    water_indicator: Texture2D,
    life_line: Texture2D,
    place_back: [Texture2D; 6],
    place_sign: [Texture2D; 12],
    btn_star: Texture2D,
    btn_up_money: Texture2D,
    snd_hungry: HashMap<Kind, Option<Sound>>,
    snd_die: HashMap<Kind, Option<Sound>>,
    font: Option<Font>,
    bold: Option<Font>,
    snd_click: Option<Sound>,
    snd_coin: Option<Sound>,
    snd_water: Option<Sound>,
    snd_well: Option<Sound>,
    snd_well_auto: Option<Sound>,
    snd_cage: Option<Sound>,
    snd_return: Option<Sound>,
    snd_plane: Option<Sound>,
    snd_medal: Option<Sound>,
    snd_bear_land: Option<Sound>, // Game.xml BearBoomSound = bear_landing.wav
}
async fn tx(path: &str) -> Texture2D {
    match load_texture(path).await {
        Ok(t) => t,
        Err(_) => load_texture("assets/Game_Pets_Chicken_pic.png").await.unwrap(),
    }
}
async fn load_assets() -> Assets {
    let mut bear = HashMap::new();
    for dir in ["left", "down", "up"] {
        let key: &'static str = Box::leak(dir.to_string().into_boxed_str());
        bear.insert(key, tx(&format!("assets/Game_Pets_Bear0Panda_{}.png", dir)).await);
    }
    let mut animals = HashMap::new();
    let mut pics = HashMap::new();
    for kind in Kind::ALL {
        let folder = match kind {
            Kind::Dog => "Dog0".to_string(),
            Kind::Cat => "Cat0".to_string(),
            k => k.name().to_string(),
        };
        let pic = tx(&format!("assets/Game_Pets_{}_pic.png", folder)).await;
        pics.insert(kind, pic);
        for level in 0..=if kind.is_guard() { 3 } else { 0 } {
            let dir = if kind.is_guard() { format!("{}{level}",kind.name()) } else { folder.clone() };
            for state in ["eat", "death", "gaw", "down", "up", "left", "down_left", "up_left"] {
                if kind.is_guard() && matches!(state, "eat" | "death") { continue; }
                if state == "gaw" && kind != Kind::Dog { continue; }
                animals.insert((kind, level, state), tx(&format!("assets/Game_Pets_{dir}_{state}.png")).await);
            }
        }
    }
    let mut products = HashMap::new();
    for prod in [
        Prod::Egg, Prod::DriedEggs, Prod::Cake, Prod::FlouryCake, Prod::Meat, Prod::Sirloin, Prod::Bacon,
        Prod::Packet, Prod::Milk, Prod::SourCream, Prod::Butter, Prod::Cheese, Prod::Plume, Prod::Fan,
        Prod::PlumedHat, Prod::CarnivalDress, Prod::Flour, Prod::MeatPack, Prod::CheeseFerment, Prod::Hat, Prod::Textile,
    ] {
        products.insert(prod, tx(&format!("assets/Game_Products_{}_normal.png", prod.tex_key())).await);
    }
    let mut houses = HashMap::new();
    for hk in HouseKind::ALL {
        for lvl in 0u8..5 {
            houses.insert((hk, lvl), tx(&format!("assets/Game_Houses_{}_{:02}.png", hk.folder(), lvl + 1)).await);
        }
    }
    let mut bear_by_type = HashMap::new();
    for bt in 0u8..4 {
        let folder = ["Bear0Panda", "Bear1Brown", "Bear2Grizzly", "Bear3White"][bt as usize];
        for dir in ["left", "down", "up", "up_left", "down_left", "shadow", "pic"] {
            let tex = tx(&format!("assets/Game_Pets_{}_{}.png", folder, dir)).await;
            bear_by_type.insert((bt, dir), tex);
        }
    }
    let mut caged = HashMap::new();
    for bt in 1u8..=4 {
        caged.insert(bt, tx(&format!("assets/Game_Products_CagedBears_{:02}.png", bt)).await);
    }
    let mut awards_tex = Vec::new();
    for i in 0..19 {
        let ext = if i == 0 || i >= 17 { "dds" } else { "jng" };
        awards_tex.push(tx(&format!("assets/Awards_{:02}.png", i)).await);
        let _ = ext;
    }
    let mut snd_voices = HashMap::new();
    for (kind, file) in [
        (Kind::Chicken, "Sounds_chicken_voice.wav"), (Kind::Pig, "Sounds_pig_voice.wav"),
        (Kind::Cow, "Sounds_cow_voice.wav"), (Kind::Ostrich, "Sounds_ostrich_voice.wav"),
        (Kind::Dog, "Sounds_dog_voice.wav"), (Kind::Cat, "Sounds_cat_voice.wav"),
    ] {
        snd_voices.insert(kind, load_sound(&format!("assets/sounds/{}", file)).await.ok());
    }
    let mut snd_bear_scream = Vec::new();
    for f in ["Sounds_bear0_panda_scream.wav", "Sounds_bear1_brown_scream.wav", "Sounds_bear2_grizzly_scream.wav", "Sounds_bear3_white_scream.wav"] {
        snd_bear_scream.push(load_sound(&format!("assets/sounds/{}", f)).await.ok());
    }
    // IdleSound / DethSound from data/pets/*.xml
    let mut snd_hungry = HashMap::new();
    let mut snd_die = HashMap::new();
    for (kind, hfile, dfile) in [
        (Kind::Chicken, "Sounds_chicken_hungry.wav", "Sounds_chicken_die.wav"),
        (Kind::Pig, "Sounds_pig_hungry.wav", "Sounds_pig_die.wav"),
        (Kind::Cow, "Sounds_cow_hungry.wav", "Sounds_cow_die.wav"),
        (Kind::Ostrich, "Sounds_ostrich_hungry.wav", "Sounds_ostrich_die.wav"),
    ] {
        snd_hungry.insert(kind, load_sound(&format!("assets/sounds/{}", hfile)).await.ok());
        snd_die.insert(kind, load_sound(&format!("assets/sounds/{}", dfile)).await.ok());
    }
    Assets {
        back: tx("assets/Game_Back_back.png").await,
        grass: tx("assets/Game_grass.png").await,
        car: tx("assets/Game_Service_Car_01.png").await,
        depot: tx("assets/Game_Service_Depot_01.png").await,
        well: tx("assets/Game_Service_Well_01.png").await,
        airplane: tx("assets/Game_Service_Airplane_01.png").await,
        menu_panel: tx("assets/UI_MainMenu_mainmenu.png").await,
        mainbutton: tx("assets/UI_MenuButton_mainbutton.png").await,
        middlebutton: tx("assets/UI_MenuButton_middle.png").await,
        market: MarketArt::load().await,
        front: Front::load().await,
        goals: goals::Art::load().await,
        results: results::Art::load().await,
        hud: hud::Art::load().await,
        shop: shop::Art::load().await,
        awards: awards::Art::load().await,
        gag: gag::Art::load().await,
        avia: avia::Art::load().await,
        options_panel: tx("assets/UI_GameUI_options_menu.png").await,
        game_menu_panel: tx("assets/UI_GameUI_game_menu.png").await,
        map_back: tx("assets/Map_Back_map.png").await,
        map_panel: tx("assets/Map_Back_panel.png").await,
        shop_back: tx("assets/Shop_back.png").await,
        awards_back: tx("assets/Awards_awards_back.png").await,
        cage: [
            tx("assets/Game_Cages_build01.png").await, tx("assets/Game_Cages_build02.png").await,
            tx("assets/Game_Cages_build03.png").await, tx("assets/Game_Cages_build04.png").await,
        ],
        bear,
        cage_break: [
            tx("assets/Game_Cages_break01.png").await, tx("assets/Game_Cages_break02.png").await,
            tx("assets/Game_Cages_break03.png").await, tx("assets/Game_Cages_break04.png").await,
        ],
        snd_break: load_sound("assets/sounds/cage_breaking.ogg").await.ok(),
        snd_escape: load_sound("assets/sounds/cage_broke_bear_flee.ogg").await.ok(),
        snd_scared: [
            load_sound("assets/sounds/bear0_scare_flee.ogg").await.ok(),
            load_sound("assets/sounds/bear1_scare_flee.ogg").await.ok(),
        ],
        animals,
        products,
        houses,
        bear_by_type,
        caged,
        awards_tex,
        snd_sell: load_sound("assets/sounds/Sounds_action_sell_buy.wav").await.ok(),
        snd_error: load_sound("assets/sounds/Sounds_fool_action.wav").await.ok(),
        snd_house: load_sound("assets/sounds/Sounds_house_click.wav").await.ok(),
        snd_product: load_sound("assets/sounds/Sounds_product_take.wav").await.ok(),
        snd_upgrade: load_sound("assets/sounds/Sounds_action_upgrade.wav").await.ok(),
        snd_fanfare: load_sound("assets/sounds/Sounds_fanfare_level_complete.wav").await.ok(),
        snd_voices,
        snd_bear_scream,
        snd_music_menu: load_sound("assets/sounds/Sounds_music_mainmenu.wav").await.ok(),
        snd_music_game: load_sound("assets/sounds/Sounds_music_game.wav").await.ok(),
        pics,
        well_icon: tx("assets/well_icon.png").await,
        well_steps: [
            tx("assets/web/well_1.png").await, tx("assets/web/well_2.png").await,
            tx("assets/web/well_3.png").await, tx("assets/web/well_4.png").await,
        ],
        grass_new: tx("assets/web/grass_new_1x.png").await,
        water_drops_fx: tx("assets/web/water_drops_1x.png").await,
        water_indicator: tx("assets/web/indicator_water_1x.png").await,
        life_line: tx("assets/web/life_line.png").await,
        place_back: [
            tx("assets/web/place_back1.png").await, tx("assets/web/place_back2.png").await,
            tx("assets/web/place_back3.png").await, tx("assets/web/place_back4.png").await,
            tx("assets/web/place_back5.png").await, tx("assets/web/place_back6.png").await,
        ],
        // HouseKind::ALL order: DriedEggs, Cake, FlouryCake, Meat, MeatSpice,
        // MeatPacket, SourCream, Butter, Cheese, Fan, PlumedHat, CarnivalDress
        place_sign: [
            tx("assets/web/places/place_dried_egg.png").await, tx("assets/web/places/place_cake.png").await,
            tx("assets/web/places/place_flourycake.png").await, tx("assets/web/places/place_meat.png").await,
            tx("assets/web/places/place_meatspice.png").await, tx("assets/web/places/place_meatpacket.png").await,
            tx("assets/web/places/place_sourcream.png").await, tx("assets/web/places/place_butter.png").await,
            tx("assets/web/places/place_cheese.png").await, tx("assets/web/places/place_fan.png").await,
            tx("assets/web/places/place_plumehat.png").await, tx("assets/web/places/place_carnivaldress.png").await,
        ],
        btn_star: tx("assets/web/but_star.png").await,
        btn_up_money: tx("assets/web/button_upgrade_money.png").await,
        snd_hungry,
        snd_die,
        font: load_ttf_font("assets/fonts/arial.ttf").await.ok(),
        bold: load_ttf_font("assets/fonts/arialbd.ttf").await.ok(),
        snd_click: load_sound("assets/sounds/Sounds_ui_button_click.wav").await.ok(),
        snd_coin: load_sound("assets/sounds/Sounds_tick_money.wav").await.ok(),
        snd_water: load_sound("assets/sounds/Sounds_action_watering.wav").await.ok(),
        snd_well: load_sound("assets/sounds/Sounds_action_well.wav").await.ok(),
        snd_well_auto: load_sound("assets/sounds/Sounds_action_well_auto.wav").await.ok(),
        snd_cage: load_sound("assets/sounds/Sounds_cage_click.wav").await.ok(),
        snd_return: load_sound("assets/sounds/Sounds_car_came.wav").await.ok(),
        snd_plane: load_sound("assets/sounds/Sounds_airplane_flyin.wav").await.ok(),
        snd_medal: load_sound("assets/sounds/Sounds_fanfare_medal.wav").await.ok(),
        snd_bear_land: load_sound("assets/sounds/Sounds_bear_landing.wav").await.ok(),
    }
}
static SFX_VOL_BITS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1065353216); // 1.0f32
fn play(s: &Option<Sound>) {
    if let Some(s) = s {
        let v = f32::from_bits(SFX_VOL_BITS.load(std::sync::atomic::Ordering::Relaxed)) * 0.6;
        if v > 0. { play_sound(s, PlaySoundParams { looped: false, volume: v }); }
    }
}
// looped playback (PlaySoundParams { looped: true }). In macroquad 0.4 the
// Sound handle is the playing instance (Arc), so the clone kept by the caller
// is passed to stop_sound() when the loop must end (curSound.stop() in game.js).
fn play_loop(s: &Option<Sound>) -> Option<Sound> {
    let s = s.as_ref()?.clone();
    let v = f32::from_bits(SFX_VOL_BITS.load(std::sync::atomic::Ordering::Relaxed)) * 0.6;
    if v > 0. { play_sound(&s, PlaySoundParams { looped: true, volume: v }); Some(s) } else { None }
}
fn set_sfx_vol(v: f32) {
    SFX_VOL_BITS.store(volume(v).to_bits(), std::sync::atomic::Ordering::Relaxed);
}
fn volume(v:f32)->f32 { if v.is_finite() { v.clamp(0.,1.) } else { 0. } }
mod sound;

// ------------------------------------------------------------------ game state
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum PetAction { Normal, FindEat, Eat, Dead }
#[derive(Clone, Copy, Debug)]
enum Sfx { PetHungry(u64, Kind), PetDie(Kind), AutoWater, CageWarning(Vec2, u8), CageEscape, BearScared(u8), BearLanding }

struct Animal {
    id: u64, // stable id for the looped hungry sound (Game::next_animal_id)
    kind: Kind,
    pos: Vec2,
    target: Option<Vec2>,
    life: f32,        // ProductionPet.life (0..HungryValue)
    prod_t: f32,      // productionTime, seconds
    prod_period: f32, // productionPeriod = ProductionPeriod * random(750..1250) ms
    action: PetAction,
    eat_t: f32,       // EAT animation clock
    bite_t: f32,      // taskEatGrass timer (+0x3bc), bite every > anim_length/2
    eat_bite: bool,   // legacy flag (unused after exe grass model)
    eating_grass: Option<usize>,
    eat_flip: bool,
    dog_reload: f32,
    dog_target: Option<u64>, // cDog+0x3d4 latched bear id (kept until scare ends)
    cat_product: Option<Prod>, // paired with target; several goods can share one position
    motion: Option<Motion>, // Eat and Dead use their own clocks.
    anim: f32,
    drop: f32,
    dead: bool,       // sold or killed by a bear (removed from play at once)
    death_t: f32,     // clock of the death animation (action == Dead)
}
impl Animal {
    // Hunger death removes the pet from gameplay at once (web field.removePet
    // while the death animation still shows); sold/bear-killed pets use `dead`.
    fn alive(&self) -> bool { !self.dead && self.action != PetAction::Dead }

    fn facing(&self) -> (Motion, bool) {
        let d = self.target.filter(|_| self.drop <= 0.).unwrap_or(self.pos) - self.pos;
        Motion::facing(d)
    }

    fn advance_motion(&mut self, dt: f32) {
        let next = match self.action {
            PetAction::Eat | PetAction::Dead => None,
            PetAction::Normal | PetAction::FindEat => Some(self.facing().0),
        };
        // A mirror flip changes the drawing transform, not the animation.
        self.anim = if next.is_some() && self.motion == next { self.anim + dt } else { 0. };
        self.motion = next;
    }
}
#[derive(Clone, Copy, PartialEq)]
enum Dest { Depot }
struct Product {
    prod: Prod,
    pos: Vec2,
    age: f32,
    flying: Option<f32>,
    from: Vec2,
    dest: Dest,
}
impl Product {
    fn warning_visible(&self) -> bool {
        let (lifespan, warning) = self.prod.field_times();
        self.flying.is_none() && self.age >= lifespan - warning
    }
}
// Grass model from farm2.exe (Grass.xml + cGrass::process 0x435d60 +
// addGrass 0x425420 + 0x40f4b0/0x40f420/0x417d50):
// grid cells 24x16 px from origin (175,185), cols 18, rows 16, odd rows
// shifted +12 px; Value (0..30) = 30 * clamp(1 - ellipse_distance, 0, 1)
// with Grass@a=50, b=35. Value is set immediately, displayed amount (`show`)
// ramps at 30/FloweringTime(0.5)=60 per s, then Value decays at
// 30/Lifespan(1200)=0.025 per s; tuft removed at Value <= 0.
const GRASS_MAX: f32 = 30.0;
const GRASS_GROW_RATE: f32 = 60.0;   // ProgressMaxValue / FloweringTime
const GRASS_DECAY_RATE: f32 = 0.025; // ProgressMaxValue / Lifespan
const GRASS_A: f32 = 50.0;
const GRASS_B: f32 = 35.0;
const GRASS_COLS: i32 = 18;
const GRASS_ROWS: i32 = 16;
struct GrassTuft {
    pos: Vec2,
    value: f32,   // Grass.Value (+0x24c)
    show: f32,    // ProgressCurrentValue (+0x234) / visual amount
    growing: bool, // +0x250 FloweringTime ramp active
}
// misc/water_drops: 21 frames, destroyed after the last frame.
struct WaterSplash {
    pos: Vec2,
    frame: f32,
}
struct Bear {
    id: u64, // stable id for cDog target latch (+0x3d4)
    arrival_age: f32,
    fall_delay: f32,
    direction: Vec2,
    btype: u8,
    pos: Vec2,
    cage_progress: u8,
    cage_time: f32,
    scare_time: f32,
    held: bool,
    anim: f32,
    eat_timer: f32, // cBear+0x3d4: accumulates dt, scan at > ReloadTime (0.5 s)
    spawn_time: f32, // game time when the bear appeared (elapsed already counts)
    landed_sfx: bool, // BearBoomSound already played at landing (0x486e90)
}
// cMoveSizeRotateEffect (0x4120a0, ctor 0x50bd20, task 0x50af10):
// Game/Effects/MoveSizeRotateEffect.xml constants loaded at 0x4271cc into
// game+0x710..+0x720.
const FX_SIZE_Y: f32 = 250.;   // +0x710 SizeY
const FX_MAX_Y: f32 = 70.;     // +0x714 MaxY
const FX_ROTATE_SPEED: f32 = 1500.; // +0x718 RotateSpeed (deg/s)
const FX_GRAVITY: f32 = 400.;  // +0x71c Gravity
const FX_END_Y: f32 = 110.;    // +0x720 EndY
const FX_INTERVALS: [(f32, f32); 2] = [(200., 300.), (500., 600.)]; // Intervals

#[derive(Clone, Copy)]
enum SpinTarget { Bear(u8), Pet(Kind) }

struct SpinFx {
    target: SpinTarget,
    origin: Vec2,
    dest: Vec2,
    t: f32,       // effect +0x294
    total: f32,   // +0x28c = t1 + t2
    split: f32,   // +0x274: scale-down starts after this time
    vx: f32,      // +0x248
    vy: f32,      // vertical launch speed (+0x24c)
    rot_dir: f32, // random sign of rotation (+0x270)
}

impl SpinFx {
    fn new(target: SpinTarget, origin: Vec2) -> Self {
        let (a, b) = FX_INTERVALS[rand::gen_range(0, FX_INTERVALS.len())];
        let x = rand::gen_range(a, b);
        let dest = vec2(x, FX_END_Y);
        // ctor 0x50bd20: t1 = rand(0, 2*|MaxY - y0|/Gravity),
        // t2 = rand(0, 2*|MaxY - dest.y|/Gravity), total = t1 + t2.
        let t1 = rand::gen_range(0.0, (2.0 * (FX_MAX_Y - origin.y).abs() / FX_GRAVITY).max(0.0));
        let t2 = rand::gen_range(0.0, (2.0 * (FX_MAX_Y - dest.y).abs() / FX_GRAVITY).max(0.0));
        let total = (t1 + t2).max(0.05);
        let split = rand::gen_range(0.0, (2.0 * (FX_SIZE_Y - origin.y).abs() / FX_GRAVITY).max(0.0));
        Self {
            target, origin, dest, t: 0., total, split,
            vx: (dest.x - origin.x) / total,
            // y(t) = y0 - t*vy + t^2*g/2, y(total) = dest.y
            vy: (origin.y - dest.y) / total + 0.5 * FX_GRAVITY * total,
            rot_dir: if rand::gen_range(0, 2) == 0 { 1. } else { -1. },
        }
    }
    fn pos(&self) -> Vec2 {
        vec2(self.origin.x + self.vx * self.t,
             self.origin.y - self.vy * self.t + 0.5 * FX_GRAVITY * self.t * self.t)
    }
    fn angle(&self) -> f32 {
        self.rot_dir * FX_ROTATE_SPEED.to_radians() * self.t
    }
    fn scale(&self) -> f32 {
        if self.t <= self.split || self.split >= self.total { 1.0 }
        else { ((self.total - self.t) / (self.total - self.split)).clamp(0.0, 1.0) }
    }
}

struct House {
    kind: HouseKind,
    spot: usize,
    level: u8, // 0..4 upgrade
    batch_size: i32, // batch count taken from depot on click; zero while idle
    progress: f32,
    drop: f32,
    anim: f32,
    overload: f32,
    // cProductionHouse+0x314/+0x318: OverloadLastClickTimeMax=0.5,
    // OverloadAnimSpeedUp=1.5. Rapid busy-house clicks start a 0.5 s window
    // in which the house animation uses dt * 1.5 (progress stays real dt).
    overload_idle_t: f32,
    overload_boost: bool,
    // cProductionHouse+0x3c (anim_loop): cleared when progress exceeds
    // MaxProductionTime; finishProduce runs once the animation reaches its end.
    finishing: bool,
    // cProductionHouse+0x310: busy clicks in the current batch, capped at
    // Overload@ClicksNum (50); reset by 0x45dce0 when production starts.
    clicks: i32,
}
// All 12 Game/Houses/*House.xml Up0..Up4: frames_count=16, anim_length=0.7.
const HOUSE_ANIM_LEN: f32 = 0.7;
const HOUSE_CLICKS_NUM: i32 = 50;
#[derive(Clone, Copy, PartialEq, Debug)]
enum CarState { Parked, Panel, Away, Returning }
#[derive(Clone, Copy, PartialEq, Debug)]
enum GameStage { Intro, Playing, Trophy }

// Game.xml BuildingPos, with the last plot lifted above the web goals panel.
const SPOTS: [Vec2; 6] = [
    vec2(154.0, 207.0), vec2(135.0, 349.0), vec2(135.0, 486.0),
    vec2(621.0, 205.0), vec2(660.0, 340.0), vec2(660.0, 450.0),
];
const FIELD: Rect = Rect { x: 170.0, y: 205.0, w: 460.0, h: 295.0 };
// Car.xml position="160 290" size 130: Car constructor x=position[0]-20, y=290
// on the 480x320 web stage -> web centre (262.5, 543.75), virtual centre x=213.
const CAR_PARK_Y: f32 = 481.75; // top of the 124px sprite, centre y = 543.75
const BEAR_FALL: [Vec2; 3] = [vec2(280.0, 220.0), vec2(400.0, 200.0), vec2(400.0, 300.0)];

fn endless_kind(typ: u8) -> Option<GoalKind> {
    Some(match typ {
        0 => GoalKind::Money,
        1 => GoalKind::Prod(Prod::Egg), 2 => GoalKind::Prod(Prod::DriedEggs),
        3 => GoalKind::Prod(Prod::Cake), 4 => GoalKind::Prod(Prod::FlouryCake),
        5 => GoalKind::Prod(Prod::Meat), 6 => GoalKind::Prod(Prod::Sirloin),
        7 => GoalKind::Prod(Prod::Bacon), 8 => GoalKind::Prod(Prod::Packet),
        9 => GoalKind::Prod(Prod::Milk), 10 => GoalKind::Prod(Prod::SourCream),
        11 => GoalKind::Prod(Prod::Butter), 12 => GoalKind::Prod(Prod::Cheese),
        13 => GoalKind::Prod(Prod::Plume), 14 => GoalKind::Prod(Prod::Fan),
        15 => GoalKind::Prod(Prod::PlumedHat), 16 => GoalKind::Prod(Prod::CarnivalDress),
        17 => GoalKind::Animals(Kind::Chicken), 18 => GoalKind::Animals(Kind::Pig),
        19 => GoalKind::Animals(Kind::Cow), 20 => GoalKind::Animals(Kind::Ostrich),
        21 => GoalKind::CagedBear(1), 22 => GoalKind::CagedBear(2),
        23 => GoalKind::CagedBear(3), 24 => GoalKind::CagedBear(4),
        25 => GoalKind::Prod(Prod::Flour), 26 => GoalKind::Prod(Prod::MeatPack),
        27 => GoalKind::Prod(Prod::CheeseFerment), 28 => GoalKind::Prod(Prod::Hat),
        29 => GoalKind::Prod(Prod::Textile),
        _ => return None,
    })
}

fn endless_house_idx(typ: u8) -> Option<usize> {
    match typ {
        2 => Some(0), 3 => Some(1), 4 => Some(2), 6 => Some(3), 7 => Some(4),
        8 => Some(5), 10 => Some(6), 11 => Some(7), 12 => Some(8), 14 => Some(9),
        15 => Some(10), 16 => Some(11), _ => None,
    }
}

#[derive(Clone)]
struct AviaBox {
    prod: Prod,
    num: i32,
}
struct FallingCargo {
    prod: Prod,
    x: f32,
    y: f32,
    target_y: f32,
    t: f32,
    dur: f32,
}
impl FallingCargo {
    fn pos(&self) -> Vec2 {
        let t = self.t.clamp(0.0, 1.0);
        vec2(self.x, self.y + (self.target_y - self.y) * (t * t * 0.35 + t * 0.65))
    }
}
impl Bear {
    fn animation(btype: u8, motion: Motion) -> (f32, f32, f32, f32) {
        let (size, cols, rows, durations) = match btype {
            0 => (100., 4., 4., [1., 0.8, 0.8, 0.8, 0.8, 0.8]),
            1 => (128., 4., 4., [1.2, 0.8, 0.9, 0.8, 0.9, 0.8]),
            2 => (162., 3., 6., [1.; 6]),
            _ => (160., 3., 6., [1.; 6]),
        };
        (size, cols, rows, durations[motion as usize])
    }
}
struct Game {
    level: usize,
    endless: bool,
    money: i32,
    money_earned: i32, // truck sales this level (money goal)
    animals: Vec<Animal>,
    products: Vec<Product>,
    sfx: Vec<Sfx>, // sounds queued by update() and drained by the main loop
    // Well.xml: water 0..100, refill over ReloadTime after paying FillWellCost,
    // auto-fill toggle on Up3 (3 stage units per frame -> 1.875 px per stage unit).
    water_reloading: bool,
    well_anim: f32,
    auto_fill: bool,
    auto_fill_t: f32,
    next_animal_id: u64,
    grass_tufts: Vec<GrassTuft>,
    water_splash: Vec<WaterSplash>,
    // Endless HousePlace: each of 6 spots offers type spot (sub 0) and
    // spot+6 (sub 1); star opening first, then money builds the house.
    place_opened: [[bool; 2]; 6],
    houses: Vec<House>,
    selected_house: Option<usize>,
    build_spot: Option<usize>,
    plane_panel: bool,
    depot: HashMap<Prod, i32>,
    dispatched: HashMap<Prod, i32>, // collected into storehouse (goal counter)
    load: HashMap<Prod, i32>,       // loaded into the car in the panel
    load_animals: Vec<Kind>,        // animals loaded to sell in the Animals tab
    car_tab_goods: bool,
    market_scroll: usize,
    time: f32,
    water: f32,
    bears: Vec<Bear>,
    fleeing: Vec<bears::Escape>,
    debris: Vec<bears::Debris>,
    spin_fx: Vec<SpinFx>, // cMoveSizeRotateEffect instances (Dog2 / bearDestroy)
    fx_spawned: u32, // lifetime count of spawned SpinFx (for tests/tuning)
    cat_claims: Vec<(u64, Vec2, Prod)>,
    visible_width: f32,
    bear_idx: usize,
    endless_bear_t: f32,
    car_state: CarState,
    car_timer: f32,
    car_pending: i32,
    car_period: f32, // full trip, fixed at dispatch
    stage: GameStage,
    paused_menu: bool,
    shake: f32,
    msg: String,
    msg_t: f32,
    earned_coins: i32, // sales credited this level
    tip_step: i32,     // tutorial sequence on level 1 (0..5, 99=done)
    plane_t: f32,      // >0 while purchase plane flies
    results_t: f32,
    results_credited: bool,
    pets_lost: bool,
    bear_destroyed_any: bool, // game+0x658: cBearDestroying::bearDestroy 0x401ca8
    without_click: bool,
    without_bear_click: bool,
    used_hint: bool,
    bears_spawned: i32,
    bears_scared: i32,
    bears_dog_caught: i32, // Dog3 catchBear 0x4861b0 (not manual cage clicks)
    air_catches: i32,
    products_harvested: i32,
    new_record: bool,
    new_award: Option<usize>,
    cage_warned: Vec<(Vec2, u8)>, // field caged bears already playing BrokeCageSound warning
    gag: Option<usize>,
    gag_t: f32,
    gag_timer: f32,
    gag_anim: f32,
    destroyed_houses_level: i32,
    // cGame+0x668/+0x66c: both accumulate dt in cGame::process from level start
    // (restart zeroes them) and are never reset on house destruction/pet death.
    endless_time: f32,
    endless_stars: i32,
    star_tools: [u8; 4],
    star_houses: [u8; 12],
    tool_opened: [bool; 4],
    house_opened: [bool; 12],
    avia_boxes: Vec<AviaBox>,
    avia_booking: Vec<(Prod, i32)>, // delivered (prod, count) pairs, one per box
    avia_flight: u8, // 0 parked, 1 to market, 2 returning to farm
    avia_x: f32,
    avia_currency: i32,
    plane_level: u8,
    falling_cargo: Vec<FallingCargo>,
    endless_goals: Vec<(GoalKind, i32, i32)>, // (kind, needed, reward stars)
    endless_total_stars: i32,
}

impl Game {
    fn new(level: usize, endless: bool, profile: &Profile) -> Self {
        let lvl = level.min(LEVELS90.len() - 1);
        let d = &LEVELS90[lvl];
        let mut g = Game {
            level: lvl, endless, money: if endless { 0 } else { d.money },
            money_earned: 0,
            // cWell::load (0x47105f) initialises well+0x2e6 (autoFill) to 1
            // on every level load, so a campaign level started with an already
            // upgraded Up3 well begins with auto-fill enabled.
            animals: Vec::new(), products: Vec::new(), sfx: Vec::new(), water_reloading: false, well_anim: 0.0, auto_fill: !endless && profile.upgrades[0] >= 3, auto_fill_t: 0.0, next_animal_id: 1,
            grass_tufts: Vec::new(), water_splash: Vec::new(), place_opened: [[false; 2]; 6],
            houses: Vec::new(), selected_house: None, build_spot: None, plane_panel: false,
            depot: HashMap::new(), dispatched: HashMap::new(), load: HashMap::new(),
            load_animals: Vec::new(),
            car_tab_goods: true, market_scroll: 0, time: 0.0, water: 100.0,
            bears: Vec::new(), fleeing: Vec::new(), debris: Vec::new(), spin_fx: Vec::new(), fx_spawned: 0, cat_claims: Vec::new(), visible_width: 900.,
            bear_idx: 0, endless_bear_t: 0.0,
            car_state: CarState::Parked, car_timer: 0.0, car_pending: 0, car_period: 0.0,
            stage: GameStage::Intro, paused_menu: false, shake: 0.0,
            msg: String::new(), msg_t: 0.0, earned_coins: 0,
            tip_step: if lvl == 0 && !endless { 0 } else { 99 },
            plane_t: 0.0, results_t: 0.0, results_credited: false,
            pets_lost: false, bear_destroyed_any: false, without_click: true, without_bear_click: true, used_hint: false,
            bears_spawned: 0, bears_scared: 0, bears_dog_caught: 0, air_catches: 0, products_harvested: 0, new_record: false, new_award: None, cage_warned: Vec::new(),
            gag: None, gag_t: 0.0, gag_timer: 12.0, gag_anim: 0.0,
            destroyed_houses_level: 0, endless_time: 0.0,
            endless_stars: 0,
            star_tools: if endless {
                [profile.upgrades[0], profile.upgrades[1], profile.upgrades[3], profile.upgrades[4]]
            } else { [0; 4] },
            star_houses: if endless { profile.house_upgrades } else { [0; 12] },
            tool_opened: [false; 4], house_opened: [false; 12],
            avia_boxes: Vec::new(), avia_booking: Vec::new(), avia_flight: 0,
            avia_x: PLANE_FARM.x, avia_currency: 0, plane_level: profile.upgrades[4],
            falling_cargo: Vec::new(),
            endless_goals: Vec::new(), endless_total_stars: 0,
        };
        if endless {
            for _ in 0..4 { g.add_endless_goal(true); }
        } else {
            // game.js addUI(): StartPets and StartMoney are added only when
            // !endless; endless starts with 0 money, no pets and empty places.
            for &(kind, n) in d.start {
                for _ in 0..n { g.spawn_animal(kind, true); }
            }
            if lvl == 0 {
                for (a, pos) in g.animals.iter_mut().zip([vec2(282., 321.), vec2(586., 259.)]) {
                    a.pos = pos;
                }
            }
            for &(kind, spot, up) in d.houses_pre {
                let ol = kind.overload_params(up.min(4)).1 as f32;
                g.houses.push(House { kind, spot: spot as usize, level: up.min(4), batch_size: 0, progress: 0.0, drop: rand::gen_range(0.0, 2.0), anim: 0.0, overload: ol, overload_idle_t: 0.5, overload_boost: false, finishing: false, clicks: 0 });
            }
        }
        g
    }
    fn spawn_animal(&mut self, kind: Kind, placed: bool) {
        let x = rand::gen_range(FIELD.x + 50.0, FIELD.x + FIELD.w - 50.0);
        let y = if placed { rand::gen_range(FIELD.y + 30.0, FIELD.y + FIELD.h - 30.0) } else { FIELD.y + 8.0 };
        // ProductionPet constructor: life = HungryValue, productionTime = 0,
        // productionPeriod = prodTimeout(20) * random(750..1250) ms.
        let id = self.next_animal_id;
        self.next_animal_id += 1;
        self.animals.push(Animal {
            id, kind, pos: vec2(x, y), target: None,
            life: kind.hungry_value(),
            prod_t: 0.0,
            prod_period: kind.period() * rand::gen_range(0.75, 1.25),
            action: PetAction::Normal, eat_t: 0.0, bite_t: 0.0, eat_bite: false, eating_grass: None,
            eat_flip: false, dog_reload: 0., dog_target: None, cat_product: None,
            motion: Some(Motion::Idle), anim: 0.,
            drop: if placed { 0.0 } else { rand::gen_range(1.0, 3.0) }, dead: false, death_t: 0.0,
        });
    }
    fn buy(&mut self, kind: Kind) -> bool {
        if self.money < kind.price() { self.say("Not enough money!"); return false; }
        if self.animals.len() >= 40 { self.say("Too many animals!"); return false; }
        self.money -= kind.price();
        self.spawn_animal(kind, false);
        self.plane_t = 1.6;
        true
    }
    fn say(&mut self, s: impl Into<String>) { self.msg = s.into(); self.msg_t = 2.5; }
    fn def(&self) -> &LevelDef90 { &LEVELS90[self.level.min(LEVELS90.len() - 1)] }
    fn goal_current(&self, goal: &(GoalKind, i32)) -> i32 {
        match goal.0 {
            GoalKind::Money => self.money_earned,
            GoalKind::Prod(p) => self.dispatched.get(&p).copied().unwrap_or(0),
            GoalKind::Animals(k) => self.animals.iter().filter(|a| a.alive() && a.kind == k).count() as i32,
            GoalKind::CagedBear(t) => self.dispatched.get(&Prod::CagedBear(t)).copied().unwrap_or(0),
        }
    }
    fn goals_met(&self) -> bool {
        !self.endless && self.def().goals.iter().all(|g| self.goal_current(g) >= g.1)
    }
    fn load_count(&self) -> i32 { self.load.values().sum::<i32>() + self.load_animals.len() as i32 }
    fn load_value(&self) -> i32 {
        self.load.iter().map(|(k, n)| k.value() * n).sum::<i32>()
            + self.load_animals.iter().map(|k| k.price() / 2).sum::<i32>()
    }
    #[cfg(test)]
    fn depot_count(&self) -> i32 { self.depot.values().sum() }
    fn depot_used(&self) -> f32 {
        self.depot.iter().map(|(pr, n)| pr.depot_size() * *n as f32).sum()
    }
    fn depot_free(&self, profile: &Profile) -> f32 {
        let pending: f32 = self.products.iter()
            .filter(|pr| pr.flying.is_some() && pr.dest == Dest::Depot)
            .map(|pr| pr.prod.depot_size()).sum();
        self.depot_capacity(profile) as f32 - self.depot_used() - pending
    }
    fn depot_fits(&self, profile: &Profile, incoming: Prod) -> bool {
        incoming.depot_size() <= self.depot_free(profile)
    }
    fn house_at_spot(&self, spot: usize) -> Option<usize> {
        self.houses.iter().position(|h| h.spot == spot)
    }
    fn spot_free(&self, spot: usize) -> bool {
        (self.endless || !self.def().houses.is_empty()) && self.house_at_spot(spot).is_none()
    }
    fn last_product(&self) -> Option<Prod> { self.products.last().map(|p| p.prod) }
    fn avia_debt(&self) -> i32 {
        self.avia_boxes.iter().map(|b| b.prod.import_price() * b.num).sum()
    }
    fn avia_car_len(&self) -> usize {
        [2usize, 3, 5, 7][self.plane_level.min(3) as usize]
    }
    fn avia_add(&mut self, prod: Prod, want: i32) -> bool {
        let cap = match prod {
            Prod::Flour => 5, Prod::MeatPack => 10, Prod::CheeseFerment => 15,
            Prod::Hat => 3, Prod::Textile => 5, _ => 0,
        };
        if cap == 0 { return false; }
        let price = prod.import_price();
        if price <= 0 { return false; }
        let afford = ((self.money - self.avia_debt()).max(0)) / price;
        let mut left = want.min(afford);
        let mut added = 0;
        let car_len = self.avia_car_len();
        while left > 0 && self.avia_boxes.len() < car_len {
            if let Some(i) = self.avia_boxes.iter().rposition(|b| b.prod == prod && b.num < cap) {
                let room = cap - self.avia_boxes[i].num;
                let n = left.min(room);
                self.avia_boxes[i].num += n;
                left -= n;
                added += n;
            } else {
                let n = left.min(cap);
                self.avia_boxes.push(AviaBox { prod, num: n });
                left -= n;
                added += n;
            }
        }
        added > 0
    }
    fn avia_remove_box(&mut self, i: usize) -> bool {
        if i < self.avia_boxes.len() {
            self.avia_boxes.remove(i);
            true
        } else {
            false
        }
    }
    fn avia_dispatch(&mut self) -> bool {
        let debt = self.avia_debt();
        if debt <= 0 || debt > self.money { return false; }
        self.money -= debt;
        for b in self.avia_boxes.drain(..) {
            self.avia_booking.push((b.prod, b.num));
        }
        self.avia_flight = 1;
        // 0x4e2aa0 trip manager: outbound path starts at Minimap FarmPos.
        self.avia_x = PLANE_FARM.x;
        self.avia_currency = debt;
        true
    }
    // 0x4e2e0f..0x4e2f1f (airplane trip process when timer reaches
    // HorsePeriod): for each delivered (prod, count) pair choose a random
    // MovingZone point; Up0 ScatteringRadius=0 gives every unit its own fresh
    // point, Up1+ scatters units around the pair base within ScatteringRadius
    // (0.2..1.0 * radius, random angle 0..360) clamped by 0x43ada0.
    // Product XML: Starting height 300..400, target = HeightOffset, speed =
    // 300 / rand(4..5) px/s when FallingSpeed=0 (0x43d7de..0x43d91e).
    fn spawn_import_cargo(&mut self, level: usize) {
        let radius = PLANE_SCATTER[level.min(3) as usize];
        let booking: Vec<(Prod, i32)> = self.avia_booking.drain(..).collect();
        for (prod, count) in booking {
            let base = random_moving_zone_point();
            for _ in 0..count.max(0) {
                let target = if radius > 0.0 {
                    let mag = radius * (0.2 + 0.8 * rand::gen_range(0.0f32, 1.0));
                    let ang = rand::gen_range(0.0f32, 360.0).to_radians();
                    clamp_moving_zone(base + vec2(mag * ang.cos(), mag * ang.sin()))
                } else {
                    random_moving_zone_point()
                };
                let start_h = rand::gen_range(300.0f32, 400.0);
                let fall_t = rand::gen_range(4.0f32, 5.0);
                let speed = 300.0 / fall_t;
                let target_h = import_height_offset(prod);
                let dur = ((start_h - target_h) / speed).max(0.01);
                self.falling_cargo.push(FallingCargo {
                    prod, x: target.x, y: target.y - start_h,
                    target_y: target.y, t: 0.0, dur,
                });
            }
        }
    }
    fn endless_goal_current(&self, g: &(GoalKind, i32, i32)) -> i32 {
        match g.0 {
            GoalKind::Money => self.money_earned,
            GoalKind::Prod(p) => self.dispatched.get(&p).copied().unwrap_or(0),
            GoalKind::Animals(k) => self.animals.iter().filter(|a| a.alive() && a.kind == k).count() as i32,
            GoalKind::CagedBear(t) => self.dispatched.get(&Prod::CagedBear(t)).copied().unwrap_or(0),
        }
    }
    // game.js addGoals()/addEndlessGoal() filters:
    //  - unique type among the four active goals;
    //  - product-house types 2..16 need opening cost <= run stars (field.stars);
    //  - EndlessStars <= 20 or <= field.totalStars (stars earned this run).
    fn endless_allowed(&self, e: &EGoal, active: &[GoalKind], initial: bool) -> bool {
        let kind = match endless_kind(e.typ) { Some(k) => k, None => return false };
        if active.contains(&kind) { return false; }
        // Initial addGoals() excludes product-house types 2..16 entirely;
        // addEndlessGoal() later allows them once opening cost <= run stars.
        if initial && e.typ >= 2 && e.typ <= 16 { return false; }
        if let Some(hi) = endless_house_idx(e.typ) {
            if STAR_HOUSE_COSTS[hi][0] > self.endless_stars { return false; }
        }
        e.stars <= 20 || e.stars <= self.endless_total_stars
    }
    fn add_endless_goal(&mut self, initial: bool) {
        let active: Vec<GoalKind> = self.endless_goals.iter().map(|g| g.0).collect();
        for _ in 0..2000 {
            let e = &ENDLESS_GOALS[rand::gen_range(0, ENDLESS_GOALS.len())];
            if self.endless_allowed(e, &active, initial) {
                if let Some(kind) = endless_kind(e.typ) {
                    self.endless_goals.push((kind, e.val, e.stars));
                    return;
                }
            }
        }
        for e in ENDLESS_GOALS {
            if self.endless_allowed(e, &active, initial) {
                if let Some(kind) = endless_kind(e.typ) {
                    self.endless_goals.push((kind, e.val, e.stars));
                    return;
                }
            }
        }
    }
    fn endless_update_goals(&mut self) {
        // Like the web preTick loops, handle one completed goal per update tick;
        // its slot is replaced immediately by addEndlessGoal().
        if let Some(i) = self.endless_goals.iter().position(|g| self.endless_goal_current(g) >= g.1) {
            let reward = self.endless_goals[i].2;
            self.endless_goals.remove(i);
            self.endless_stars += reward;
            if reward > 0 { self.endless_total_stars += reward; }
            self.add_endless_goal(false);
        }
    }
    // Two-step endless upgrades from game.js: star opening cost makes the
    // money upgrade button visible; paying money applies upgrade() effects.
    fn endless_star_cost(&self, slot: usize) -> Option<i32> {
        if !self.endless { return None; }
        if slot < 4 {
            if self.tool_opened[slot] { return None; }
            let c = &STAR_TOOL_COSTS[slot];
            let lvl = self.star_tools[slot] as usize;
            // All four tools define Up0..Up3 and access == 3 -> at most 3 upgrades.
            if lvl < 3 && lvl < c.len() { Some(c[lvl]) } else { None }
        } else {
            let h = slot - 4;
            if h >= 12 || self.house_opened[h] { return None; }
            let hk = HouseKind::ALL[h];
            let lvl = self.star_houses[h] as usize;
            if lvl < hk.max_level() as usize { Some(STAR_HOUSE_COSTS[h][lvl]) } else { None }
        }
    }
    fn endless_money_cost(&self, slot: usize) -> Option<i32> {
        if !self.endless { return None; }
        if slot < 4 {
            if !self.tool_opened[slot] { return None; }
            let c = &TOOL_MONEY_COSTS[slot];
            let lvl = self.star_tools[slot] as usize;
            if lvl < 3 && lvl < c.len() { Some(c[lvl]) } else { None }
        } else {
            let h = slot - 4;
            if h >= 12 || !self.house_opened[h] { return None; }
            let hk = HouseKind::ALL[h];
            let lvl = self.star_houses[h] as usize;
            if lvl < hk.max_level() as usize { Some(HOUSE_COSTS[h][lvl]) } else { None }
        }
    }
    fn buy_endless_star(&mut self, slot: usize) -> bool {
        if let Some(cost) = self.endless_star_cost(slot) {
            if self.endless_stars >= cost {
                self.endless_stars -= cost;
                if slot < 4 { self.tool_opened[slot] = true; }
                else { self.house_opened[slot - 4] = true; }
                return true;
            }
        }
        false
    }
    fn buy_endless_money(&mut self, slot: usize) -> bool {
        if let Some(cost) = self.endless_money_cost(slot) {
            if self.money >= cost {
                self.money -= cost;
                if slot < 4 {
                    self.tool_opened[slot] = false;
                    self.star_tools[slot] += 1;
                    if slot == 0 && self.star_tools[0] == 3 {
                        // Well.prototype.upgrade(): 3 == curUp -> switchToAutoFill().
                        self.auto_fill = true;
                        self.water_reloading = false;
                        self.well_anim = 0.0;
                    }
                } else {
                    let hidx = slot - 4;
                    self.house_opened[hidx] = false;
                    self.star_houses[hidx] += 1;
                    // House.upgrade() effect on every placed house of that kind.
                    for h in &mut self.houses {
                        if h.kind as usize == hidx && h.level < h.kind.max_level() {
                            h.level += 1;
                            h.overload = h.kind.overload_params(h.level).1 as f32;
                        }
                    }
                }
                return true;
            }
        }
        false
    }
    fn well_level(&self, profile: &Profile) -> u8 {
        if self.endless { self.star_tools[0] } else { profile.upgrades[0] }
    }
    // Well.xml Up0..Up3: (DeltaWater, ReloadTime, FillWellCost).
    fn well_params(&self, profile: &Profile) -> (f32, f32, f32) {
        const DELTA: [f32; 4] = [20.0, 15.0, 10.0, 1.0];
        const RELOAD: [f32; 4] = [3.0, 4.0, 3.0, 4.0];
        const FILL: [f32; 4] = [19.0, 17.0, 15.0, 7.0];
        let l = self.well_level(profile).min(3) as usize;
        (DELTA[l], RELOAD[l], FILL[l])
    }
    // Well.prototype.onmouseup: Up3 toggles autoFill, otherwise fill():
    // only when water is empty and not already reloading; pays FillWellCost.
    // Returns 0 = no action, 1 = well sound, 2 = not enough money, 3 = auto-fill toggled on.
    fn well_click(&mut self, profile: &Profile) -> u8 {
        if self.well_level(profile) >= 3 {
            // cWell::clicked 0x46ec47..0x46ecaf: toggle well+0x2e6 (autoFill),
            // then always play ClickWellAutoSound [well+0x2e8]; game+0x2a0
            // (auto-fill timer) is not touched by the click.
            self.auto_fill = !self.auto_fill;
            return 3;
        }
        let (_, _, fill_cost) = self.well_params(profile);
        // cWell::process 0x470177 sets the "can fill" flag (well+0x2e4) when
        // water <= 1e-5 and not reloading; clicked() requires that flag.
        if self.water <= 1e-5 && !self.water_reloading {
            if (self.money as f32) < fill_cost { return 2; }
            self.money -= fill_cost as i32;
            self.water_reloading = true;
            self.well_anim = 0.0;
            return 1;
        }
        0
    }
    fn depot_capacity(&self, profile: &Profile) -> i32 {
        if self.endless {
            [60, 100, 200, 800][self.star_tools[1].min(3) as usize]
        } else { profile.depot_capacity() }
    }
    fn car_capacity(&self, profile: &Profile) -> i32 {
        if self.endless {
            [10, 20, 30, 50][self.star_tools[2].min(3) as usize]
        } else { profile.car_capacity() }
    }
    fn plane_horse_period(&self) -> f32 {
        let lvl = if self.endless { self.star_tools[3] } else { self.plane_level };
        [20.0f32, 15.0, 10.0, 5.0][lvl.min(3) as usize]
    }
    // 0x412ca0: Endless and all four tool levels == 3 and all 12 house
    // levels == 4 (game+0x5f0..+0x62c), independent of placement/opening.
    fn star_buttons_hidden(&self) -> bool {
        self.star_tools.iter().all(|&l| l == 3)
            && self.star_houses.iter().all(|&l| l == 4)
    }
    fn upgrade_button_cost(&self, slot: usize) -> Option<(i32, bool)> {
        if let Some(c) = self.endless_money_cost(slot) { Some((c, true)) }
        else { self.endless_star_cost(slot).map(|c| (c, false)) }
    }
    fn overload_house(&mut self, hi: usize) -> bool {
        if hi >= self.houses.len() || self.houses[hi].batch_size <= 0 { return false; }
        let h = &mut self.houses[hi];
        // cProductionHouse::clicked 0x4607fc..0x460819: clicks counter
        // house+0x310 is capped at Overload@ClicksNum (50); extra clicks are
        // ignored before any boost/progress/overload change.
        if h.clicks >= HOUSE_CLICKS_NUM { return false; }
        h.clicks += 1;
        // cProductionHouse::clicked (0x4607f3): a busy-house click inside
        // OverloadLastClickTimeMax (0.5 s) enables the 1.5x animation speed-up
        // flag, then resets the since-last-click timer.
        if !h.overload_boost && h.overload_idle_t < 0.5 { h.overload_boost = true; }
        h.overload_idle_t = 0.0;
        // 0x460855..0x460874: progress += [struct+0x14]. loadUpgrade (0x45e79f)
        // scales DeltaTimePart = raw * MaxProductionTime / ClicksNum.
        let raw_delta = h.kind.overload_params(h.level).0;
        h.progress += raw_delta * h.kind.prod_time(h.level) / HOUSE_CLICKS_NUM as f32;
        // 0x460879..0x4608b9: overload bar -= 1; <= 0 destroys the house.
        h.overload -= 1.0;
        if h.overload <= 0.0 {
            self.houses.remove(hi);
            self.selected_house = None;
            self.destroyed_houses_level += 1;
            return true;
        }
        false
    }
    // cProductionHouse::clicked (0x4608f1): clicking an idle house takes
    // min(ProductionNum, depot count of each needed input) from cDepot and
    // starts a batch; partial counts are allowed as in the original.
    fn start_house_from_depot(&mut self, hi: usize) -> bool {
        let Some(h) = self.houses.get(hi) else { return false; };
        if h.batch_size > 0 { return false; }
        let kind = h.kind;
        let level = h.level;
        let inputs = kind.inputs();
        let mut count = kind.inputs_needed(level);
        for &inp in inputs {
            count = count.min(self.depot.get(&inp).copied().unwrap_or(0));
        }
        if count <= 0 { return false; }
        for &inp in inputs {
            if let Some(n) = self.depot.get_mut(&inp) {
                *n -= count;
                if *n <= 0 { self.depot.remove(&inp); }
            }
        }
        let h = &mut self.houses[hi];
        h.batch_size = count;
        h.progress = 0.0;
        h.anim = 0.0;
        h.finishing = false;
        h.clicks = 0;
        // 0x45dce0 called at the end of the idle-clicked branch: clicks=0,
        // since-last-click timer = OverloadLastClickTimeMax (0.5), boost off.
        h.overload_idle_t = 0.5;
        h.overload_boost = false;
        true
    }

    fn click_gag(&mut self, p: &mut Profile, m: Vec2) -> bool {
        if let Some(i) = self.gag {
            if gag::hit(i, m) {
                p.gags[i] = true;
                self.gag = None;
                return true;
            }
        }
        false
    }

    fn spawn_bear(&mut self, btype: u8) {
        let pos = BEAR_FALL[rand::gen_range(0, BEAR_FALL.len())];
        self.insert_bear(btype, pos, 0., Bear::fall_duration(btype));
    }

    // Game.xml BearFallDelay="0 2"; BearFallPositions are used verbatim.
    fn add_bear(&mut self, btype: u8, elapsed: f32) {
        let pos = BEAR_FALL[rand::gen_range(0, BEAR_FALL.len())];
        let delay = rand::gen_range(0., 2.);
        self.insert_bear(btype, pos, delay, elapsed);
    }

    fn insert_bear(&mut self, btype: u8, pos: Vec2, fall_delay: f32, elapsed: f32) {
        self.bears_spawned += 1;
        let id = self.bears_spawned as u64;
        let mut bear = Bear { id, btype, arrival_age: 0., fall_delay, direction: Vec2::ZERO, pos,
            cage_progress: 0, cage_time: 0., scare_time: 0., held: false, anim: 0.,
            eat_timer: elapsed, spawn_time: self.time - elapsed, landed_sfx: false };
        bear.advance_arrival(elapsed);
        // A bear inserted already on the ground (elapsed covers the fall)
        // has effectively landed before this frame; don't replay its boom.
        bear.landed_sfx = bear.landed();
        self.bears.push(bear);
        self.say("A bear! Click repeatedly to build a cage.");
    }

    fn update(&mut self, dt: f32, profile: &mut Profile) {
        if self.stage == GameStage::Trophy {
            self.results_t += dt;
            // 0x412930: cLevelResultsPanel (global 0x6f35d8) is visible and
            // [+0x1de]==0 until its results sequence completes (0x4b0b82),
            // which blocks award checks. Once results_t >= COUNT_SECS the
            // next unearned rule is evaluated (one popup at a time).
            if self.results_t >= results::COUNT_SECS && self.new_award.is_none() {
                if let Some(a) = check_awards(self, profile) { self.new_award = Some(a); }
            }
            return;
        }
        if self.stage != GameStage::Playing || self.paused_menu || self.car_state == CarState::Panel { return; }
        self.time += dt;
        profile.playtime_sec += dt;
        self.msg_t = (self.msg_t - dt).max(0.0);
        self.shake = (self.shake - dt * 3.0).max(0.0);
        self.plane_t = (self.plane_t - dt).max(0.0);
        if self.endless {
            self.endless_time += dt;
        }
        self.gag_anim += dt;
        if let Some(i) = self.gag {
            self.gag_t -= dt;
            if self.gag_t <= 0.0 { self.gag = None; }
            let _ = i;
        } else {
            self.gag_timer -= dt;
            if self.gag_timer <= 0.0 {
                let avail: Vec<usize> = (0..gag::COUNT).filter(|i| !profile.gags[*i]).collect();
                if !avail.is_empty() {
                    self.gag = Some(avail[rand::gen_range(0, avail.len())]);
                    self.gag_t = 15.0;
                    self.gag_timer = 35.0;
                } else {
                    self.gag_timer = 60.0;
                }
            }
        }
        if self.endless { self.endless_update_goals(); }
        // cAwardManager::process evaluates rules each frame while playing, but
        // stops while its own new-award popup is open (0x412930).
        if self.new_award.is_none() {
            if let Some(a) = check_awards(self, profile) { self.new_award = Some(a); }
        }
        // cGame::process 0x42b700..0x42b991: autoFill (Up3) accumulates
        // game+0x2a0 and when it exceeds GrassAppearanceTime (Game.xml = 1 s,
        // game+0x29c) pays FillWellCost (well+level*0x34+0x2f4), resets the
        // timer and spawns grass at a random MovingZone point. With too little
        // money it keeps autoFill enabled and leaves the timer running; water
        // is not consumed, and 0x425420 skips GrassSound when well level == 3.
        let (_delta, reload_time, fill_cost) = self.well_params(profile);
        if self.well_level(profile) >= 3 && self.auto_fill {
            self.auto_fill_t += dt;
            if self.auto_fill_t > 1.0 && (self.money as f32) >= fill_cost {
                self.money -= fill_cost as i32;
                self.auto_fill_t = 0.0;
                let at = self.random_grass_point();
                self.spawn_grass(at);
            }
        }
        if self.water_reloading {
            self.water = (self.water + 100.0 * dt / reload_time).min(100.0);
            self.well_anim += dt;
            if self.water >= 100.0 {
                self.water = 100.0;
                self.water_reloading = false;
                self.well_anim = 0.0;
            }
        }
        // cGrass::process 0x435d60: while flowering, displayed amount ramps
        // 0 -> Value at ProgressMaxValue/FloweringTime = 60/s; once finished,
        // Value decays at ProgressMaxValue/Lifespan = 0.025/s.
        for tf in &mut self.grass_tufts {
            if tf.growing {
                tf.show = (tf.show + dt * GRASS_GROW_RATE).min(tf.value);
                if tf.show >= tf.value { tf.growing = false; }
            } else {
                tf.value = (tf.value - dt * GRASS_DECAY_RATE).max(0.0);
                tf.show = tf.value;
            }
        }
        // water drops play 21 frames
        for sp in &mut self.water_splash { sp.frame += dt * 30.0; }
        self.water_splash.retain(|sp| sp.frame < 21.0);

        // bear schedule from the level record (endless: periodic random types)
        let mut landed_now = 0;
        for b in &mut self.bears {
            b.advance_arrival(dt);
            // cBear landing/bounce task finish 0x486e90: play BearBoomSound
            // (game+0x5cc) once when the bear reaches the ground.
            if b.landed() && !b.landed_sfx { b.landed_sfx = true; landed_now += 1; }
        }
        for _ in 0..landed_now { self.sfx.push(Sfx::BearLanding); }
        if self.endless {
            // cGame::process timer game+0x284 and cGame spawn wave 0x41fce0:
            // Game.xml/EndlessMode BearCount="1 3" -> min + rand % (max-min)
            // gives 1 or 2 bears; BearWaitTime="60 300" is the next wait.
            if self.endless_bear_t > 0.0 {
                self.endless_bear_t -= dt;
            } else {
                // 0x41fce0 builds the bear-type candidate list from the four
                // cPet farm lists via 0x418290 (ids 17..20 = Chicken, Pig,
                // Cow, Ostrich counts):
                // Ostrich -> [2,3]; Cow -> [1,2,3]; Pig -> [0,1,2];
                // Chicken -> [0,1]; no animals -> empty (no spawn).
                let has = |k: Kind| self.animals.iter().any(|a| a.kind == k && a.alive());
                let types: &[u8] = if has(Kind::Ostrich) { &[2, 3] }
                    else if has(Kind::Cow) { &[1, 2, 3] }
                    else if has(Kind::Pig) { &[0, 1, 2] }
                    else if has(Kind::Chicken) { &[0, 1] }
                    else { &[] };
                let count = rand::gen_range(1, 3);
                for _ in 0..count {
                    if !types.is_empty() {
                        let bt = types[rand::gen_range(0, types.len())];
                        self.add_bear(bt, 0.0);
                    }
                }
                self.endless_bear_t = rand::gen_range(60.0, 300.0);
            }
        } else {
            while self.bear_idx < self.def().bears.len() && self.time >= self.def().bears[self.bear_idx].0 {
                let (at, bt) = self.def().bears[self.bear_idx];
                self.add_bear(bt, self.time - at);
                self.bear_idx += 1;
            }
        }

        // houses: production cycles (started only by clicking the house and
        // consuming inputs from cDepot, as in cProductionHouse::clicked).
        let mut house_outputs: Vec<(Prod, Vec2)> = Vec::new();
        for h in &mut self.houses {
            // cProductionHouse::process 0x45f1a0: OverloadAnimSpeedUp=1.5
            // scales only the animation time (house+0x1a8); production
            // progress and the boost timer use real dt.
            let house_dt = if h.overload_boost { dt * 1.5 } else { dt };
            h.drop = (h.drop - dt).max(0.0);
            if h.batch_size == 0 {
                // 0x45f33b idle branch calls vtable+0xc8 (&0) = setFrame(0)
                // via 0x53b800, so an idle house rests on animation frame 0.
                h.anim = 0.0;
                h.finishing = false;
                // 0x45f356: overload bar recovers while house+0x2f8 == 0.
                let (_, max, rec) = h.kind.overload_params(h.level);
                if h.overload < max as f32 {
                    h.overload = (h.overload + rec * dt).min(max as f32);
                }
            } else if h.finishing {
                // 0x45f257..0x45f298: house+0x3c (anim_loop) == 0 — wait for
                // the animation to reach anim_length=0.7 (base 0x5384b0 clamps
                // anim_time to anim_length when loop is off); exact equality
                // triggers finishProduce on the following frame.
                if h.anim >= HOUSE_ANIM_LEN {
                    h.anim = HOUSE_ANIM_LEN;
                    // cProductionHouse::finishProduce (0x45c473): spawn the
                    // finished batch as field products near the house.
                    let count = h.batch_size;
                    let out = h.kind.output();
                    let base = SPOTS[h.spot.min(5)] + vec2(18.0, 26.0);
                    for i in 0..count {
                        let dx = (i as f32 - (count - 1) as f32 * 0.5) * 24.0;
                        house_outputs.push((out, base + vec2(dx, 0.0)));
                    }
                    h.batch_size = 0;
                    h.progress = 0.0;
                    h.finishing = false;
                    h.anim = 0.0;
                    h.overload_boost = false;
                } else {
                    h.anim = (h.anim + house_dt).min(HOUSE_ANIM_LEN);
                }
                // 0x45f303..0x45f339: timer and boost window stay active
                // while 2f8 && 2f9 (finishing included).
                h.overload_idle_t += dt;
                if h.overload_boost && h.overload_idle_t >= 0.5 { h.overload_boost = false; }
            } else {
                // 0x45f29a..0x45f2f9: producing, anim_loop == 1.
                h.anim += house_dt;
                h.progress += dt;
                if h.progress > h.kind.prod_time(h.level) {
                    h.progress = h.kind.prod_time(h.level);
                    h.finishing = true;
                }
                // Base animation update 0x5384b0: modulo wrap while looping
                // (anim_time > anim_length), clamp once looping stopped.
                if h.anim > HOUSE_ANIM_LEN {
                    if h.finishing {
                        h.anim = HOUSE_ANIM_LEN;
                    } else {
                        let k = (h.anim / HOUSE_ANIM_LEN).floor();
                        h.anim -= k * HOUSE_ANIM_LEN;
                    }
                }
                h.overload_idle_t += dt;
                if h.overload_boost && h.overload_idle_t >= 0.5 { h.overload_boost = false; }
            }
        }
        for (prod, pos) in house_outputs {
            self.products.push(Product { prod, pos, age: 0.0, flying: None,
                from: pos, dest: Dest::Depot });
        }

        // ProductionPet.tick() from game.js for farm animals (Dog/Cat guard
        // logic is separate):
        //  - productionTime accumulates regardless of hunger and every
        //    productionPeriod = 20 s * random(750..1250) ms spawns a product;
        //  - life <= HungryValue * HungryPart with grass on the field starts
        //    FIND_EAT (hungry sound), otherwise life -= HungrySpeed * dt;
        //  - FIND_EAT walks to the nearest tuft at HungryMovingSpeed (no decay),
        //    EAT plays the 16-frame eat animation: at the middle frame life +=
        //    OneTimeBite and tuft.Value -= 1 (tuft vanishes at Value <= 0); at
        //    the end, life >= HungryValue stops eating (clamped), otherwise the
        //    next tuft is picked or the pet starves and wanders;
        //  - life <= 0: death animation + die sound + petsLost.
        let mut new_products: Vec<Product> = Vec::new();
        let mut animals = std::mem::take(&mut self.animals);
        self.cat_claims.clear();
        self.update_field_cages(profile, dt);
        for a in &mut animals {
            if a.dead { continue; }
            if a.kind.is_guard() {
                let falling = a.drop.max(0.).min(dt);
                a.drop -= falling;
                a.pos.y += falling * 80.;
                self.update_helper(a, profile, dt - falling);
                continue;
            }
            if a.drop > 0.0 { a.drop -= dt; a.pos.y += dt * 80.0; continue; }
            if a.action == PetAction::Dead {
                a.death_t += dt;
                continue;
            }
            // 1) production (independent of hunger, stops only at death)
            a.prod_t += dt;
            if a.prod_t >= a.prod_period {
                a.prod_period = a.kind.period() * rand::gen_range(0.75, 1.25);
                a.prod_t = 0.0;
                new_products.push(Product {
                    prod: Prod::from_kind(a.kind),
                    pos: a.pos + vec2(a.kind.size() * 0.3, a.kind.size() * 0.45),
                    age: 0.0, flying: None, from: Vec2::ZERO, dest: Dest::Depot,
                });
            }
            match a.action {
                PetAction::Eat => {
                    // cProductionPet::taskEatGrass 0x48ec40: while the tuft has
                    // Value > 0, every time bite timer [0x3bc] exceeds half of
                    // the EAT anim_length, subtract OneTimeBite (clamped at 0)
                    // from Grass.Value and add the actually removed delta to
                    // life, then reset the bite timer. When the tuft is
                    // exhausted, taskEndEatGrass 0x4910e0 runs: clamp to
                    // HungryValue and go Normal, otherwise keep seeking grass.
                    let dur = a.kind.eat_duration();
                    a.eat_t += dt;
                    a.bite_t += dt;
                    if a.bite_t > dur * 0.5 {
                        a.bite_t = 0.0;
                        let mut bite = 0.0;
                        if let Some(gi) = a.eating_grass {
                            if let Some(g) = self.grass_tufts.get_mut(gi) {
                                bite = g.value.min(a.kind.one_time_bite());
                                g.value -= bite;
                                if g.show > g.value { g.show = g.value; }
                            }
                        }
                        a.life += bite;
                        let empty = a.eating_grass.map_or(true, |gi| {
                            self.grass_tufts.get(gi).map_or(true, |g| g.value <= 0.0)
                        });
                        if empty {
                            a.eat_t = 0.0;
                            a.bite_t = 0.0;
                            if a.life >= a.kind.hungry_value() {
                                a.life = a.kind.hungry_value();
                                a.action = PetAction::Normal;
                                a.target = None;
                                a.eating_grass = None;
                            } else if let Some((gi, gpos)) = self.nearest_grass(a.pos) {
                                a.action = PetAction::FindEat;
                                a.eating_grass = Some(gi);
                                a.target = Some(gpos + vec2(rand::gen_range(-18.75, 18.75), rand::gen_range(-18.75, 18.75)));
                            } else {
                                a.action = PetAction::Normal;
                                a.target = None;
                                a.eating_grass = None;
                            }
                        }
                    }
                }
                PetAction::FindEat => {
                    // cProductionPet::process 0x494d5c skips life decay only in
                    // state 2 (EAT); state 1 (going to grass) still decays life.
                    if let Some(t) = a.target {
                        let d = t - a.pos;
                        let step = a.kind.hungry_move_speed() * dt;
                        if d.length() <= step.max(4.0) {
                            a.pos = t;
                            // eatGrass(): start EAT only while a tuft still has value
                            let gi = a.eating_grass.unwrap_or(0);
                            if self.grass_tufts.get(gi).is_some_and(|g| g.value > 0.0) {
                                // changeState(11): s1EAT with a random scaleX = +-1
                                a.action = PetAction::Eat;
                                a.eat_t = 0.0;
                                a.eat_bite = false;
                                a.eat_flip = rand::gen_range(0, 2) == 0;
                            } else {
                                a.action = PetAction::Normal;
                                a.target = None;
                            }
                        } else {
                            a.pos += d.normalize() * step;
                        }
                    } else {
                        a.action = PetAction::Normal;
                    }
                    if a.action == PetAction::FindEat {
                        a.life -= a.kind.hungry_speed() * dt;
                        if a.life <= 0.0 {
                            a.life = 0.0;
                            a.action = PetAction::Dead;
                            a.death_t = 0.0;
                            a.target = None;
                            a.eating_grass = None;
                            self.pets_lost = true;
                            self.sfx.push(Sfx::PetDie(a.kind));
                        }
                    }
                }
                PetAction::Normal => {
                    // 2) hunger trigger (0x494c2e..0x494c58): strict
                    // life < HungryValue * HungryPart; state becomes 1 and,
                    // like any non-EAT state, life still decays this tick.
                    if a.life < a.kind.hungry_value() * a.kind.hungry_part() {
                        if let Some((gi, gpos)) = self.nearest_grass(a.pos) {
                            a.action = PetAction::FindEat;
                            a.eating_grass = Some(gi);
                            a.target = Some(gpos + vec2(rand::gen_range(-18.75, 18.75), rand::gen_range(-18.75, 18.75)));
                            // playSound(hungrySound, true): looped until EAT/death
                            self.sfx.push(Sfx::PetHungry(a.id, a.kind));
                            a.life -= a.kind.hungry_speed() * dt;
                            if a.life <= 0.0 {
                                a.life = 0.0;
                                a.action = PetAction::Dead;
                                a.death_t = 0.0;
                                a.target = None;
                                a.eating_grass = None;
                                self.pets_lost = true;
                                self.sfx.push(Sfx::PetDie(a.kind));
                            }
                            continue;
                        }
                    }
                    // normal wandering: web move() destination t=140..360, s=115..190 stage
                    if a.target.map_or(true, |t| a.pos.distance(t) <= 4.0) {
                        a.target = Some(vec2(rand::gen_range(212.5, 625.0), rand::gen_range(215.6, 356.3)));
                    }
                    let t = a.target.unwrap();
                    let d = t - a.pos;
                    let step = a.kind.speed() * dt;
                    if d.length() <= step { a.pos = t; } else { a.pos += d.normalize() * step; }
                    // 3) hunger decay outside FIND_EAT / EAT
                    a.life -= a.kind.hungry_speed() * dt;
                    // 4) death
                    if a.life <= 0.0 {
                        a.life = 0.0;
                        a.action = PetAction::Dead;
                        a.death_t = 0.0;
                        a.target = None;
                        a.eating_grass = None;
                        self.pets_lost = true;
                        self.sfx.push(Sfx::PetDie(a.kind));
                    }
                }
                PetAction::Dead => {}
            }
        }
        // Resolve the state after movement, including branches that exited early.
        for a in &mut animals { a.advance_motion(dt); }
        self.animals = animals;
        // Grass.prototype.tick(): frame = frames * Value / maxValue, removed at 0
        self.grass_tufts.retain(|g| g.value > 0.0);
        // death animation finished (web onchangeframe -> destroy)
        self.animals.retain(|a| !(a.action == PetAction::Dead && a.death_t >= a.kind.death_duration()));
        self.products.extend(new_products);

        let occupied = self.occupied_slots();
        let dog_up = profile.upgrades[5].min(3);
        let mut finished: Vec<(u8, Vec2, f32)> = Vec::new();
        self.bears.retain_mut(|b| {
            if !b.held { b.scare_time = 0.; }
            // cDog::taskScareBear 0x479bf9: when [dog+0x430] <= 0 the task
            // returns 0 forever (Dog0 keeps holding the bear, no auto finish).
            if dog_up == 0 { return true; }
            let excess = b.scare_time - b.scare_duration(profile);
            if excess < 0. { return true; }
            finished.push((b.btype, b.pos, excess));
            false
        });
        if !finished.is_empty() {
            // cBear::onDogScareFinish 0x486770 branches on dog upgrade:
            //   1 -> startRunningBearEffect (0x4267f0) + ScareFleeSound;
            //   2 -> log + cMoveSizeRotateEffect (0x4120a0), no CagedBear;
            //   3 -> catchBear (0x4861b0): removes bear and creates the
            //        CagedBear field product (same as cage completion).
            match dog_up {
                1 => {
                    for &(btype, pos, excess) in &finished {
                        self.fleeing.push(bears::Escape::new(btype, pos, excess, &occupied));
                        self.sfx.push(Sfx::BearScared(btype));
                    }
                    self.bears_scared += finished.len() as i32;
                    self.say("The guard chased the bear away!");
                }
                2 => {
                    for &(btype, pos, _) in &finished {
                        // 0x48693a: cMoveSizeRotateEffect(game, bear, &pos).
                        self.spin_fx.push(SpinFx::new(SpinTarget::Bear(btype), pos));
                        self.fx_spawned += 1;
                    }
                    self.bears_scared += finished.len() as i32;
                }
                _ => {
                    for &(btype, pos, _) in &finished {
                        let n = btype.min(3) + 1;
                        self.products.push(Product { prod: Prod::CagedBear(n), pos, age: 0.,
                            flying: None, from: pos, dest: Dest::Depot });
                        profile.bears_caged += 1;
                        self.bears_dog_caught += 1;
                    }
                    self.say("Bear caged! Click the cage to send it to the storehouse.");
                }
            }
        }

        // cBear::process (0x485960): each active bear accumulates dt in
        // +0x3d4 and when it exceeds ReloadTime (Bear.xml 0.5 s) resets it to
        // 0 and scans all registered cBearDestroying objects (field products,
        // production animals, cats) around the bear's ground position with
        // radius CollisionRadius=30 (Bear.xml, vtable+0x164):
        //   isBearCatch 0x43c6a0 (product), 0x48fd50 (animal), 0x4723d0 (cat)
        //   result 2 -> reactor.bearDestroy() (vtable+4)
        //   result 1 -> cGame::startRunningBearEffect + ScareFleeSound
        //   result 0 -> ignore
        // Animal table 0x48fd50 (jump table 0x49018c), kinds 0..3 =
        // Chicken, Pig, Cow, Ostrich; bears 0..3 = Panda, Brown, Grizzly, White:
        //   Panda:   chicken 2, pig 0, cow/ostrich 1
        //   Brown:   chicken/pig 2, cow 0, ostrich 1
        //   Grizzly: chicken/pig/cow 2, ostrich 0
        //   White:   all 2
        // Products and cats never return 1. Bears do not walk toward targets:
        // cBear has only the falling task (0x481800) and the landing/bounce
        // task (0x480230); damage is the periodic radius scan.
        const BEAR_RELOAD: f32 = 0.5;
        const BEAR_RADIUS_SQ: f32 = 30.0 * 30.0;
        let mut eaten_products: Vec<usize> = Vec::new();
        let mut scared: Vec<(u64, u8, Vec2)> = Vec::new();
        let mut eaten_cats: Vec<u64> = Vec::new();
        for bi in 0..self.bears.len() {
            let held = self.bears[bi].held || self.bears[bi].caged(profile);
            self.bears[bi].direction = Vec2::ZERO;
            self.bears[bi].anim += dt;
            if held { continue; }
            // Only the time since the bear appeared counts; a bear spawned
            // in this frame (spawn_time == time) gets zero for this frame.
            let active = (self.time - self.bears[bi].spawn_time).clamp(0.0, dt);
            self.bears[bi].eat_timer += active;
            // Original resets +0x3d4 to 0 at each scan; subtracting the fixed
            // interval keeps the same 0.5 s scan cadence when a test (or a
            // long frame) advances time in one large dt.
            while self.bears[bi].eat_timer > BEAR_RELOAD {
                self.bears[bi].eat_timer -= BEAR_RELOAD;
                let (bid, btype, bp) = (self.bears[bi].id, self.bears[bi].btype, self.bears[bi].pos);
                let bt = btype.min(3);
                for (pi, pr) in self.products.iter().enumerate() {
                    // cCagedBear is a separate class, not a cBearDestroying;
                    // a product already picked up (flying to depot) has left the
                    // field position where it was registered.
                    if pr.flying.is_some() || matches!(pr.prod, Prod::CagedBear(_)) { continue; }
                    if pr.pos.distance_squared(bp) <= BEAR_RADIUS_SQ {
                        eaten_products.push(pi);
                    }
                }
                for a in self.animals.iter_mut() {
                    if a.drop > 0.0 || !a.alive() { continue; }
                    // cDog has no cBearDestroying subobject, so dogs are not
                    // in the 0x6f37c8 reactor list; cats are (cCat::isBearCatch
                    // 0x4723d0 returns 2 for any bear within radius, then
                    // cCat::bearDestroy 0x476d70 clears its claims/target and
                    // removes it with the 0x4120a0 effect).
                    if a.kind == Kind::Dog { continue; }
                    if a.pos.distance_squared(bp) > BEAR_RADIUS_SQ { continue; }
                    if a.kind == Kind::Cat {
                        a.dead = true;
                        eaten_cats.push(a.id);
                        self.spin_fx.push(SpinFx::new(SpinTarget::Pet(Kind::Cat), a.pos));
                        self.fx_spawned += 1;
                        self.pets_lost = true;
                        self.shake = 1.0;
                        continue;
                    }
                    let k = a.kind as u8;
                    let result = match bt {
                        0 => if k <= 0 { 2 } else if k < 2 { 0 } else { 1 },
                        1 => if k <= 1 { 2 } else if k < 3 { 0 } else { 1 },
                        2 => if k <= 2 { 2 } else { 0 },
                        _ => 2,
                    };
                    match result {
                        2 => {
                            a.dead = true;
                            // 0x493c43 (cProductionPet::bearDestroy): 0x4120a0
                            // cMoveSizeRotateEffect(game, animal, &pos).
                            self.spin_fx.push(SpinFx::new(SpinTarget::Pet(a.kind), a.pos));
                            self.fx_spawned += 1;
                            self.pets_lost = true;
                            self.shake = 1.0;
                        }
                        1 => scared.push((bid, btype, bp)),
                        _ => {}
                    }
                }
            }
        }
        if !eaten_cats.is_empty() {
            self.cat_claims.retain(|(id, _, _)| !eaten_cats.contains(id));
        }
        eaten_products.sort_unstable();
        eaten_products.dedup();
        if !eaten_products.is_empty() {
            // 0x401ca8: cBearDestroying::bearDestroy increments game+0x658.
            self.bear_destroyed_any = true;
        }
        for &pi in eaten_products.iter().rev() {
            self.products.remove(pi);
        }
        for (id, btype, bp) in scared {
            if let Some(pos) = self.bears.iter().position(|b| b.id == id) {
                self.bears.remove(pos);
                // cBear::process case 1: startRunningBearEffect(btype, pos),
                // then play ScareFleeSound [bear+0x424].
                self.fleeing.push(bears::Escape::new(btype, bp, 0., &occupied));
                self.sfx.push(Sfx::BearScared(btype));
            }
        }
        self.animals.retain(|a| !a.dead);

        // Airplane trip (0x4e2aa0): timer 0..HorsePeriod, first half outbound
        // along Minimap FarmPos -> MarketPos (630 -> 775, y=14), second half
        // returns MarketPos -> FarmPos; cargo drops only at full HorsePeriod.
        if self.avia_flight > 0 {
            let period = self.plane_horse_period();
            let speed = (PLANE_MARKET.x - PLANE_FARM.x) / (period * 0.5);
            if self.avia_flight == 1 {
                self.avia_x += speed * dt;
                if self.avia_x >= PLANE_MARKET.x {
                    self.avia_x = PLANE_MARKET.x;
                    self.avia_flight = 2;
                }
            } else {
                self.avia_x -= speed * dt;
                if self.avia_x <= PLANE_FARM.x {
                    self.avia_x = PLANE_FARM.x;
                    self.avia_flight = 0;
                    self.avia_currency = 0;
                    let lvl = if self.endless { self.star_tools[3] } else { self.plane_level } as usize;
                    self.spawn_import_cargo(lvl);
                }
            }
        }
        for c in &mut self.falling_cargo { c.t += dt / c.dur.max(0.01); }
        let landed: Vec<FallingCargo> = self.falling_cargo.iter().filter(|c| c.t >= 1.0)
            .map(|c| FallingCargo { prod: c.prod, x: c.x, y: c.y, target_y: c.target_y, t: 1.0, dur: c.dur }).collect();
        self.falling_cargo.retain(|c| c.t < 1.0);
        // cGame+0x664 counts every midair catch; landing does not reset it.
        for c in landed {
            self.products.push(Product { prod: c.prod, pos: vec2(c.x, c.target_y), age: 0.0,
                flying: None, from: vec2(c.x, c.target_y), dest: Dest::Depot });
        }

        // Only products lying on the field age.
        let cap = self.depot_capacity(profile) as f32;
        let mut used = self.depot_used();
        let mut arrivals_depot: Vec<Prod> = Vec::new();
        for pi in 0..self.products.len() {
            if let Some(f) = self.products[pi].flying {
                let nf = f + dt * 2.4;
                self.products[pi].flying = Some(nf);
                if nf >= 1.0 {
                    let size = self.products[pi].prod.depot_size();
                    if used + size <= cap {
                        used += size;
                        arrivals_depot.push(self.products[pi].prod);
                    } else {
                        self.products[pi].flying = None;
                    }
                }
            } else {
                self.products[pi].age += dt;
            }
        }
        for &pr in &arrivals_depot {
            *self.depot.entry(pr).or_insert(0) += 1;
            *self.dispatched.entry(pr).or_insert(0) += 1;
            profile.products_dispatched += 1;
        }
        // cCagedBear::process: a caged bear lying on the field uses
        // OwnProductLifespan (10 s); warning starts at lifespan - 3.33 s.
        // At expiry it breaks free from its field position and runs away.
        // Harvesting removes the field object and adds it directly to cDepot;
        // there is no escape timer inside the warehouse.
        let occupied = self.occupied_slots();
        let mut cage_breaks: Vec<(Vec2, u8, f32)> = Vec::new();
        let mut cage_warn_now: Vec<(Vec2, u8)> = Vec::new();
        for p in &self.products {
            if p.flying.is_some() { continue; }
            if let Prod::CagedBear(n) = p.prod {
                let life = p.prod.field_times().0;
                if p.age >= life {
                    cage_breaks.push((p.pos, n.saturating_sub(1), p.age - life));
                } else if p.warning_visible() && !self.cage_warned.contains(&(p.pos, n)) {
                    // 0x48ccdf: play looped BrokeCageSound once the warning
                    // window begins (lifespan - warning 3.33 s).
                    cage_warn_now.push((p.pos, n));
                }
            }
        }
        self.cage_warned.retain(|key| self.products.iter().any(|p| p.flying.is_none()
            && matches!(p.prod, Prod::CagedBear(n) if n == key.1 && p.pos == key.0)));
        for key in cage_warn_now {
            self.cage_warned.push(key);
            self.sfx.push(Sfx::CageWarning(key.0, key.1));
        }
        for (pos, bt, excess) in cage_breaks {
            self.fleeing.push(bears::Escape::new(bt, pos, excess, &occupied));
            self.debris.push(bears::Debris::new(profile.upgrades[2], bt, pos, excess));
            self.sfx.push(Sfx::CageEscape);
            self.say("The caged bear broke free!");
        }
        self.products.retain(|p| {
            if p.flying.map_or(false, |f| f >= 1.0) { return false; }
            p.age < p.prod.field_times().0
        });

        self.fleeing.retain(bears::Escape::visible);
        self.debris.retain(bears::Debris::visible);
        for fx in &mut self.spin_fx { fx.t += dt; }
        self.spin_fx.retain(|fx| fx.t <= fx.total);

        // Car trip: 0x4eb8c0 iterates the trip items; first half of HorsePeriod
        // (this+0x274) is the outbound path (this+0x240/0x244 -> this+0x248/
        // 0x24c), at period*0.5 the item switches to the return path
        // (this+0x258/0x25c -> this+0x250/0x254), and only when timer [item+
        // 0x234] reaches the full HorsePeriod is [item+0x230] added to money.
        if matches!(self.car_state, CarState::Away | CarState::Returning) {
            self.car_timer = (self.car_timer - dt).max(0.);
            if self.car_state == CarState::Away && self.car_timer <= self.car_period * 0.5 {
                self.car_state = CarState::Returning;
            }
            if self.car_timer <= 0.0 {
                self.car_state = CarState::Parked;
                if self.car_pending > 0 {
                    self.money += self.car_pending;
                    self.money_earned += self.car_pending;
                    self.earned_coins += self.car_pending;
                    profile.money_earned_total += self.car_pending;
                    self.say(format!("Truck sold goods: +${}", self.car_pending));
                    self.car_pending = 0;
                }
            }
        }

        if self.goals_met() && self.stage == GameStage::Playing {
            if self.car_state == CarState::Away && self.car_pending > 0 {
                self.money += self.car_pending;
                self.money_earned += self.car_pending;
                self.earned_coins += self.car_pending;
                profile.money_earned_total += self.car_pending;
                self.car_pending = 0;
                self.car_state = CarState::Parked;
                self.car_timer = 0.;
            }
            self.finish_level(profile);
        }
    }

    fn occupied_slots(&self) -> [bool; 6] {
        let mut out = [false; 6];
        for h in &self.houses { if h.spot < 6 { out[h.spot] = true; } }
        out
    }

    // cProduction::harvest(): counts field products collected in career only.
    fn mark_harvest(&mut self) {
        if !self.endless { self.products_harvested += 1; }
    }

    // Mirrors showWin() from the web client: credit the bonus once on entry.
    fn finish_level(&mut self, profile: &mut Profile) {
        if self.results_credited { return; }
        self.results_credited = true;
        self.results_t = 0.0;
        self.stage = GameStage::Trophy;
        let (bonus, medal, _) = self.stars_earned();
        profile.stars += bonus;
        profile.stars_earned_total += bonus;
        match medal {
            "GOLD" => profile.gold_count += 1,
            "SILVER" => profile.silver_count += 1,
            _ => {}
        }
        if !self.endless {
            profile.completed[self.level] = true;
            profile.endless_unlocked = true;
            profile.no_pets_lost[self.level] = !self.pets_lost;
            // cGame::preFinishLevel() stat counters: these count completions,
            // including replays, not distinct levels.
            // 0x431c20: stat 0x6f0a78 (award 6) increments only when
            // game+0x658 == 0. game+0x658 is incremented both by pet death
            // (0x494d56) and by cBearDestroying::bearDestroy (0x401ca8), so a
            // bear eating even a field product disqualifies this counter.
            if !self.pets_lost && !self.bear_destroyed_any { profile.no_death_levels += 1; }
            if self.bears_spawned > 0 && self.without_click && self.without_bear_click {
                profile.no_click_bear_levels += 1;
            }
            // 0x431bd2..0x431bf5: game+0x656==0, game+0x65c>0 and
            // game+0x660==game+0x65c. game+0x65c is incremented ONLY by
            // cBear::onDogScareFinish branch 3 (Dog3 catchBear, 0x4867c9);
            // Dog1/Dog2 fleeing does not count for award 9.
            if self.without_bear_click && self.bears_dog_caught > 0
                && self.bears_dog_caught == self.bears_spawned
            {
                profile.dog_catch_bear_levels += 1;
            }
            if self.level + 1 > 5 && !self.used_hint { profile.no_hint_levels += 1; }
            let bt = profile.best[self.level];
            // Any first completion sets a best time; replays require a strict improvement.
            self.new_record = bt.map_or(true, |best| self.time < best);
            if self.new_record { profile.best[self.level] = Some(self.time); }
            profile.products_harvested += self.products_harvested;
            self.products_harvested = 0;
            profile.banked_money += self.money;
            profile.destroyed_houses += self.destroyed_houses_level;
            self.destroyed_houses_level = 0;
        }
        // Award rules are NOT evaluated here: 0x412930 blocks checks while
        // cLevelResultsPanel is visible and its sequence flag (+0x1de) is 0;
        // the flag becomes 1 at 0x4b0b82 when the results sequence finishes,
        // and then cAwardManager evaluates the next rule in the game loop.
    }

    // ProductionPet.findEat(): nearest grass tuft that still has Value > 0.
    fn nearest_grass(&self, pos: Vec2) -> Option<(usize, Vec2)> {
        self.grass_tufts.iter().enumerate()
            .filter(|(_, g)| g.value > 0.0)
            .min_by(|(_, x), (_, y)| x.pos.distance_squared(pos).partial_cmp(&y.pos.distance_squared(pos)).unwrap_or(std::cmp::Ordering::Equal))
            .map(|(i, g)| (i, g.pos))
    }
    // 0x425420 addGrass: splash at the click point, then 5x5 grid cells
    // around the click cell (radius floor(a/24)=2 cols, floor(b/16)=2 rows).
    // Each cell gets/raises Grass.Value = 30 * weight and starts flowering.
    fn spawn_grass(&mut self, at: Vec2) {
        if self.grass_tufts.len() >= 600 { return; }
        self.water_splash.push(WaterSplash { pos: at, frame: 0.0 });
        let (cc, cr) = grass_grid_cell(at);
        let r_cols = (GRASS_A / 24.0).floor() as i32;
        let r_rows = (GRASS_B / 16.0).floor() as i32;
        let row0 = (cr - r_rows).max(0);
        let row1 = (cr + r_rows).min(GRASS_ROWS - 1);
        let col0 = (cc - r_cols).max(0);
        let col1 = (cc + r_cols).min(GRASS_COLS - 1);
        for row in row0..=row1 {
            for col in col0..=col1 {
                let center = grass_cell_center(col, row);
                let w = grass_weight(at, center);
                if w <= 0.0 { continue; }
                let new_value = GRASS_MAX * w;
                if let Some(g) = self.grass_tufts.iter_mut()
                    .find(|g| (g.pos - center).length_squared() < 0.01) {
                    if g.value <= new_value { g.value = new_value; g.growing = true; }
                } else {
                    self.grass_tufts.push(GrassTuft { pos: center, value: new_value, show: 0.0, growing: true });
                }
            }
        }
    }
    // Watering a field click: addGrass() consumes DeltaWater; at 0 water or
    // while reloading nothing grows (hint arrow -> "Not enough water").
    // Returns 0 = nothing, 1 = watered, 2 = no water.
    fn add_grass(&mut self, profile: &Profile, at: Vec2) -> u8 {
        if self.well_level(profile) >= 3 { return 0; } // Up3: auto-fill only
        if self.water_reloading { return 0; }
        if self.water <= 0.0 { return 2; }
        let (delta, _, _) = self.well_params(profile);
        self.spawn_grass(at);
        // cGame::process 0x42ba01..0x42ba1d calls setWater(water - DeltaWater);
        // 0x40fba0 only clamps from above, so water may go negative (Up1).
        self.water -= delta;
        if self.level == 0 && self.tip_step == 0 { self.tip_step = 1; }
        1
    }
    // 0x43b4a0 + clamp 0x42b7b3..0x42b84f: rejection-sample a point in the
    // MovingZone OutsideRect "175 185 615 445" until it is inside the cut-corner
    // octagon (0x43ac30: CutTopLeft 240 230, CutTopRight 550 230,
    // CutBottomRight 550 380, CutBottomLeft 220 380), then inset by Grass@a/b
    // margins 50/35: x in [225, 565], y in [220, 410].
    fn random_grass_point(&self) -> Vec2 {
        let p = random_moving_zone_point();
        vec2(p.x.clamp(225.0, 565.0), p.y.clamp(220.0, 410.0))
    }
    fn stars_earned(&self) -> (i32, &'static str, i32) {
        let d = self.def();
        if self.endless { return (0, "ENDLESS", 0); }
        // cGame::preFinishLevel (0x431a31): x87 fcomp requires time strictly
        // below the gold/silver threshold; equality gives the lower medal.
        if self.time < d.gold { (d.prize + d.gold_prize, "GOLD", d.gold_prize) }
        else if self.time < d.silver { (d.prize + d.silver_prize, "SILVER", d.silver_prize) }
        else { (d.prize, "BRONZE", 0) }
    }
}

mod bears;

// ------------------------------------------------------------------ screens
#[derive(PartialEq, Clone, Copy, Debug)]
enum Screen {
    Menu,
    Map,
    Shop,
    Options,
    Awards,
    Game,
}
const INITIAL_SCREEN: Screen = Screen::Menu;
#[derive(PartialEq, Clone, Copy)]
enum OptionsFrom { Menu, Pause }
mod front;
const SHOP_X:f32=85.;
const MENU_X:f32=735.;
use front::*;
include!("route.rs");
fn map_marker_pos(i: usize) -> Vec2 {
    vec2(ROUTE[i].0, ROUTE[i].1)
}
// award button positions/sizes from Awards/Awards.xml (19 awards)
const AWARD_POS: [(f32, f32, f32); 19] = [
    (253.0, 483.0, 188.0), (555.0, 483.0, 192.0), (408.0, 279.0, 256.0), (70.0, 102.0, 162.0),
    (704.0, 101.0, 184.0), (395.0, 458.0, 142.0), (75.0, 477.0, 190.0), (700.0, 485.0, 202.0),
    (569.0, 312.0, 182.0), (89.0, 279.0, 196.0), (736.0, 288.0, 192.0), (178.0, 415.0, 176.0),
    (195.0, 92.0, 176.0), (509.0, 147.0, 188.0), (608.0, 76.0, 142.0), (188.0, 256.0, 162.0),
    (656.0, 255.0, 230.0), (270.0, 285.0, 216.0), (338.0, 138.0, 190.0),
];
fn award_unlocked(i: usize, p: &Profile) -> bool {
    p.awards[i] || legacy_award_unlocked(i, p)
}

// Award indices and thresholds: see docs/awards.md for interpretation.
// cDepot+0x314 is a 25-entry count array indexed by eProductionType
// (21 products + 4 caged bears).
fn all_products_in_depot(g: &Game) -> bool {
    use Prod::*;
    const PLAIN: [Prod; 21] = [
        Egg, DriedEggs, Cake, FlouryCake, Meat, Sirloin, Bacon, Packet, Milk,
        SourCream, Butter, Cheese, Plume, Fan, PlumedHat, CarnivalDress,
        Flour, MeatPack, CheeseFerment, Hat, Textile,
    ];
    PLAIN.iter().all(|p| g.depot.get(p).copied().unwrap_or(0) > 0)
        && (1..=4).all(|n| g.depot.get(&CagedBear(n)).copied().unwrap_or(0) > 0)
}

// cToMarket::isFullAssortment(): the farm must still hold an unsold animal
// of each sellable kind (the 4 cPet types; dog/cat are cServicePet).
fn market_animals_present(g: &Game) -> bool {
    [Kind::Chicken, Kind::Pig, Kind::Cow, Kind::Ostrich].iter()
        .all(|k| g.animals.iter().any(|a| a.kind == *k && a.alive()))
}

// cAwardManager::process 0x51d6f0..0x51d833: rules are checked from index 0
// upward and the manager stops at the FIRST newly satisfied rule, showing its
// popup; while a popup/blocking window is open (0x412930) it evaluates none.
// Other rules become eligible on later calls after the popup is closed.
fn check_awards(g: &Game, p: &mut Profile) -> Option<usize> {
    let mut found = None;
    macro_rules! award {
        ($i:expr, $cond:expr) => {
            if found.is_none() && $cond && !p.awards[$i] {
                p.awards[$i] = true;
                found = Some($i);
            }
        };
    }
    let total = LEVELS90.len();
    let done = p.completed.iter().filter(|c| **c).count();
    let golds = (0..total).filter(|&i| p.best[i].map_or(false, |t| t < LEVELS90[i].gold)).count();
    let other_awards = (0..19).filter(|&i| i != 2 && p.awards[i]).count();
    let all_upgrades = p.upgrades.iter().all(|u| *u == 3) && p.house_upgrades.iter().all(|u| *u == 5);
    award!(0, done == total);
    award!(1, golds == total);
    award!(2, other_awards == 18);
    award!(3, p.gags.iter().all(|v| *v));
    award!(4, !g.endless && all_upgrades);
    award!(5, !g.endless && g.time > 1800.0);
    award!(6, p.no_death_levels >= 10);
    // 0x51b970: ruleDepotFullAssortment. isFullAssortment() requires the
    // ToMarket screen visible/enabled, all 25 cDepot counts non-zero and at
    // least one unsold farm animal of each of the four marketable kinds.
    award!(7, !g.endless && g.car_state == CarState::Panel
        && all_products_in_depot(g) && market_animals_present(g));
    award!(8, p.no_click_bear_levels >= 1);
    award!(9, p.dog_catch_bear_levels >= 1);
    award!(10, p.no_hint_levels >= 1);
    award!(11, p.banked_money >= 1_000_000);
    award!(12, g.endless && g.star_buttons_hidden());
    award!(13, g.endless && g.endless_time >= 3600.0);
    award!(14, g.endless && g.endless_time >= 1800.0);
    award!(15, g.new_record);
    award!(16, !g.endless && p.products_harvested + g.products_harvested >= 300);
    award!(17, !g.endless && g.air_catches >= 7);
    award!(18, !g.endless && p.destroyed_houses >= 2);
    found
}

fn legacy_award_unlocked(i: usize, p: &Profile) -> bool {
    let done = p.completed.iter().filter(|c| **c).count() as i32;
    match i {
        0 => done >= 1,
        1 => done >= 10,
        2 => done >= 90,
        3 => p.gold_count >= 1,
        4 => p.bears_caged >= 1,
        5 => p.products_dispatched >= 300,
        6 => p.bears_caged >= 10,
        7 => done >= 25,
        8 => p.gold_count >= 1,
        9 => p.silver_count >= 1,
        10 => p.houses_built >= 1,
        11 => p.banked_money >= 1_000_000,
        12 => done >= 20,
        13 => p.playtime_sec >= 3600.0,
        14 => p.playtime_sec >= 1800.0,
        15 | 17 => false,
        16 => p.products_harvested >= 300,
        18 => p.destroyed_houses >= 2,
        _ => done >= 45,
    }
}

fn local_start(profile: &Profile) -> Screen {
    if profile.seen_map_tip || profile.completed.iter().any(|&done| done) {
        Screen::Map
    } else {
        Screen::Game
    }
}

fn enter_career(profile: &Profile, game: &mut Option<Game>) -> Screen {
    let screen = local_start(profile);
    if screen == Screen::Game {
        *game = Some(Game::new(0, false, profile));
    }
    screen
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Farm Frenzy 2 (Rust remake)".to_string(),
        window_width: 1920,
        window_height: 1080,
        window_resizable: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let assets = load_assets().await;
    if std::env::args().any(|arg| arg=="--check-audio") {
        sound::check(&assets).await;
        return;
    }
    if std::env::args().any(|arg| arg == "--capture-fall") {
        let mut p = Profile::new();
        let mut g = Game::new(0, false, &p);
        g.stage = GameStage::Playing;
        g.animals.clear();
        for bt in 0..4 {
            g.add_bear(bt, 0.);
            let b = g.bears.last_mut().unwrap();
            b.fall_delay = 0.;
            b.arrival_age = 0.;
            b.pos += vec2(175. + 150.*bt as f32, 380.) - b.shadow_pos();
        }
        let view = View::new(assets.font.clone(), assets.bold.clone());
        for (i,dt) in [0.,0.20,0.12,0.16].into_iter().enumerate() {
            g.update(dt, &mut p);
            draw_game(&view, &assets, &g, &p, vec2(-1.,-1.), g.time);
            get_screen_data().export_png(&format!("docs/fall-{i}.png"));
            next_frame().await;
        }
        return;
    }
    if std::env::args().any(|arg| arg == "--capture-helpers") {
        let mut p = Profile::new();
        let mut g = Game::new(0, false, &p);
        g.stage = GameStage::Playing;
        g.animals.clear();
        let view = View::new(assets.font.clone(), assets.bold.clone());
        for (kind, y) in [(Kind::Dog, 260.), (Kind::Cat, 370.)] {
            for (i,(dx,dy)) in [(0.,0.),(0.,-1.),(-1.,-1.),(-1.,0.),(1.,1.),(0.,1.)].into_iter().enumerate() {
                g.spawn_animal(kind, true);
                let a = g.animals.last_mut().unwrap();
                a.pos = vec2(150. + 100.*i as f32, y);
                a.target = Some(a.pos + vec2(dx,dy));
            }
        }
        for level in 0..4 {
            p.upgrades[5] = level;
            p.upgrades[6] = level;
            for (index,t) in [0.,0.55].into_iter().enumerate() {
                for a in &mut g.animals { a.anim = t; }
                draw_game(&view,&assets,&g,&p,vec2(-1.,-1.),t);
                get_screen_data().export_png(&format!("docs/helpers-{level}-{index}.png"));
                next_frame().await;
            }
        }
        return;
    }
    if std::env::args().any(|arg| arg == "--capture-escape") {
        let mut p = Profile::new();
        let mut g = Game::new(0, false, &p);
        g.stage = GameStage::Playing;
        g.animals.clear();
        g.spawn_bear(0);
        g.bears[0].pos = vec2(460., 310.);
        for _ in 0..10 { g.cage_click(0, &mut p); }
        if let Some(pr) = g.products.first_mut() { pr.age = 9.75; }
        g.shake = 0.;
        let mut view = View::new(assets.font.clone(), assets.bold.clone());
        view.scale = (screen_width()/900.).min(screen_height()/600.);
        view.vw = screen_width()/view.scale;
        view.vh = screen_height()/view.scale;
        g.visible_width = view.vw;
        for (name, dt) in [("break",0.), ("run",0.5), ("clear",1.)] {
            if dt > 0. { g.update(dt, &mut p); }
            draw_game(&view,&assets,&g,&p,vec2(-1.,-1.),0.);
            get_screen_data().export_png(&format!("docs/escape-{name}.png"));
            next_frame().await;
        }
        return;
    }
    if std::env::args().any(|arg| arg == "--capture-market") {
        set_sfx_vol(0.);
        let profile = Profile::new();
        let mut g = Game::new(0, false, &profile);
        g.stage = GameStage::Playing;
        let view = View::new(assets.font.clone(), assets.bold.clone());
        field_click(&mut g, &profile, vec2(213.,537.), None);
        assert!(g.car_state == CarState::Panel);
        for (name, pos) in [("market-live",None),("market-stock",Some(vec2(200.,65.))),("market-pets",Some(vec2(600.,65.)))] {
            if let Some(mouse) = pos {
                g.depot.insert(Prod::Egg, 3);
                update_car_panel_input(&view,&assets,&mut g,&profile,mouse,true);
            }
            draw_game(&view,&assets,&g,&profile,vec2(-1.,-1.),0.);
            get_screen_data().export_png(&format!("docs/{name}.png"));
            next_frame().await;
        }
        return;
    }
    let capture_front = std::env::args().any(|arg| arg == "--capture-front");
    let mut profile = if capture_front { Profile::new() } else { load_profile() };
    let mut screen = INITIAL_SCREEN;
    let mut options_from = OptionsFrom::Menu;
    let mut shop_from_map = true;
    let mut game: Option<Game> = None;
    let mut fullscreen = profile.fullscreen;
    if fullscreen { miniquad::window::set_fullscreen(true); }
    let mut sound_vol = if capture_front {0.} else {volume(profile.sound_vol)};
    let mut music_vol = if capture_front {0.} else {volume(profile.music_vol)};
    let mut selected_award: Option<usize> = None;
    set_sfx_vol(sound_vol);
    let mut music = sound::Music::default();
    let mut t_global = 0.0f32;
    let mut editing_name = false;
    let mut new_award: Option<usize> = None;
    let mut award_popup_t: f32 = 0.0;
    // looped hungry sounds (ProductionPet.curSound = playSound(hungrySound, true))
    let mut pet_loops: HashMap<u64, Sound> = HashMap::new();
    let mut cage_loops: HashMap<(i32, i32, u8), Sound> = HashMap::new();
    let mut capture_ready = !capture_front;

    loop {
        if !capture_ready {
            // Font atlases upload during the first frame; redraw before export.
            capture_ready = true;
            next_frame().await;
            continue;
        }
        let mut view = View::new(assets.font.clone(), assets.bold.clone());
        if matches!(screen, Screen::Menu | Screen::Map | Screen::Options | Screen::Shop | Screen::Awards | Screen::Game) {
            view.scale = (screen_width()/900.).min(screen_height()/600.);
            view.vw = screen_width()/view.scale;
            view.vh = screen_height()/view.scale;
        }
        let mp = mouse_position();
        let mouse = view.to_virtual(vec2(mp.0, mp.1));
        let clicked = !capture_front && is_mouse_button_pressed(MouseButton::Left);
        if is_key_pressed(KeyCode::F11) {
            fullscreen = !fullscreen;
            miniquad::window::set_fullscreen(fullscreen);
        }
        let dt = get_frame_time().min(0.05);
        t_global += dt;
        // music: main-menu track on menu screens, game track in a level
        {
            let desired: u8 = match screen {
                Screen::Game => 2,
                _ => 1,
            };
            if !capture_front { music.update(&assets,desired,music_vol); }
        }

        match screen {
            Screen::Menu => {
                draw_menu_bg(&view, &assets, t_global);
                if clicked { editing_name = in_rect(mouse,265.,266.,270.,49.); }
                while let Some(c) = get_char_pressed() {
                    if !c.is_control() && profile.name.chars().count() < 16 {
                        editing_name = true;
                        profile.name.push(c);
                    }
                }
                if is_key_pressed(KeyCode::Backspace) { editing_name = true; profile.name.pop(); }
                if editing_name || (!profile.name.is_empty() && profile.name != "Player 1") {
                    let cursor = if editing_name && (t_global*2.) as i32%2==0 {"_"} else {""};
                    let label = format!("{}{}",profile.name,cursor);
                    let size = 20. * (245./view.text_w(&label,20.).max(1.)).min(1.);
                    view.text_c(&label,400.,290.,size,Color::new(0.35,0.18,0.04,1.));
                }
                if !capture_front && is_key_pressed(KeyCode::Enter) && !profile.name.is_empty() {
                    play(&assets.snd_click);
                    save_profile(&profile);
                    screen = enter_career(&profile, &mut game);
                }
                let panel_y = 205. * 1.875;
                if results::button(&view, &assets, 400.0, panel_y - 20. * 1.875, "Career", true, mouse, clicked) {
                    if profile.name.is_empty() { profile.name = "Player 1".to_string(); }
                    save_profile(&profile);
                    play(&assets.snd_click);
                    screen = enter_career(&profile, &mut game);
                }
                let endless_on = profile.endless_unlocked;
                if results::button(&view, &assets, 400.0, panel_y + 10. * 1.875, "Endless", endless_on, mouse, clicked) {
                    play(&assets.snd_click);
                    game = Some(Game::new(0, true, &profile));
                    if let Some(g) = &mut game { g.stage = GameStage::Intro; }
                    screen = Screen::Game;
                }
                if results::button(&view, &assets, 400.0 - 100. * 1.875, panel_y + 100. * 1.875, "Options", true, mouse, clicked) {
                    play(&assets.snd_click); options_from = OptionsFrom::Menu; screen = Screen::Options;
                }
                if results::button(&view, &assets, 400.0 + 100. * 1.875, panel_y + 100. * 1.875, "Awards", true, mouse, clicked) {
                    play(&assets.snd_click); screen = Screen::Awards;
                }
            }
            Screen::Map => {
                let over_controls = [SHOP_X,MENU_X].iter().any(|x| in_rect(mouse,x-65.,552.,130.,40.))
                    || mouse.distance(vec2(762.,512.)) < 20.;
                if let Some(i) = draw_route(&view,&assets,&profile,mouse,clicked && !over_controls,t_global) {
                    play(&assets.snd_click);
                    game = Some(Game::new(i,false,&profile));
                    screen = Screen::Game;
                }
                if !profile.seen_map_tip {
                    draw_tip(&view, "This is a level marker. Tap it\nto start a game.", vec2(400.0, 205.0), map_marker_pos(0) + vec2(0.0, -30.0), t_global);
                    if clicked { profile.seen_map_tip = true; save_profile(&profile); }
                }
                if blue_button(&view, &assets, SHOP_X, 572.0, 130.0, 40.0, "Shop", true, mouse, clicked) {
                    play(&assets.snd_click); shop_from_map = true; screen = Screen::Shop;
                }
                if blue_button(&view, &assets, MENU_X, 572.0, 130.0, 40.0, "Menu", true, mouse, clicked) {
                    play(&assets.snd_click); screen = Screen::Menu;
                }
                // fullscreen round button (right side, like the web map)
                view.circle(762.0, 512.0, 19.0, Color::new(0.2, 0.5, 0.9, 1.0));
                view.circle_lines(762.0, 512.0, 19.0, 2.0, WHITE);
                draw_fs_glyph(&view, 762.0, 512.0, 9.0);
                if clicked && mouse.distance(vec2(762.0, 512.0)) < 20.0 {
                    fullscreen = !fullscreen;
                    profile.fullscreen = fullscreen;
                    miniquad::window::set_fullscreen(fullscreen);
                    save_profile(&profile);
                }
            }
            Screen::Shop => {
                draw_shop(&view, &assets, &mut profile, mouse, clicked, t_global);
                if clicked && in_rect(mouse, shop::OK.x, shop::OK.y, shop::OK.w, shop::OK.h) {
                    play(&assets.snd_click);
                    screen = if shop_from_map { Screen::Map } else { Screen::Menu };
                }
                if !profile.seen_shop_tip && clicked && !capture_front {
                    profile.seen_shop_tip = true;
                    save_profile(&profile);
                }
            }
            Screen::Options => {
                // Web buildMenu() popup: main/option_send2 182x154 at stage
                // centre, Sound/Music labels, main/checkbox 16x16 at (40,-11)/(40,14),
                // buttons/button_6 Ok at (0,55).
                match options_from {
                    OptionsFrom::Menu => draw_menu_bg(&view, &assets, t_global),
                    OptionsFrom::Pause => {
                        if let Some(gg) = &game { draw_game(&view, &assets, gg, &profile, vec2(-100., -100.), t_global); }
                        else { view.tex(&assets.goals.field, -50., 0., 900., 600.); }
                    }
                }
                let art = &assets.results;
                let (s, _) = (1.875f32, 0.0f32);
                let pop_w = 182. * s;
                let pop_h = 154. * s;
                view.tex(&art.option_popup, 400. - pop_w / 2., 300. - pop_h / 2., pop_w, pop_h);
                let black = Color::new(0., 0., 0., 1.);
                results::web_text(&view, art.futura.as_ref(), "Sound", 400., 300. - 11. * s, 12. * s, black, None);
                results::web_text(&view, art.futura.as_ref(), "Music", 400. - s, 300. + 14. * s, 12. * s, black, None);
                for i in 0..2 {
                    let oy = if i == 0 { -11.0 } else { 14.0 };
                    let on = if i == 0 { sound_vol > 0.0 } else { music_vol > 0.0 };
                    let bx = 400. + 40. * s;
                    let by = 300. + oy * s;
                    let size = 16. * s;
                    view.frame(&art.checkbox, 1., 2., usize::from(!on), bx - size / 2., by - size / 2., size, size, WHITE);
                    if clicked && in_rect(mouse, bx - size / 2., by - size / 2., size, size) {
                        if i == 0 {
                            sound_vol = if sound_vol > 0.0 { 0.0 } else { 1.0 };
                            set_sfx_vol(sound_vol);
                        } else {
                            music_vol = if music_vol > 0.0 { 0.0 } else { 1.0 };
                        }
                        play(&assets.snd_click);
                    }
                }
                if results::button(&view, &assets, 400., 300. + 55. * s, "Ok", true, mouse, clicked) {
                    profile.sound_vol = sound_vol;
                    profile.music_vol = music_vol;
                    profile.fullscreen = fullscreen;
                    if !capture_front { save_profile(&profile); }
                    play(&assets.snd_click);
                    screen = match options_from { OptionsFrom::Menu => Screen::Menu, OptionsFrom::Pause => Screen::Game };
                }
            }
            Screen::Awards => {
                awards::draw(&view, &assets, &profile, selected_award, mouse);
                if clicked {
                    if let Some(i) = awards::hit_icon(&profile, mouse) {
                        selected_award = Some(i);
                    } else if in_rect(mouse, awards::ok_rect().x, awards::ok_rect().y, awards::ok_rect().w, awards::ok_rect().h) {
                        play(&assets.snd_click);
                        selected_award = None;
                        screen = Screen::Menu;
                    } else {
                        selected_award = None;
                    }
                }
            }
            Screen::Game => {
                if let Some(g) = &mut game {
                    let mut next_screen: Option<Screen> = None;
                    let mut next_options = false;
                    update_game_input(&view, &assets, g, &mut profile, mouse, clicked, &mut fullscreen, &mut next_screen, &mut next_options);
                    if next_options { options_from = OptionsFrom::Pause; screen = Screen::Options; }
                    if let Some(s) = next_screen { screen = s; }
                    // New award popup (showAward) sits above the results screen.
                    if new_award.is_some() {
                        if clicked {
                            let r = awards::popup_ok_rect();
                            if in_rect(mouse, r.x, r.y, r.w, r.h) {
                                play(&assets.snd_click);
                                new_award = None;
                                // Popup closed: allow the next rule to be checked.
                                if let Some(gg) = &mut game { gg.new_award = None; }
                            }
                        }
                    } else if g.stage == GameStage::Trophy && clicked
                        // web showWin() Ok button: returns straight to the map.
                        && in_rect(mouse, results::OK.x, results::OK.y, results::OK.w, results::OK.h)
                    {
                        play(&assets.snd_click);
                        screen = Screen::Map;
                        game = None;
                    }
                    if screen == Screen::Game {
                        if let Some(gg) = &mut game {
                            let was_stage = gg.stage;
                            let was_t = gg.results_t;
                            let returning = gg.car_state == CarState::Returning;
                            gg.visible_width = view.vw;
                            gg.update(dt, &mut profile);
                            // sounds queued by update(): pet hunger (looped) / death, auto-watering
                            for s in gg.sfx.drain(..) {
                                match s {
                                    Sfx::PetHungry(id, k) => {
                                        if !capture_front && !pet_loops.contains_key(&id) {
                                            if let Some(h) = assets.snd_hungry.get(&k).and_then(|snd| play_loop(snd)) {
                                                pet_loops.insert(id, h);
                                            }
                                        }
                                    }
                                    Sfx::PetDie(k) => { if let Some(snd) = assets.snd_die.get(&k) { play(snd); } }
                                    Sfx::AutoWater => play(&assets.snd_water),
                                    // cCagedBear::process 0x48ccdf: BrokeCageSound
                                    // (cage_breaking.wav, loaded to +0x2f8) while
                                    // warning; 0x48cdb0 at expiry: RunningBearSound
                                    // (cage_broke_bear_flee.wav) only.
                                    Sfx::CageWarning(pos, n) => {
                                        let key = (pos.x.round() as i32, pos.y.round() as i32, n);
                                        if !capture_front && !cage_loops.contains_key(&key) {
                                            if let Some(h) = play_loop(&assets.snd_break) {
                                                cage_loops.insert(key, h);
                                            }
                                        }
                                    }
                                    Sfx::CageEscape => play(&assets.snd_escape),
                                    Sfx::BearScared(bt) => play(&assets.snd_scared[bt.min(1) as usize]),
                                    // 0x486e90..0x486f28 (bear landing/bounce task
                                    // finish, kind+0x3d0 == 6 Bear): plays
                                    // game+0x5cc = Game.xml BearBoomSound.
                                    Sfx::BearLanding => play(&assets.snd_bear_land),
                                }
                            }
                            // stop the looped hungry sound once the pet eats, dies
                            // (eatGrass / changeState(10): curSound.stop()) or leaves
                            if !pet_loops.is_empty() {
                                pet_loops.retain(|id, h| {
                                    let still = gg.animals.iter().any(|a| a.id == *id && a.action == PetAction::FindEat);
                                    if !still { stop_sound(h); }
                                    still
                                });
                            }
                            // 0x48ccdf: BrokeCageSound loops through the warning
                            // window and stops when the cage is harvested or breaks.
                            if !cage_loops.is_empty() {
                                cage_loops.retain(|key, h| {
                                    let still = gg.products.iter().any(|p| p.flying.is_none()
                                        && p.warning_visible()
                                        && matches!(p.prod, Prod::CagedBear(n) if n == key.2
                                            && p.pos.x.round() as i32 == key.0
                                            && p.pos.y.round() as i32 == key.1));
                                    if !still { stop_sound(h); }
                                    still
                                });
                            }
                            if was_stage != GameStage::Trophy && gg.stage == GameStage::Trophy {
                                play(&assets.snd_fanfare);
                                if !capture_front { save_profile(&profile); }
                            }
                            // Keep gg.new_award set while the popup is open: it
                            // blocks further award checks until Ok is clicked.
                            if new_award.is_none() {
                                if let Some(a) = gg.new_award {
                                    new_award = Some(a);
                                    award_popup_t = 0.0;
                                }
                            }
                            let dur = results::COUNT_SECS;
                            if gg.stage == GameStage::Trophy && was_t < dur && gg.results_t >= dur
                                && matches!(gg.stars_earned().1, "GOLD" | "SILVER")
                            {
                                play(&assets.snd_medal);
                            }
                            if returning && gg.car_state == CarState::Parked { play(&assets.snd_return); }
                        }
                    }
                    if let Some(gg) = &game {
                        draw_game(&view, &assets, gg, &profile, mouse, t_global);
                    }
                    if let Some(i) = new_award {
                        award_popup_t += dt;
                        awards::draw_popup(&view, &assets, i, award_popup_t, mouse);
                    }
                } else {
                    screen = Screen::Menu;
                }
            }
        }
        if capture_front {
            match screen {
                Screen::Menu => {
                    get_screen_data().export_png("docs/menu-live.png");
                    profile.name = "Player 1".into();
                    screen = Screen::Map;
                }
                Screen::Map if !profile.seen_map_tip => {
                    get_screen_data().export_png("docs/map-live.png");
                    profile.seen_map_tip = true;
                    profile.completed[..12].fill(true);
                }
                Screen::Options => {
                    get_screen_data().export_png("docs/options-live.png");
                    profile.stars = 1200;
                    profile.upgrades = [1, 0, 0, 0, 0, 0, 0];
                    profile.house_upgrades[0] = 1;
                    profile.seen_shop_tip = true;
                    screen = Screen::Shop;
                    continue;
                }
                Screen::Shop => {
                    get_screen_data().export_png("docs/shop-live.png");
                    profile.completed[..12].fill(true);
                    profile.gold_count = 7;
                    profile.silver_count = 1;
                    profile.bears_caged = 10;
                    profile.products_dispatched = 300;
                    profile.products_harvested = 300;
                    profile.houses_built = 1;
                    profile.money_earned_total = 1_000_000;
                    profile.banked_money = 1_000_000;
                    profile.playtime_sec = 3600.0;
                    profile.stars_earned_total = 500;
                    screen = Screen::Awards;
                    continue;
                }
                Screen::Awards => {
                    get_screen_data().export_png("docs/awards-live.png");
                    return;
                }
                _ => {
                    get_screen_data().export_png("docs/map12-live.png");
                    next_frame().await;
                    let mut fresh = Profile::new();
                    for (i, path) in [(0,"docs/goals-live.png"),(12,"docs/goals13-live.png")] {
                        let mut intro = Game::new(i,false,&fresh);
                        draw_game(&view,&assets,&intro,&fresh,vec2(-1.,-1.),0.);
                        get_screen_data().export_png(path);
                        let center = view.to_virtual(vec2(screen_width()/2.,screen_height()/2.+167.*view.scale));
                        let mut next = None;
                        let mut options = false;
                        update_game_input(&view,&assets,&mut intro,&mut fresh,center,true,&mut fullscreen,&mut next,&mut options);
                        assert!(intro.stage == GameStage::Playing);
                        println!("Level {}: Goals -> Playing at web (450,467)",i+1);
                        next_frame().await;
                        if i==12 {
                            for _ in 0..75 { intro.update(1./60.,&mut fresh); }
                        }
                        draw_game(&view,&assets,&intro,&fresh,vec2(-100.,-100.),0.);
                        get_screen_data().export_png(if i==0 {"docs/play-live.png"} else {"docs/play13-live.png"});
                        if i==0 {
                            let count = intro.animals.len();
                            for x in [-22.,90.] {
                                let y = if x<0. {32.} else {561.};
                                update_game_input(&view,&assets,&mut intro,&mut fresh,vec2(x,y),true,&mut fullscreen,&mut next,&mut options);
                            }
                            assert_eq!(intro.animals.len(),count+1,"chicken at web x=28");
                            assert!(intro.paused_menu,"pause at web x=140");
                            println!("Playing: chicken purchase and pause OK");
                        }
                        next_frame().await;
                    }
                    // Level results from the web showWin() flow, test data in memory only.
                    let mut rp = Profile::new();
                    rp.money_earned_total = 1000;
                    rp.stars = 70;
                    let mut rg = Game::new(0, false, &rp);
                    rg.stage = GameStage::Playing;
                    rg.time = 30.;
                    rg.earned_coins = 500;
                    rg.finish_level(&mut rp);
                    for (rt, path) in [(0.8, "docs/resultsmid-live.png"), (3.0, "docs/results-live.png")] {
                        rg.results_t = rt;
                        draw_game(&view, &assets, &rg, &rp, vec2(-100., -100.), 0.);
                        get_screen_data().export_png(path);
                        next_frame().await;
                    }
                    draw_game(&view, &assets, &rg, &rp, vec2(-100., -100.), 0.);
                    awards::draw_popup(&view, &assets, 0, 3.0, vec2(-1., -1.));
                    get_screen_data().export_png("docs/newaward-live.png");
                    next_frame().await;
                    let mut ag = Game::new(12, false, &fresh);
                    ag.stage = GameStage::Playing;
                    ag.money = 500;
                    ag.plane_panel = true;
                    ag.avia_boxes = vec![AviaBox { prod: Prod::Flour, num: 3 }];
                    draw_game(&view, &assets, &ag, &fresh, vec2(-100., -100.), 0.);
                    get_screen_data().export_png("docs/avia-live.png");
                    next_frame().await;
                    let pe = Profile::new();
                    let mut eg = Game::new(0, true, &pe);
                    eg.stage = GameStage::Playing;
                    eg.money = 500;
                    eg.endless_stars = 40;
                    let mut pq = pe.clone();
                    for _ in 0..30 { eg.update(0.05, &mut pq); }
                    draw_game(&view, &assets, &eg, &pe, vec2(-100., -100.), 0.);
                    get_screen_data().export_png("docs/endless-live.png");
                    next_frame().await;
                    // Watering (Well.xml Up0: 2 clicks x DeltaWater 20 -> water 60):
                    // grass tufts from addGrass() and the water drops splash.
                    let pg = Profile::new();
                    let mut wg = Game::new(0, false, &pg);
                    wg.stage = GameStage::Playing;
                    let mut pq2 = pg.clone();
                    assert_eq!(wg.add_grass(&pg, vec2(450.0, 340.0)), 1);
                    assert_eq!(wg.add_grass(&pg, vec2(330.0, 400.0)), 1);
                    assert_eq!(wg.water, 60.0);
                    for _ in 0..9 { wg.update(1.0 / 60.0, &mut pq2); }
                    assert!(!wg.grass_tufts.is_empty() && !wg.water_splash.is_empty());
                    draw_game(&view, &assets, &wg, &pg, vec2(-100., -100.), 0.);
                    get_screen_data().export_png("docs/grass-live.png");
                    next_frame().await;
                    sound_vol = 0.65;
                    music_vol = 0.8;
                    screen = Screen::Options;
                    continue;
                }
            }
        }
        next_frame().await;
    }
}

// ------------------------------------------------------------------ helpers
fn in_rect(p: Vec2, x: f32, y: f32, w: f32, h: f32) -> bool {
    p.x >= x && p.x < x + w && p.y >= y && p.y < y + h
}
// Game.xml MovingZone: OutsideRect="175 185 615 445" with cut corners
// CutTopLeft="240 230", CutTopRight="550 230", CutBottomRight="550 380",
// CutBottomLeft="220 380" (0x43ac30 point test, convex octagon).
const MOVING_ZONE_V: [(f32, f32); 8] = [
    (175.0, 230.0), (240.0, 185.0), (550.0, 185.0), (615.0, 230.0),
    (615.0, 380.0), (550.0, 445.0), (220.0, 445.0), (175.0, 380.0),
];
fn in_moving_zone(p: Vec2) -> bool {
    (0..8).all(|i| {
        let (ax, ay) = MOVING_ZONE_V[i];
        let (bx, by) = MOVING_ZONE_V[(i + 1) % 8];
        (bx - ax) * (p.y - ay) - (by - ay) * (p.x - ax) >= 0.0
    })
}
// 0x43b4a0: rejection sampling inside the MovingZone octagon (no Grass a/b
// inset). Used by airplane cargo drops and random grass/water points.
fn random_moving_zone_point() -> Vec2 {
    loop {
        let x = rand::gen_range(175.0f32, 615.0);
        let y = rand::gen_range(185.0f32, 445.0);
        if in_moving_zone(vec2(x, y)) { return vec2(x, y); }
    }
}
// 0x43ada0: clamps a point into OutsideRect "175 185 615 445" and the four
// cut-corner half-planes of MovingZone.
fn clamp_moving_zone(mut p: Vec2) -> Vec2 {
    p.x = p.x.clamp(175.0, 615.0);
    p.y = p.y.clamp(185.0, 445.0);
    // Project violated half-planes slightly inside (1e-2) so float rounding
    // can never leave the point outside; repeat for adjacent cut edges.
    for _ in 0..8 {
        for i in 0..8 {
            let (ax, ay) = MOVING_ZONE_V[i];
            let (bx, by) = MOVING_ZONE_V[(i + 1) % 8];
            let (dx, dy) = (bx - ax, by - ay);
            let (nx, ny) = (-dy, dx);
            let len2 = dx * dx + dy * dy;
            let cross = nx * (p.x - ax) + ny * (p.y - ay);
            if cross < 1e-2 {
                let k = (1e-2 - cross) / len2;
                p.x += nx * k;
                p.y += ny * k;
            }
        }
    }
    p
}
// 0x40f4b0: click point -> brick grid cell (rows 16 px, cols 24 px, odd rows
// shifted +12 px) relative to MovingZone OutsideRect origin (175,185).
fn grass_grid_cell(p: Vec2) -> (i32, i32) {
    let mut dx = p.x - 175.0;
    let dy = p.y - 185.0;
    let row = ((dy / 16.0).floor() as i32).max(0);
    if row & 1 != 0 { dx -= 12.0; }
    let col = ((dx / 24.0).floor() as i32).max(0);
    (col.min(GRASS_COLS - 1), row.min(GRASS_ROWS - 1))
}
// 0x40f420: cell center (+12, +8; odd rows +12 more in x).
fn grass_cell_center(col: i32, row: i32) -> Vec2 {
    let shift = if row & 1 != 0 { 12.0 } else { 0.0 };
    vec2(175.0 + col as f32 * 24.0 + 12.0 + shift, 185.0 + row as f32 * 16.0 + 8.0)
}
// 0x417d50: weight = clamp(1 - sqrt((dx/a)^2 + (dy/b)^2), 0, 1).
fn grass_weight(at: Vec2, center: Vec2) -> f32 {
    let dx = (at.x - center.x) / GRASS_A;
    let dy = (at.y - center.y) / GRASS_B;
    (1.0 - (dx * dx + dy * dy).sqrt()).clamp(0.0, 1.0)
}
// Game/Products/{Flour,MeatPack,CheeseFerment,Hat,Textile}.xml HeightOffset.
fn import_height_offset(p: Prod) -> f32 {
    match p {
        Prod::Flour => 15.0, Prod::MeatPack => 9.0, Prod::CheeseFerment => 19.0,
        Prod::Hat => 7.0, Prod::Textile => 6.0, _ => 15.0,
    }
}
// UI/Car|Airplane Minimap.xml FarmPos/MarketPos (virtual 800x600 coords)
// and Game/Service/Airplane.xml Up0..Up3 ScatteringRadius.
const PLANE_FARM: Vec2 = Vec2 { x: 630.0, y: 14.0 };
const PLANE_MARKET: Vec2 = Vec2 { x: 775.0, y: 14.0 };
const CAR_FARM: Vec2 = Vec2 { x: 630.0, y: 55.0 };
const CAR_MARKET: Vec2 = Vec2 { x: 775.0, y: 55.0 };
const PLANE_SCATTER: [f32; 4] = [0.0, 100.0, 60.0, 20.0];
fn fmt_time(t: f32) -> String {
    format!("{:02}:{:02}", (t / 60.0) as i32, (t % 60.0) as i32)
}
fn draw_fs_glyph(view: &View, cx: f32, cy: f32, r: f32) {
    // four corners like the web fullscreen button
    for (dx, dy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        let x = cx + dx * r;
        let y = cy + dy * r;
        view.line(vec2(x, y), vec2(x - dx * r * 0.5, y), 2.0, WHITE);
        view.line(vec2(x, y), vec2(x, y - dy * r * 0.5), 2.0, WHITE);
    }
}
fn draw_parchment(view: &View, _assets: &Assets, cx: f32, cy: f32, w: f32, h: f32) {
    // plain parchment panel (the packed panel texture has a white name slot
    // that only fits the main menu, so other panels draw their own)
    let (x, y) = (cx - w / 2.0, cy - h / 2.0);
    view.rect(x, y, w, h, Color::new(0.93, 0.79, 0.52, 1.0));
    view.rect_lines(x, y, w, h, 3.0, Color::new(0.75, 0.58, 0.3, 1.0));
    view.rect_lines(x + 10.0, y + 16.0, w - 20.0, h - 32.0, 1.5, Color::new(0.8, 0.65, 0.38, 0.8));
    // rolled scroll edges top and bottom, like the web panels
    for ey in [y, y + h - 13.0] {
        view.rect(x - 4.0, ey, w + 8.0, 13.0, Color::new(0.97, 0.88, 0.66, 1.0));
        view.rect_lines(x - 4.0, ey, w + 8.0, 13.0, 2.0, Color::new(0.72, 0.55, 0.28, 1.0));
        view.circle(x - 4.0, ey + 6.5, 7.0, Color::new(0.85, 0.7, 0.42, 1.0));
        view.circle(x + w + 4.0, ey + 6.5, 7.0, Color::new(0.85, 0.7, 0.42, 1.0));
    }
    for (dx, dy) in [(0.0, 0.0), (w, 0.0), (0.0, h), (w, h)] {
        let cxx = x + dx;
        let cyy = y + dy;
        let sx = if dx == 0.0 { 1.0 } else { -1.0 };
        let sy = if dy == 0.0 { 1.0 } else { -1.0 };
        draw_triangle(
            vec2(view.px(cxx), view.py(cyy)),
            vec2(view.px(cxx + sx * 26.0), view.py(cyy)),
            vec2(view.px(cxx), view.py(cyy + sy * 26.0)),
            Color::new(0.98, 0.9, 0.7, 1.0),
        );
    }
}
/// Blue pill button using the original mainbutton atlas (frames: normal, hover, pressed, disabled).
/// Returns true on the click frame when enabled.
fn blue_button(view: &View, assets: &Assets, cx: f32, cy: f32, w: f32, h: f32, label: &str, enabled: bool, mouse: Vec2, clicked: bool) -> bool {
    let (x, y) = (cx - w / 2.0, cy - h / 2.0);
    // The button atlas has a transparent border and rounded end caps.
    let radius = h*0.46;
    let inset = w*0.02 + radius;
    let nearest = vec2(mouse.x.clamp(x+inset,x+w-inset),cy);
    let hovered = mouse.distance(nearest) <= radius;
    let frame = if !enabled { 3 } else if hovered { 1 } else { 0 };
    view.frame(&assets.mainbutton, 4.0, 1.0, frame, x, y, w, h, WHITE);
    if matches!(label,"Career"|"Endless"|"Options"|"Awards"|"Shop"|"Menu") {
        view.text_c(label,cx,cy-2.,22.,WHITE);
    } else {
        let c = if enabled { WHITE } else { Color::new(0.75, 0.72, 0.65, 1.0) };
        view.text_cb(label, cx, cy, 20.0, c);
    }
    enabled && hovered && clicked
}
fn ok_button(view: &View, assets: &Assets, cx: f32, cy: f32, mouse: Vec2, clicked: bool) -> bool {
    blue_button(view, assets, cx, cy, 150.0, 44.0, "Ok", true, mouse, clicked)
}
// Tail triangle for the tutorial tip: base on the box border along the ray
// from the box centre to `target`, apex pointing directly at the target.
fn tip_tail(x: f32, y: f32, w: f32, h: f32, target: Vec2) -> (Vec2, Vec2, Vec2) {
    let c = vec2(x + w / 2.0, y + h / 2.0);
    let d = target - c;
    if d.length() < 1e-4 {
        return (vec2(c.x - 11.0, y + h), vec2(c.x + 11.0, y + h), vec2(c.x, y + h + 20.0));
    }
    let dir = d.normalize();
    let tx = if dir.x > 0.0 { (w / 2.0) / dir.x } else if dir.x < 0.0 { (-w / 2.0) / dir.x } else { f32::INFINITY };
    let ty = if dir.y > 0.0 { (h / 2.0) / dir.y } else if dir.y < 0.0 { (-h / 2.0) / dir.y } else { f32::INFINITY };
    let base = c + dir * tx.min(ty);
    let perp = vec2(-dir.y, dir.x);
    (base + perp * 11.0, base - perp * 11.0, base + dir * 20.0)
}

fn draw_tip(view: &View, text: &str, center: Vec2, target: Vec2, t: f32) {
    let lines: Vec<&str> = text.lines().collect();
    let w = lines.iter().map(|l| view.text_w(l, 17.0)).fold(0.0f32, f32::max) + 36.0;
    let h = lines.len() as f32 * 24.0 + 26.0;
    let x = (center.x - w / 2.0).clamp(8.0, VW - w - 8.0);
    let y = (center.y - h / 2.0).clamp(50.0, VH - h - 8.0);
    let c = Color::new(0.15, 0.45, 0.85, 0.97);
    let (a, b, apex) = tip_tail(x, y, w, h, target);
    draw_triangle(vec2(view.px(a.x), view.py(a.y)), vec2(view.px(b.x), view.py(b.y)),
                  vec2(view.px(apex.x), view.py(apex.y)), c);
    view.rect(x, y, w, h, c);
    view.rect_lines(x, y, w, h, 2.0, Color::new(0.55, 0.78, 1.0, 1.0));
    for (i, l) in lines.iter().enumerate() {
        view.text_c(l, x + w / 2.0, y + 19.0 + i as f32 * 24.0, 17.0, WHITE);
    }
    // When the target is far from the box (e.g. the chicken purchase button in
    // the top-left HUD), mark it with a pulsing ring so the arrow is unambiguous.
    if target.distance(vec2(x + w / 2.0, y + h / 2.0)) > 120.0 {
        let r = 22.0 + 4.0 * (t * 7.0).sin();
        view.circle_lines(target.x, target.y, r, 3.0, Color::new(1.0, 0.85, 0.15, 0.95));
    }
}

// ------------------------------------------------------------------ shop
fn draw_shop(view: &View, assets: &Assets, profile: &mut Profile, mouse: Vec2, clicked: bool, t: f32) {
    shop::draw(view, assets, profile, mouse, clicked, t);
}

// ------------------------------------------------------------------ game input
const GOALS_OK: Rect = Rect { x:340.,y:447.,w:120.,h:40. };
fn update_game_input(
    view: &View,
    assets: &Assets,
    g: &mut Game,
    profile: &mut Profile,
    mouse: Vec2,
    clicked: bool,
    fullscreen: &mut bool,
    next_screen: &mut Option<Screen>,
    next_options: &mut bool,
) {
    if g.stage == GameStage::Intro {
        if clicked && hud::hit_button(0, mouse) {
            *fullscreen = !*fullscreen;
            profile.fullscreen = *fullscreen;
            miniquad::window::set_fullscreen(*fullscreen);
            save_profile(profile);
            return;
        }
        if clicked && in_rect(mouse,GOALS_OK.x,GOALS_OK.y,GOALS_OK.w,GOALS_OK.h) {
            g.stage = GameStage::Playing;
            play(&assets.snd_click);
        }
        return;
    }
    if g.stage != GameStage::Playing { return; }
    if g.level == 0 && !g.endless && g.tip_step > 0 && g.tip_step < 99 {
        g.used_hint = true;
    }
    if clicked && g.click_gag(profile, mouse) {
        play(&assets.snd_coin);
        save_profile(profile);
        return;
    }
    if g.endless && clicked {
        for b in hud::star_buttons(g) {
            let pos = b.pos;
            if in_rect(mouse, pos.x - 45.0, pos.y - 14.0, 90.0, 28.0) {
                let ok = if b.money { g.buy_endless_money(b.slot) } else { g.buy_endless_star(b.slot) };
                if ok { play(&assets.snd_coin); } else { play(&assets.snd_error); }
                return;
            }
        }
        // HousePlace buttons directly on the field (star opening -> money build)
        if let Some((si, sub)) = endless_place_hit(g, mouse) {
            match place_click(g, profile, si, sub) {
                1 => play(&assets.snd_coin),
                2 => { play(&assets.snd_upgrade); save_profile(profile); }
                3 => { g.say("Not enough stars!"); play(&assets.snd_error); }
                4 => { g.say("Not enough money!"); play(&assets.snd_error); }
                _ => {}
            }
            return;
        }
    }

    if g.paused_menu {
        let bx = 400.0;
        if blue_button(view, assets, bx, 200.0, 190.0, 38.0, "Resume", true, mouse, clicked) { g.paused_menu = false; }
        if blue_button(view, assets, bx, 248.0, 190.0, 38.0, "Restart", true, mouse, clicked) {
            *g = Game::new(g.level, g.endless, profile);
        }
        if blue_button(view, assets, bx, 296.0, 190.0, 38.0, "Map", true, mouse, clicked) {
            *next_screen = Some(Screen::Map);
        }
        if blue_button(view, assets, bx, 344.0, 190.0, 38.0, "Options", true, mouse, clicked) {
            *next_options = true;
        }
        if blue_button(view, assets, bx, 392.0, 190.0, 38.0, "Main Menu", true, mouse, clicked) {
            *next_screen = Some(Screen::Menu);
        }
        return;
    }

    if g.build_spot.is_some() {
        update_build_panel_input(view, assets, g, profile, mouse, clicked);
        return;
    }
    if g.plane_panel {
        update_plane_panel_input(view, assets, g, profile, mouse, clicked);
        return;
    }
    if g.car_state == CarState::Panel {
        update_car_panel_input(view, assets, g, profile, mouse, clicked);
        // cAwardManager::process keeps evaluating rules while ToMarket is open;
        // rule 7 requires isFullAssortment(), i.e. this panel visible/enabled.
        if g.new_award.is_none() {
            if let Some(a) = check_awards(g, profile) { g.new_award = Some(a); }
        }
        return;
    }

    if clicked {
        // top-left buy icons
        for (i, kind) in hud::HUD_KINDS.iter().enumerate() {
            if hud::animal_hit(i, mouse) {
                if g.buy(*kind) {
                    play(&assets.snd_voices[kind]);
                    if g.level == 0 && g.tip_step == 3 { g.tip_step = 2; }
                } else {
                    play(&assets.snd_error);
                }
                return;
            }
        }
        // bottom-left round buttons: fullscreen (left) and menu (right)
        if hud::hit_button(0, mouse) {
            *fullscreen = !*fullscreen;
            profile.fullscreen = *fullscreen;
            miniquad::window::set_fullscreen(*fullscreen);
            save_profile(profile);
            return;
        }
        if hud::hit_button(1, mouse) {
            g.paused_menu = true;
            play(&assets.snd_click);
            return;
        }
        if let Some(bi) = g.bears.iter().rposition(|b| b.hit(mouse, profile)) {
            let btype = g.bears[bi].btype;
            match g.cage_click(bi, profile) {
                bears::Click::Building => play(&assets.snd_cage),
                bears::Click::Caught => {
                    if let Some(voice) = assets.snd_bear_scream.get(btype as usize) { play(voice); }
                    save_profile(profile);
                }
                bears::Click::Sent => play(&assets.snd_product),
                bears::Click::Full => play(&assets.snd_error),
            }
            return;
        }
        field_click(g, profile, mouse, Some(assets));
    }
}

fn field_click(g: &mut Game, profile: &Profile, mouse: Vec2, sounds: Option<&Assets>) {
        let sound = |pick: fn(&Assets) -> &Option<Sound>| {
            if let Some(a) = sounds { play(pick(a)); }
        };
        // Cargo is drawn over the field, last item on top.
        if let Some(i) = g.falling_cargo.iter().rposition(|c| {
            let pos = c.pos();
            in_rect(mouse, pos.x - 24., pos.y - 24., 48., 48.)
        }) {
            g.without_click = false;
            if !g.depot_fits(profile, g.falling_cargo[i].prod) {
                g.say("Storehouse is full!");
                sound(|a| &a.snd_error);
                return;
            }
            let cargo = g.falling_cargo.remove(i);
            let pos = cargo.pos();
            g.products.push(Product { prod: cargo.prod, pos, from: pos, age: 0.,
                flying: Some(0.0), dest: Dest::Depot });
            g.air_catches += 1;
            g.mark_harvest();
            sound(|a| &a.snd_product);
            return;
        }
        // The upgrade control can overlap the previous building slot. In endless
        // upgrades go through the two-step star-opening / money buttons instead.
        if let Some(hi) = g.selected_house.filter(|_| !g.endless) {
            let h = &g.houses[hi];
            let pos = SPOTS[h.spot];
            if h.level < h.kind.max_level() && in_rect(mouse, pos.x - 46., pos.y - 168. - h.drop * 220., 92., 30.) {
                let cost = h.kind.cost(h.level + 1);
                if g.money >= cost {
                    g.money -= cost;
                    g.houses[hi].level += 1;
                    g.houses[hi].overload = g.houses[hi].kind.overload_params(g.houses[hi].level).1 as f32;
                    sound(|a| &a.snd_upgrade);
                    g.say("House upgraded!");
                } else {
                    g.say("Not enough money!");
                    sound(|a| &a.snd_error);
                }
                return;
            }
        }
        // Direct hits on a visible product take precedence over its source.
        // Keep a larger pickup radius in open space.
        let best = g.products.iter().enumerate()
            .filter(|(_, pr)| pr.flying.is_none())
            .map(|(i, pr)| (i, mouse.distance(pr.pos)))
            .filter(|&(_, d)| d < 62.)
            .min_by(|a,b| a.1.total_cmp(&b.1));
        let direct = best.is_some_and(|(_,d)| d <= 30.);
        // well: fill (empty water) or auto-fill toggle on Up3
        if !direct && mouse.distance(vec2(415.,152.)) < 50.0 {
            match g.well_click(profile) {
                1 => sound(|a| &a.snd_well),
                3 => sound(|a| &a.snd_well_auto),
                2 => { g.say("Not enough money!"); sound(|a| &a.snd_error); }
                _ => {}
            }
            return;
        }
        // airplane: import shop
        if !direct && in_rect(mouse, 468., 498., 108., 78.) {
            g.plane_panel = true;
            g.avia_boxes.clear();
            sound(|a| &a.snd_click);
            return;
        }
        // houses: click a placed house (collect ready output / select / upgrade)
        for hi in 0..g.houses.len() {
            let hpos = SPOTS[g.houses[hi].spot];
            let hdrop = g.houses[hi].drop * 220.0;
            if !direct && mouse.distance(hpos + vec2(0.0, -hdrop)) < 72.0 {
                if g.houses[hi].batch_size > 0 {
                    let destroyed = g.overload_house(hi);
                    sound(|a| &a.snd_house);
                    if destroyed { g.say("House destroyed!"); }
                    return;
                }
                if g.start_house_from_depot(hi) {
                    sound(|a| &a.snd_product);
                    return;
                }
                g.selected_house = if g.selected_house == Some(hi) { None } else { Some(hi) };
                sound(|a| &a.snd_house);
                return;
            }
        }
        // empty building spots: open the build menu (campaign only; endless
        // builds from HousePlace signposts on the field, handled in update_game_input)
        if !g.endless {
            for (si, spos) in SPOTS.iter().enumerate() {
                if !direct && g.spot_free(si) && mouse.distance(*spos) < 46.0 {
                    g.build_spot = Some(si);
                    sound(|a| &a.snd_house);
                    return;
                }
            }
        }
        // truck (parked left of the storehouse) or the storehouse itself;
        // a click on a field product near here belongs to the product, not the truck
        if g.car_state == CarState::Parked && best.is_none() && (in_rect(mouse,175.,492.,78.,90.) || in_rect(mouse,288.,465.,150.,105.)) {
            g.car_state = CarState::Panel;
            g.car_tab_goods = true;
            g.market_scroll = 0;
            if g.level == 0 && g.tip_step == 4 { g.tip_step = 5; }
            sound(|a| &a.snd_click);
            return;
        }
        // products on the field: to selected house (if it accepts them) or depot
        if let Some((i, _)) = best {
            g.without_click = false;
            let prod = g.products[i].prod;
            if matches!(prod, Prod::CagedBear(_)) {
                // cCagedBear::clicked(): base cProduction::clicked() only runs
                // after the object has existed for at least 0.01 s. Its harvest
                // adds the caged bear to cDepot directly and removes the field
                // object; there is no warehouse escape timer.
                if g.products[i].age < 0.01 { return; }
                if !g.depot_fits(profile, prod) {
                    g.say("Storehouse is full!");
                    sound(|a| &a.snd_error);
                    return;
                }
                g.products.remove(i);
                *g.depot.entry(prod).or_insert(0) += 1;
                *g.dispatched.entry(prod).or_insert(0) += 1;
                sound(|a| &a.snd_product);
                return;
            }
            if !g.depot_fits(profile, prod) {
                g.say("Storehouse is full!");
                sound(|a| &a.snd_error);
                return;
            }
            g.products[i].dest = Dest::Depot;
            g.products[i].flying = Some(0.0);
            g.products[i].from = g.products[i].pos;
            g.mark_harvest();
            sound(|a| &a.snd_product);
            if g.level == 0 && g.tip_step == 2 { g.tip_step = 4; }
            return;
        }
        // grass anywhere on the dirt field (not on building spots)
        if in_rect(mouse, FIELD.x, FIELD.y, FIELD.w, FIELD.h)
            && SPOTS.iter().all(|s| mouse.distance(*s) >= 58.0) {
            g.selected_house = None;
            let tip_before = g.tip_step;
            match g.add_grass(profile, mouse) {
                1 => {
                    if g.level == 0 && tip_before == 1 { g.tip_step = 3; }
                    sound(|a| &a.snd_water);
                }
                2 => { g.say("Not enough water! Click the well."); sound(|a| &a.snd_error); }
                _ => {}
            }
            return;
        }
        g.selected_house = None;
}

// data/Game.xml BuildingPlaces p0..p5: BordPos0 = built house position,
// BordPos1/BordPos2 = endless HousePlace sub-slots 0/1 (stage units).
// Virtual px: (x * 1.875 - 50, y * 1.875) — same mapping as the well (250,80).
const PLACE_BORD: [[(f32, f32); 3]; 6] = [
    [(115., 90.), (60., 90.), (100., 90.)],
    [(70., 155.), (40., 155.), (80., 155.)],
    [(80., 230.), (30., 230.), (70., 230.)],
    [(370., 85.), (340., 85.), (380., 85.)],
    [(410., 160.), (390., 160.), (430., 160.)],
    [(400., 225.), (380., 225.), (420., 225.)],
];
// backs/placeN library size (stage units) and addBuildingPlace() position:
// (.6 * BuildingPlaces.position[0], .533 * position[1]) in stage units.
const PLACE_BACK_SIZE: [(f32, f32); 6] = [(119., 53.), (91., 69.), (115., 77.), (119., 59.), (118., 76.), (115., 82.)];
const PLACE_BACK_POS: [(f32, f32); 6] = [(185., 195.), (90., 307.), (114., 452.), (621., 182.), (700., 303.), (687., 460.)];

fn stage_to_virtual(x: f32, y: f32) -> Vec2 { vec2(x * 1.875 - 50.0, y * 1.875) }
fn place_back_center(spot: usize) -> Vec2 {
    let (x, y) = PLACE_BACK_POS[spot.min(5)];
    stage_to_virtual(0.6 * x, 0.533 * y)
}
// HousePlace signpost (30x49 stage) centre for endless spot/sub.
fn place_center(spot: usize, sub: usize) -> Vec2 {
    let (x, y) = PLACE_BORD[spot.min(5)][sub.min(1) + 1];
    stage_to_virtual(x, y)
}
// up/starUp button of a HousePlace: addSprite(..., 20, height/2 - 12, ...)
// relative to the place centre (height 49 stage) -> (+37.5, +23.44) px.
fn place_button_pos(spot: usize, sub: usize) -> Vec2 {
    place_center(spot, sub) + vec2(20.0 * 1.875, 12.5 * 1.875)
}
fn place_hit_radius() -> f32 { 34.0 * 1.875 * 0.5 } // button 34x34 stage

// Topmost HousePlace button under the mouse (endless only, free spots).
fn endless_place_hit(g: &Game, m: Vec2) -> Option<(usize, usize)> {
    if !g.endless { return None; }
    for si in 0..6 {
        if !g.spot_free(si) { continue; }
        for sub in 0..2 {
            if m.distance(place_button_pos(si, sub)) <= place_hit_radius() { return Some((si, sub)); }
        }
    }
    None
}

// Click on an endless HousePlace button (web HousePlace.starUp -> up):
// 0 = ignored, 1 = star opening paid (button turns into the money button),
// 2 = money paid and the house was built, 3 = not enough stars, 4 = not enough money.
// Spot `spot` offers HouseKind::ALL[spot] (sub 0) and HouseKind::ALL[spot+6] (sub 1).
fn place_click(g: &mut Game, profile: &mut Profile, spot: usize, sub: usize) -> u8 {
    if !g.endless || spot >= 6 || sub >= 2 || !g.spot_free(spot) { return 0; }
    let hk = HouseKind::ALL[spot + 6 * sub];
    let hidx = hk as usize;
    if !g.place_opened[spot][sub] {
        let cost = STAR_HOUSE_COSTS[hidx][0]; // OpeningCosts c[0]
        if g.endless_stars >= cost {
            g.endless_stars -= cost;
            g.place_opened[spot][sub] = true;
            1
        } else { 3 }
    } else {
        let cost = HOUSE_COSTS[hidx][0]; // Costs c[0] -> addHouse(xmlHouse, 0, spot)
        if g.money >= cost {
            g.money -= cost;
            let lvl = g.star_houses[hidx].min(hk.max_level());
            let ol = hk.overload_params(lvl).1 as f32;
            g.houses.push(House { kind: hk, spot, level: lvl, batch_size: 0, progress: 0.0, drop: rand::gen_range(0.0, 2.0), anim: 0.0, overload: ol, overload_idle_t: 0.5, overload_boost: false, finishing: false, clicks: 0 });
            g.place_opened[spot][sub] = false;
            g.place_opened[spot][1 - sub] = false; // the spot is taken, both places go
            profile.houses_built += 1;
            g.plane_t = 1.6;
            2
        } else { 4 }
    }
}

// Rows of the campaign build panel: (kind, cost, pay_money).
// (Endless builds directly on the field from HousePlace buttons.)
fn build_rows(g: &Game) -> Vec<(HouseKind, i32, bool)> {
    if g.endless { return Vec::new(); }
    g.def().houses.iter().map(|hk| (*hk, hk.cost(0), true)).collect()
}

// One click on a build-panel row. 0 = no row, 2 = house built (panel closes),
// 4 = not enough money.
fn build_row_click(g: &mut Game, profile: &mut Profile, spot: usize, row: usize) -> u8 {
    let rows = build_rows(g);
    let Some(&(hk, cost, _)) = rows.get(row) else { return 0; };
    if g.money >= cost {
        g.money -= cost;
        let ol = hk.overload_params(0).1 as f32;
        g.houses.push(House { kind: hk, spot, level: 0, batch_size: 0, progress: 0.0, drop: rand::gen_range(0.0, 2.0), anim: 0.0, overload: ol, overload_idle_t: 0.5, overload_boost: false, finishing: false, clicks: 0 });
        profile.houses_built += 1;
        g.plane_t = 1.6;
        2
    } else { 4 }
}

fn update_build_panel_input(_view: &View, assets: &Assets, g: &mut Game, profile: &mut Profile, mouse: Vec2, clicked: bool) {
    if !clicked { return; }
    let spot = g.build_spot.unwrap();
    // close (Ok button at panel bottom)
    if in_rect(mouse, 340.0, 408.0, 120.0, 44.0) {
        g.build_spot = None;
        return;
    }
    let rows = build_rows(g);
    for i in 0..rows.len() {
        let y = 195.0 + i as f32 * 46.0;
        if in_rect(mouse, 225.0, y - 20.0, 350.0, 42.0) {
            match build_row_click(g, profile, spot, i) {
                2 => { play(&assets.snd_upgrade); save_profile(profile); g.build_spot = None; }
                4 => { g.say("Not enough money!"); play(&assets.snd_error); }
                _ => {}
            }
            return;
        }
    }
}

fn update_plane_panel_input(_view: &View, assets: &Assets, g: &mut Game, _profile: &Profile, mouse: Vec2, clicked: bool) {
    if clicked { plane_click(g, mouse, Some(assets)); }
}

// Web createMenu() for the plane: endless offers all five products, otherwise
// only the level's LevelsRecords AccessProduct list is shown.
fn import_list(g: &Game) -> Vec<Prod> {
    if g.endless {
        vec![Prod::Flour, Prod::MeatPack, Prod::CheeseFerment, Prod::Hat, Prod::Textile]
    } else {
        g.def().imports.to_vec()
    }
}

fn plane_click(g: &mut Game, mouse: Vec2, sounds: Option<&Assets>) {
    match avia::click(g, mouse) {
        avia::ClickResult::Added => { if let Some(a) = sounds { play(&a.snd_coin); } }
        avia::ClickResult::Dispatched => {
            g.plane_t = 1.6;
            if let Some(a) = sounds { play(&a.snd_plane); }
        }
        avia::ClickResult::BoxCancel => { if let Some(a) = sounds { play(&a.snd_click); } }
        avia::ClickResult::Closed => { if let Some(a) = sounds { play(&a.snd_click); } }
        avia::ClickResult::None => {}
    }
}

mod market;
use market::*;

fn dispatch_truck(g: &mut Game, profile: &Profile) {
        let v = g.load_value();
        let cnt = g.load_count();
        if cnt == 0 {
            g.car_state = CarState::Parked;
            return;
        }
        for (k, n) in g.load.drain() {
            if let Some(d) = g.depot.get_mut(&k) {
                *d -= n;
                if *d <= 0 { g.depot.remove(&k); }
            }

        }
        // loaded animals walk to the truck and disappear
        for kind in g.load_animals.drain(..) {
            let mut removed = false;
            for a in g.animals.iter_mut() {
                if a.kind == kind && a.alive() && !removed { a.dead = true; removed = true; }
            }
        }
        g.animals.retain(|a| !a.dead);
        g.car_pending = v;
        g.car_state = CarState::Away;
        let level = if g.endless { g.star_tools[2] } else { profile.upgrades[3] };
        g.car_period = [20., 15., 10., 5.][level.min(3) as usize];
        g.car_timer = g.car_period;
}

// ------------------------------------------------------------------ game draw
fn draw_game(view: &View, assets: &Assets, g: &Game, profile: &Profile, mouse: Vec2, t: f32) {
    if g.stage == GameStage::Intro {
        goals::draw(view, assets, g, mouse);
        return;
    }
    clear_background(BLACK);
    let shx = if g.shake > 0.0 { rand::gen_range(-3.0, 3.0) * g.shake } else { 0.0 };
    view.tex(&assets.goals.field,-50.+shx,0.,900.,600.);

    // cGrass sprite: Game/grass.dds 192x192 = 4x4 (16 frames of 48x48),
    // Grass.xml size "48 48", anim_length 6 s. 0x554260 maps visual amount
    // into anim_time = 6 * show/30, i.e. frame = floor(16 * show / 30).
    for tf in &g.grass_tufts {
        if tf.value <= 0.0 { continue; }
        let frame = ((16.0 * tf.show / GRASS_MAX).floor() as usize).min(15);
        view.frame(&assets.grass, 4.0, 4.0, frame,
            tf.pos.x - 24.0, tf.pos.y - 24.0, 48.0, 48.0, WHITE);
    }
    // watering splash (misc/water_drops, 38x36 stage -> 71x67 px, 21 frames)
    for sp in &g.water_splash {
        let frame = (sp.frame.floor() as usize).min(20);
        view.frame(&assets.water_drops_fx, 1.0, 21.0, frame,
            sp.pos.x - 35.625, sp.pos.y - 33.75, 71.25, 67.5, WHITE);
    }

    // building spots: empty placeholders, then placed houses
    if g.endless {
        // web addBuildingPlace(si): backs/place{si+1} dirt plot under every spot
        for si in 0..6 {
            let bc = place_back_center(si);
            let (bw, bh) = PLACE_BACK_SIZE[si];
            view.tex(&assets.place_back[si], bc.x - bw * 1.875 / 2.0, bc.y - bh * 1.875 / 2.0,
                bw * 1.875, bh * 1.875);
        }
    }
    for (si, spos) in SPOTS.iter().enumerate() {
        if g.spot_free(si) {
            if g.endless {
                // two HousePlace signposts (houses/places/place_*, 30x49 stage)
                // with their star / money button and price under it
                for sub in 0..2 {
                    let hk = HouseKind::ALL[si + 6 * sub];
                    let hidx = hk as usize;
                    let pc = place_center(si, sub);
                    let (sw, sh) = (30.0 * 1.875, 49.0 * 1.875);
                    view.tex(&assets.place_sign[hidx], pc.x - sw / 2.0, pc.y - sh / 2.0, sw, sh);
                    let bp = place_button_pos(si, sub);
                    let opened = g.place_opened[si][sub];
                    let (tex, cost) = if opened {
                        (&assets.btn_up_money, HOUSE_COSTS[hidx][0])
                    } else {
                        (&assets.btn_star, STAR_HOUSE_COSTS[hidx][0])
                    };
                    let afford = if opened { g.money >= cost } else { g.endless_stars >= cost };
                    // frames: 0 = blue (affordable), 2 = grey (disabled)
                    let bf = if afford { 0 } else { 2 };
                    view.frame(tex, 1.0, 3.0, bf, bp.x - 31.875, bp.y - 31.875, 63.75, 63.75, WHITE);
                    // numbersGold(cost, 0, 15, 1, up, align centre): (0, +15 stage)
                    hud::gold_digits(view, assets, &cost.to_string(), bp.x, bp.y + 15.0 * 1.875, 1.0, -2.0, 2);
                }
            } else {
                let hov = mouse.distance(*spos) < 46.0;
                view.circle(spos.x, spos.y, 27.0, Color::new(0.55, 0.42, 0.25, 0.28));
                view.circle_lines(spos.x, spos.y, 27.0, 2.0, if hov { Color::new(1.0, 0.9, 0.4, 1.0) } else { Color::new(0.85, 0.75, 0.55, 0.7) });
                view.line(vec2(spos.x - 10.0, spos.y), vec2(spos.x + 10.0, spos.y), 3.0, Color::new(0.95, 0.9, 0.75, 0.9));
                view.line(vec2(spos.x, spos.y - 10.0), vec2(spos.x, spos.y + 10.0), 3.0, Color::new(0.95, 0.9, 0.75, 0.9));
            }
        }
    }
    for (hi, h) in g.houses.iter().enumerate() {
        let spos = SPOTS[h.spot];
        let drop_off = h.drop * 220.0;
        let tex = &assets.houses[&(h.kind, h.level)];
        let frame = HouseKind::anim_frame(h.anim);
        let sel = g.selected_house == Some(hi);
        if sel {
            view.circle_lines(spos.x, spos.y, 62.0, 3.0, Color::new(1.0, 0.85, 0.25, 1.0));
        }
        view.frame(tex, 4.0, 4.0, frame, spos.x - 75.0, spos.y - 118.0 - drop_off, 150.0, 150.0, WHITE);
        // stored ingredient icons (one row per ingredient) + progress bar

        let frac = if h.batch_size > 0 {
            h.progress / h.kind.prod_time(h.level)
        } else {
            0.0
        }.clamp(0.0, 1.0);
        if frac > 0.01 {
            view.rect(spos.x + 64.0, spos.y - 96.0 - drop_off, 9.0, 52.0, Color::new(0.3, 0.2, 0.1, 0.85));
            view.rect(spos.x + 64.0, spos.y - 96.0 - drop_off + 52.0 * (1.0 - frac), 9.0, 52.0 * frac, Color::new(0.45, 0.85, 0.4, 1.0));
        }

        // upgrade button when selected (endless has the star/money buttons instead)
        if !g.endless && sel && h.level < h.kind.max_level() {
            let cost = h.kind.cost(h.level + 1);
            let (x, y) = (spos.x - 46.0, spos.y - 168.0 - drop_off);
            let c = if g.money >= cost { Color::new(0.2, 0.5, 0.9, 1.0) } else { Color::new(0.55, 0.55, 0.55, 1.0) };
            view.rect(x, y, 92.0, 30.0, c);
            view.rect_lines(x, y, 92.0, 30.0, 2.0, WHITE);
            view.text_c(&format!("Up ${}", cost), spos.x, y + 15.0, 15.0, WHITE);
        }
        let _ = mouse;
    }

    // well on the top dirt patch: Well.xml Up0..Up3 sprites, anchored at
    // stage (250,80) -> virtual (418.75,150), 1 stage unit = 1.875 px;
    // 16-frame strips loop while reloading; Up3 indicator is hidden.
    let wl = g.well_level(profile).min(3) as usize;
    let (wlw, wlh, wframes): (f32, f32, usize) = match wl {
        0 => (64.0, 50.0, 16), 1 => (66.0, 60.0, 16), 2 => (88.0, 76.0, 8), _ => (84.0, 74.0, 8),
    };
    let wframe = if g.water_reloading { ((g.well_anim / 0.7 * wframes as f32).floor() as usize) % wframes } else { 0 };
    let (ww, wh) = (wlw * 1.875, wlh * 1.875);
    view.frame(&assets.well_steps[wl], 1.0, wframes as f32, wframe,
        418.75 - ww / 2.0, 150.0 - wh / 2.0, ww, wh, WHITE);
    // misc/indicator_water (6x26 stage, 27 frames, frame 0 = full) at Progress (65,35)
    if wl < 3 {
        let wf = (((1.0 - g.water / 100.0) * 26.0).floor() as i32).clamp(0, 26) as usize;
        view.frame(&assets.water_indicator, 1.0, 27.0, wf, 468.0, 124.0, 11.25, 48.75, WHITE);
    }

    // depot (storehouse) centered on the bottom road strip, truck parked
    // to its left and airplane to its right (web HUD)
    view.tex(&assets.depot,280.,435.,166.,166.);
    if g.car_state == CarState::Parked {
        let bob = 1.5 * (t * 2.0).sin();
        view.tex_ex(&assets.car,151.,CAR_PARK_Y+bob,124.,124.,None,true,WHITE);
    }
    if g.avia_flight == 0 {
        view.tex(&assets.airplane,446.,445.,152.,152.);
    }
    avia::draw_cargo(view, assets, g);

    // animals sorted by y
    // Grounded motion sheets already include the shadow.
    for b in g.bears.iter().filter(|b| !b.landed()) {
        let shadow = &assets.bear_by_type[&(b.btype, "shadow")];
        let pos = b.shadow_pos();
        let (w,h) = (shadow.width(), shadow.height());
        view.tex(shadow, pos.x - w/2., pos.y - h/2., w, h);
    }
    let mut order: Vec<usize> = (0..g.animals.len()).collect();
    order.sort_by_key(|&i| (g.animals[i].pos.y * 10.0) as i32);
    for &i in &order {
        let a = &g.animals[i];
        let PetArt { level, size: s, cols, rows } = a.kind.art(profile);
        let drop_off = a.drop.max(0.0) * 110.0;
        let tint = if a.drop > 0.0 { Color::new(1.0, 1.0, 1.0, 0.8) } else { WHITE };
        if a.action == PetAction::Dead && !a.kind.is_guard() {
            let tex = &assets.animals[&(a.kind, level, "death")];
            view.frame(tex, a.kind.cols(), a.kind.rows(), a.kind.death_frame(a.death_t),
                a.pos.x - s / 2., a.pos.y - s / 2., s, s, WHITE);
            continue;
        }
        let (state, frame, flip) = if a.action == PetAction::Eat {
            ("eat", pet_frame(a.eat_t, a.kind.eat_duration(), a.kind != Kind::Chicken), a.eat_flip)
        } else {
            let (motion, flip) = a.facing();
            (motion.sheet(a.kind.idle_sheet()), a.kind.level_frame(level, a.anim, motion), flip)
        };
        let tex = &assets.animals[&(a.kind, level, state)];
        if a.drop > 0.0 {
            view.rect(a.pos.x - s * 0.3, a.pos.y - drop_off - s * 0.95, s * 0.6, s * 0.3, Color::new(0.95, 0.9, 0.8, 0.9));
            view.line(vec2(a.pos.x - s * 0.3, a.pos.y - drop_off - s * 0.65), a.pos + vec2(0.0, -s * 0.3), 2.0, Color::new(0.5, 0.4, 0.25, 1.0));
            view.line(vec2(a.pos.x + s * 0.3, a.pos.y - drop_off - s * 0.65), a.pos + vec2(0.0, -s * 0.3), 2.0, Color::new(0.5, 0.4, 0.25, 1.0));
        }
        view.frame_ex(tex, cols, rows, frame,
            a.pos.x - s / 2.0, a.pos.y - s / 2.0 - drop_off, s, s, flip, tint);
        // misc/life bar (25 frames, 20x4 stage -> 37.5x7.5 px) centred at
        // 1.5*Life.position (0,5 -> 7.5 stage; Pig 0,10 -> 15) below the pet
        // centre; frame = last - ceil(N*life/max).
        if a.drop <= 0.0 && !a.kind.is_guard() {
            let hv = a.kind.hungry_value().max(1.0);
            let lf = (24.0 - (25.0 * a.life / hv).ceil()).max(0.0) as usize;
            let ly = a.pos.y + a.kind.life_y() * 1.875;
            view.frame(&assets.life_line, 1.0, 25.0, lf.min(24),
                a.pos.x - 18.75, ly - 3.75, 37.5, 7.5, WHITE);
            // hungry marker when life is in the FIND_EAT/STARVING zone
            if a.action == PetAction::FindEat || a.life <= hv * a.kind.hungry_part() {
                view.circle(a.pos.x + s * 0.35, a.pos.y - s * 0.45, 5.0, Color::new(0.95, 0.75, 0.2, 1.0));
            }
        }
    }

    // bears by type (0 panda, 1 brown, 2 grizzly, 3 white)
    for b in &g.bears {
        let (motion, flip) = Motion::facing(b.direction);
        let (s, cols, rows, duration) = Bear::animation(b.btype, motion);
        if b.falling() { continue; }
        if !b.landed() {
            let pos = b.draw_pos();
            view.tex(&assets.bear_by_type[&(b.btype,"pic")], pos.x-s/2., pos.y-s/2., s, s);
            continue;
        }
        let tex = &assets.bear_by_type[&(b.btype.min(3), motion.sheet("left"))];
        view.frame_ex(tex, cols, rows, pet_frame(b.anim, duration, true),
            b.pos.x - s / 2., b.pos.y - s / 2., s, s, flip, WHITE);
        if b.caged(profile) && b.cage_time <= 0.5 {
            bears::draw_break(view, assets, profile, b.btype, b.pos, b.cage_time);
        } else if b.cage_progress > 0 {
            let center = b.cage_center();
            let level = profile.upgrades[2].min(3) as usize;
            view.frame(&assets.cage[level], 3., 3., b.cage_frame(profile),
                center.x - 80., center.y - 80., 160., 160., Color::new(1.,1.,1.,0.7));
        }
    }

    bears::draw_escapes(view, assets, profile, g);

    // cMoveSizeRotateEffect (Dog2 bear, bear-eaten animals/cats): victim sprite
    // flies from its old position to a random interval point at EndY=110,
    // spins at 1500 deg/s and shrinks to zero after the split time.
    for fx in &g.spin_fx {
        let sc = fx.scale();
        if sc <= 0.0 { continue; }
        let pos = fx.pos();
        let ang = fx.angle();
        match fx.target {
            SpinTarget::Bear(bt) => {
                let (s, cols, rows, _) = Bear::animation(bt, Motion::Idle);
                let tex = &assets.bear_by_type[&(bt.min(3), "left")];
                view.frame_rot(tex, cols, rows, 0, pos.x, pos.y, s * sc, s * sc, ang, WHITE);
            }
            SpinTarget::Pet(kind) => {
                let PetArt { level, size: s, cols, rows } = kind.art(profile);
                let tex = &assets.animals[&(kind, level, "left")];
                view.frame_rot(tex, cols, rows, 0, pos.x, pos.y, s * sc, s * sc, ang, WHITE);
            }
        }
    }

    // products on the field
    for pr in &g.products {
        let mut pos = pr.pos;
        if let Some(f) = pr.flying {
            let target = match pr.dest {
                Dest::Depot => bears::DEPOT,
            };
            pos = pr.from.lerp(target, f.min(1.0));
            pos.y -= (f * 60.0).sin() * 30.0 * (1.0 - f);
        }
        let tint = if pr.warning_visible() && (pr.age * 6.0) as i32 % 2 == 0 { Color::new(1., 1., 1., 0.4) } else { WHITE };
        draw_prod_icon_t(view, assets, pr.prod, pos.x, pos.y, 48.0, tint);
        if pr.flying.is_none() && mouse.distance(pos) < 62.0 {
            view.circle_lines(pos.x, pos.y, 32.0, 3.0, Color::new(1.0, 0.85, 0.25, 1.0));
        }
    }

    // purchase plane flyover
    if g.plane_t > 0.0 {
        let x = -170.0 + (1.6 - g.plane_t) * 650.0;
        view.tex(&assets.airplane, x, 60.0, 130.0, 130.0);
    }

    if let Some(i) = g.gag { gag::draw(view, assets, i, g.gag_anim); }
    draw_game_hud(view, assets, g, profile, mouse, t);

    if g.stage == GameStage::Trophy {
        results::draw(view, assets, g, profile, mouse);
    }
    if g.paused_menu && g.stage == GameStage::Playing {
        view.rect(-view.xoff(), -view.yoff(), view.vw, view.vh, Color::new(0.0, 0.0, 0.0, 0.45));
        view.tex(&assets.game_menu_panel, 400.0 - 140.0, 300.0 - 182.0, 280.0, 364.0);
        view.text_cb("Menu", 400.0, 157.0, 24.0, Color::new(0.45, 0.3, 0.1, 1.0));
        let no_click: Vec2 = vec2(-1000.0, -1000.0);
        blue_button(view, assets, 400.0, 200.0, 190.0, 38.0, "Resume", true, no_click, false);
        blue_button(view, assets, 400.0, 248.0, 190.0, 38.0, "Restart", true, no_click, false);
        blue_button(view, assets, 400.0, 296.0, 190.0, 38.0, "Map", true, no_click, false);
        blue_button(view, assets, 400.0, 344.0, 190.0, 38.0, "Options", true, no_click, false);
        blue_button(view, assets, 400.0, 392.0, 190.0, 38.0, "Main Menu", true, no_click, false);
    }
    if g.car_state == CarState::Panel {
        draw_car_panel(view, assets, g, profile, mouse);
        return;
    }
    if g.build_spot.is_some() {
        draw_build_panel(view, assets, g);
    }
    if g.plane_panel {
        draw_plane_panel(view, assets, g, profile, mouse);
    }
    if g.level == 0 && g.stage == GameStage::Playing && !g.paused_menu {
        match g.tip_step {
            1 => draw_tip(view, "You need to grow the grass so the\nanimal won't die of hunger.", vec2(400.0, 300.0), vec2(400.0, 420.0), t),
            2 => {
                if g.products.iter().any(|pr| pr.flying.is_none()) {
                    draw_tip(view, "This is an egg.\nClick it to dispatch it to the storehouse.", vec2(400.0, 300.0), vec2(400.0, 380.0), t);
                }
            }
            3 => draw_tip(view, "Press the button to purchase\none more chicken.", vec2(400.0, 220.0), vec2(-22., 36.), t),
            5 => draw_tip(view, "Tap this button to sell one\nof these goods.", vec2(500.0, 330.0), vec2(360.0, 200.0), t),
            _ => {}
        }
    }
}

fn draw_prod_icon(view: &View, assets: &Assets, prod: Prod, x: f32, y: f32, sz: f32) {
    draw_prod_icon_t(view, assets, prod, x + sz / 2.0, y + sz / 2.0, sz, WHITE);
}
fn draw_prod_icon_t(view: &View, assets: &Assets, prod: Prod, cx: f32, cy: f32, sz: f32, tint: Color) {
    match prod {
        Prod::CagedBear(n) => {
            let tex = &assets.caged[&n.clamp(1, 4)];
            let (cols, rows) = if n <= 2 { (4.,4.) } else { (3.,6.) };
            view.frame(tex, cols, rows, 0, cx - sz / 2.0, cy - sz / 2.0, sz, sz, tint);
        }
        _ => {
            view.tex_ex(&assets.products[&prod], cx - sz / 2.0, cy - sz / 2.0, sz, sz, None, false, tint);
        }
    }
}
fn draw_goal_icon(view: &View, assets: &Assets, goal: &GoalKind, x: f32, y: f32, sz: f32) {
    match goal {
        GoalKind::Money => {
            view.circle(x + sz / 2.0, y + sz / 2.0, sz * 0.42, Color::new(1.0, 0.85, 0.25, 1.0));
            view.text_c("$", x + sz / 2.0, y + sz / 2.0, sz * 0.6, Color::new(0.45, 0.3, 0.05, 1.0));
        }
        GoalKind::Prod(pr) => draw_prod_icon(view, assets, *pr, x, y, sz),
        GoalKind::Animals(k) => view.tex(&assets.pics[k], x, y, sz, sz),
        GoalKind::CagedBear(n) => draw_prod_icon(view, assets, Prod::CagedBear(*n), x, y, sz),
    }
}

fn draw_game_hud(view: &View, assets: &Assets, g: &Game, _profile: &Profile, mouse: Vec2, t: f32) {
    hud::draw(view, assets, g, mouse, t, g.stage == GameStage::Playing && !g.paused_menu);
    if g.msg_t > 0.0 {
        let w = view.text_w(&g.msg, 19.0);
        view.rect(400.0 - w / 2.0 - 12.0, 84.0, w + 24.0, 30.0, Color::new(0.0, 0.0, 0.0, 0.65));
        view.text_c(&g.msg, 400.0, 98.0, 19.0, Color::new(1.0, 0.95, 0.8, 1.0));
    }
}

mod goals;
mod results;
mod hud;
mod shop;
mod awards;
mod access;
mod gag;
mod avia;
mod endless_data;
use endless_data::*;

fn draw_build_panel(view: &View, assets: &Assets, g: &Game) {
    view.rect(-view.xoff(), -view.yoff(), view.vw, view.vh, Color::new(0.0, 0.0, 0.0, 0.45));
    draw_parchment(view, assets, 400.0, 300.0, 440.0, 330.0);
    view.text_cb("Build a house", 400.0, 152.0, 24.0, Color::new(0.5, 0.32, 0.1, 1.0));
    let rows = build_rows(g);
    if rows.is_empty() {
        view.text_c("No houses available on this level.", 400.0, 240.0, 18.0, Color::new(0.45, 0.3, 0.12, 1.0));
    }
    for (i, (hk, cost, pay_money)) in rows.iter().enumerate() {
        let y = 195.0 + i as f32 * 46.0;
        if y > 390.0 { break; }
        let afford = if *pay_money { g.money >= *cost } else { g.endless_stars >= *cost };
        view.rect(225.0, y - 20.0, 350.0, 42.0, if afford { Color::new(0.62, 0.42, 0.18, 0.95) } else { Color::new(0.55, 0.5, 0.45, 0.95) });
        let tex = &assets.houses[&(*hk, 0)];
        view.frame(tex, 4.0, 4.0, 0, 235.0, y - 18.0, 38.0, 38.0, WHITE);
        let ins: Vec<&str> = hk.inputs().iter().map(|pr| pr.name()).collect();
        view.text(&format!("{}: {} -> {}", hk.name(), ins.join(" + "), hk.output().name()), 285.0, y + 5.0, 16.0, WHITE);
        let c = if afford { Color::new(1.0, 0.9, 0.4, 1.0) } else { Color::new(0.8, 0.8, 0.8, 1.0) };
        if *pay_money {
            view.text_cb(&format!("${}", cost), 540.0, y, 18.0, c);
        } else {
            // star opening price (HousePlace.starUp)
            view.tex(&assets.results.star, 505.0, y - 12.0, 22.0, 20.0);
            view.text_cb(&format!("{}", cost), 540.0, y, 18.0, c);
        }
    }
    if g.endless {
        view.text_c(&format!("Stars: {}", g.endless_stars), 400.0, 386.0, 15.0, Color::new(0.3, 0.2, 0.05, 1.0));
    }
    view.frame(&assets.middlebutton, 4.0, 1.0, 0, 400.0 - 75.0, 430.0 - 22.0, 150.0, 44.0, WHITE);
    view.text_cb("Ok", 400.0, 430.0, 20.0, WHITE);
}

fn draw_plane_panel(view: &View, assets: &Assets, g: &Game, profile: &Profile, mouse: Vec2) {
    avia::draw(view, assets, g, profile, mouse);
}

#[cfg(test)]
mod tests {
    use super::*;

    // Drains awards one popup at a time, like closing each Ok and letting
    // cAwardManager::process evaluate the next rule on the following frame.
    fn check_all_awards(g: &Game, p: &mut Profile) {
        for _ in 0..20 {
            if check_awards(g, p).is_none() { break; }
        }
    }

    #[test]
    fn results_button_matches_web_frame() {
        let hit = |x: f32, y| in_rect(vec2(x - 50., y), results::OK.x, results::OK.y, results::OK.w, results::OK.h);
        assert!(hit(450., 468.) && hit(405., 455.) && hit(500., 480.));
        assert!(!hit(450., 440.) && !hit(450., 500.) && !hit(385., 468.));
    }

    #[test]
    fn web_endless_goals_and_rewards() {
        assert_eq!(ENDLESS_GOALS.len(), 188);
        let p = Profile::new();
        let mut g = Game::new(0, true, &p);
        g.stage = GameStage::Playing;
        assert_eq!(g.endless_goals.len(), 4);
        let kinds: Vec<GoalKind> = g.endless_goals.iter().map(|x| x.0).collect();
        // Only these four types have EndlessStars <= 20 in LevelsRecords.xml.
        assert!(kinds.contains(&GoalKind::Prod(Prod::Egg)));
        assert!(kinds.contains(&GoalKind::Animals(Kind::Chicken)));
        assert!(kinds.contains(&GoalKind::Prod(Prod::Flour)));
        assert!(kinds.contains(&GoalKind::Prod(Prod::MeatPack)));
        for i in 0..4 { for j in i + 1..4 { assert_ne!(kinds[i], kinds[j]); } }
        assert!(g.endless_goals.iter().all(|x| x.2 <= 20));
        // Complete Flour goal: reward stars come from EndlessStars (not 1 per product).
        // Use fixed goals so an initially satisfied random chicken goal (2 chickens)
        // cannot complete first and make this assertion flaky.
        g.endless_goals = vec![
            (GoalKind::Prod(Prod::Egg), 1, 4),
            (GoalKind::Animals(Kind::Chicken), 5, 15),
            (GoalKind::Prod(Prod::Flour), 5, 5),
            (GoalKind::Prod(Prod::MeatPack), 1, 2),
        ];
        let reward = 5;
        g.dispatched.insert(Prod::Flour, 5);
        g.endless_update_goals();
        assert_eq!(g.endless_stars, reward);
        assert_eq!(g.endless_total_stars, reward);
        assert_eq!(g.endless_goals.len(), 4);
        // Replacement filter: CarnivalDress (type 16) needs 3000 opening stars
        // and reward 6000 <= totalStars; blocked at 0.
        let e16 = EGoal { typ: 16, val: 1, stars: 6000 };
        g.endless_stars = 0;
        g.endless_total_stars = 0;
        assert!(!g.endless_allowed(&e16, &[], false));
        assert!(!g.endless_allowed(&e16, &[], true));
        g.endless_stars = 3000;
        g.endless_total_stars = 10000;
        assert!(g.endless_allowed(&e16, &[], false));
        assert!(!g.endless_allowed(&e16, &[GoalKind::Prod(Prod::CarnivalDress)], false));
    }

    #[test]
    fn web_endless_star_effects() {
        let mut p = Profile::new();
        let mut g = Game::new(0, true, &p);
        g.stage = GameStage::Playing;
        g.endless_stars = 100_000;
        g.money = 100_000;
        // start with fresh profile: shop levels 0; star_tools/Houses use OpeningCosts
        let base_cap = g.depot_capacity(&p);
        assert_eq!((g.well_params(&p), base_cap, g.car_capacity(&p), g.plane_horse_period()),
            ((20.0, 3.0, 19.0), 60, 10, 20.0));
        // Step 1 (star opening): pays stars only, no effect yet, reveals money button.
        assert!(g.buy_endless_star(0));
        assert_eq!(g.endless_stars, 100_000 - 30);
        assert_eq!(g.well_params(&p), (20.0, 3.0, 19.0));
        assert_eq!(g.endless_star_cost(0), None);
        assert_eq!(g.endless_money_cost(0), Some(300));
        assert!(!g.buy_endless_star(0)); // already opened: stars cannot skip the money step
        assert!(g.buy_endless_money(0));
        assert_eq!(g.money, 100_000 - 300);
        assert_eq!(g.well_params(&p), (15.0, 4.0, 17.0)); // Well.xml Up1
        assert_eq!(g.endless_star_cost(0), Some(60)); // next level opens again after upgrade
        assert_eq!(g.endless_money_cost(0), None);
        // Well Up2 (10/3/15) then Up3 (1/4/7) which switches autoFill on.
        assert!(g.buy_endless_star(0) && g.buy_endless_money(0));
        assert_eq!(g.well_params(&p), (10.0, 3.0, 15.0));
        assert!(!g.auto_fill);
        assert!(g.buy_endless_star(0) && g.buy_endless_money(0));
        assert_eq!(g.well_params(&p), (1.0, 4.0, 7.0));
        assert!(g.auto_fill);
        // All tools define Up0..Up3 and access == 3: no fourth upgrade.
        assert!(g.endless_star_cost(0).is_none() && g.endless_money_cost(0).is_none());
        assert!(g.buy_endless_star(1)); assert!(g.buy_endless_money(1));
        assert!(g.depot_capacity(&p) > base_cap); // 60 -> 100
        assert!(g.buy_endless_star(2)); assert!(g.buy_endless_money(2));
        assert!(g.car_capacity(&p) > 10);
        assert!(g.buy_endless_star(3)); assert!(g.buy_endless_money(3));
        assert_eq!(g.plane_horse_period(), 15.0);
        // House: star opening then money upgrade raises an already placed house.
        g.houses.clear();
        g.houses.push(House { kind: HouseKind::Cake, spot: 0, level: 0,
            batch_size: 0, progress: 0.0, drop: 0.0, anim: 0.0, overload: 150.0,
            overload_idle_t: 0.5, overload_boost: false, finishing: false, clicks: 0 });
        let hidx = HouseKind::Cake as usize;
        assert!(g.buy_endless_star(4 + hidx));
        assert_eq!((g.houses[0].level, g.star_houses[hidx]), (0, 0)); // not upgraded yet
        let before_money = g.money;
        assert!(g.buy_endless_money(4 + hidx));
        assert_eq!(g.money, before_money - HOUSE_COSTS[hidx][0]);
        assert_eq!(g.houses[0].level, 1);
        assert_eq!(g.houses[0].overload, HouseKind::Cake.overload_params(1).1 as f32);
        assert_eq!(g.star_houses[hidx], 1);
        assert_eq!(g.endless_star_cost(4 + hidx), Some(STAR_HOUSE_COSTS[hidx][1]));
        // Insufficient money keeps the opening (money button stays available).
        g.money = 0;
        assert!(g.buy_endless_star(4 + hidx));
        assert!(!g.buy_endless_money(4 + hidx));
        assert_eq!(g.endless_money_cost(4 + hidx), Some(HOUSE_COSTS[hidx][1]));
        g.money = 100_000;
        assert!(g.buy_endless_money(4 + hidx));
        assert_eq!(g.houses[0].level, 2);
        // In endless the campaign-style selected-house money button is disabled:
        // clicking that rectangle must not bypass the star opening.
        g.selected_house = Some(0);
        let hs = SPOTS[g.houses[0].spot];
        let before = (g.money, g.houses[0].level);
        let btn = vec2(hs.x, hs.y - 168.0 - g.houses[0].drop * 220.0 + 15.0);
        field_click(&mut g, &p, btn, None);
        assert_eq!((g.money, g.houses[0].level), before);
        // normal levels keep using profile shop upgrades
        let mut pn = Profile::new();
        let mut gn = Game::new(0, false, &pn);
        pn.upgrades[1] = 2;
        assert_eq!(gn.depot_capacity(&pn), pn.depot_capacity());
    }

    #[test]
    fn web_well_model_and_grass() {
        // Well.xml Up0..Up3: DeltaWater 20/15/10/1, ReloadTime 3/4/3/4,
        // FillWellCost 19/17/15/7; water 0..100 starts full and never
        // regenerates for free.
        let p = Profile::new();
        let mut q = Profile::new();
        let mut g = Game::new(0, false, &p);
        g.stage = GameStage::Playing;
        g.money = 100;
        assert_eq!(g.well_level(&p), 0);
        assert_eq!(g.well_params(&p), (20.0, 3.0, 19.0));
        assert_eq!(g.water, 100.0);
        // addGrass (0x425420): splash at click point; 5x5 grid cells around
        // click cell (grid origin 175,185; 24x16; odd rows +12; Value =
        // 30 * clamp(1 - sqrt((dx/50)^2 + (dy/35)^2), 0, 1)).
        assert_eq!(g.add_grass(&p, vec2(300.0, 300.0)), 1);
        assert_eq!(g.water, 80.0);
        assert_eq!(g.water_splash.len(), 1);
        assert_eq!(g.grass_tufts.len(), 14, "cells with positive weight around (300,300)");
        // click cell col 4, row 7 -> center (175+4*24+12+12, 185+7*16+8)
        assert!((grass_cell_center(4, 7) - vec2(295.0, 305.0)).length() < 0.001);
        for t in &g.grass_tufts {
            let (col, row) = grass_grid_cell(t.pos + vec2(0.1, 0.1));
            let center = grass_cell_center(col, row);
            assert!((t.pos - center).length() < 0.01, "tuft at cell center");
            let w = grass_weight(vec2(300.0, 300.0), t.pos);
            assert!(w > 0.0 && w <= 1.0);
            assert!((t.value - 30.0 * w).abs() < 1e-3, "Value = 30*weight");
            assert!(t.show == 0.0 && t.growing);
        }
        // cell (307,289): weight 1 - sqrt((7/50)^2 + (11/35)^2) = 0.8823
        let exp = 30.0 * (1.0 - ((7.0f32 / 50.0).powi(2) + (11.0f32 / 35.0).powi(2)).sqrt());
        let c = g.grass_tufts.iter().find(|t| (t.pos - vec2(307.0, 289.0)).length() < 0.01).unwrap();
        assert!((c.value - exp).abs() < 1e-3, "{} vs {}", c.value, exp);
        g.update(0.033, &mut q);
        assert!(g.grass_tufts.iter().all(|t| t.show > 0.0));
        // FloweringTime 0.5 s: ramps 60/s to Value; then grows stop.
        let values: Vec<f32> = g.grass_tufts.iter().map(|t| t.value).collect();
        for _ in 0..30 { g.update(0.033, &mut q); }
        assert!(g.grass_tufts.iter().all(|t| !t.growing && (t.show - t.value).abs() < 0.001));
        assert!(g.water_splash.is_empty()); // 21 frames at ~30 fps
        // After flowering, Value decays at 30/1200 = 0.025 per second.
        let _ = values;
        let before: Vec<f32> = g.grass_tufts.iter().map(|t| t.value).collect();
        g.update(10.0, &mut q);
        for (i, t) in g.grass_tufts.iter().enumerate() {
            assert!((t.value - (before[i] - 0.25)).abs() < 0.01, "decayed {}", t.value);
        }
        // four more clicks empty the well (80 -> 0)
        for _ in 0..4 { assert_eq!(g.add_grass(&p, vec2(300.0, 300.0)), 1); }
        assert_eq!(g.water, 0.0);
        // empty well: nothing grows, hint code 2; no free refill over time
        let n = g.grass_tufts.len();
        assert_eq!(g.add_grass(&p, vec2(300.0, 300.0)), 2);
        g.update(1.0, &mut q);
        assert_eq!((g.water, g.grass_tufts.len()), (0.0, n));
        // clicking the well: pays FillWellCost 19, then refills over 3 s
        let money = g.money;
        assert_eq!(g.well_click(&p), 1);
        assert_eq!((g.money, g.water_reloading), (money - 19, true));
        assert_eq!(g.well_click(&p), 0); // already reloading: no second charge
        assert_eq!(g.add_grass(&p, vec2(300.0, 300.0)), 0); // cannot water while reloading
        g.update(1.5, &mut q);
        assert!((g.water - 50.0).abs() < 0.01, "water {}", g.water);
        g.update(1.5, &mut q);
        assert_eq!((g.water, g.water_reloading, g.well_anim), (100.0, false, 0.0));
        // Up1: DeltaWater 15, ReloadTime 4, FillWellCost 17
        let mut p1 = Profile::new();
        p1.upgrades[0] = 1;
        let mut g1 = Game::new(0, false, &p1);
        assert_eq!(g1.well_params(&p1), (15.0, 4.0, 17.0));
        assert_eq!(g1.add_grass(&p1, vec2(300.0, 300.0)), 1);
        assert_eq!(g1.water, 85.0);
        // not enough money: hint code 2, no reload, no charge
        g.water = 0.0;
        g.money = 5;
        assert_eq!(g.well_click(&p), 2);
        assert_eq!((g.money, g.water, g.water_reloading), (5, 0.0, false));
        // Grass.Value (max 30): a tuft reduced to 0 is removed by update.
        let mut pe = Profile::new();
        pe.upgrades[0] = 0;
        let mut ge = Game::new(0, false, &pe);
        ge.stage = GameStage::Playing;
        assert_eq!(ge.add_grass(&pe, vec2(300.0, 300.0)), 1);
        assert_eq!(ge.grass_tufts.len(), 14);
        assert!(ge.grass_tufts.iter().all(|t| t.value > 0.0 && t.value <= 30.0));
        ge.grass_tufts[0].value = 0.0;
        let mut pq = Profile::new();
        ge.update(0.01, &mut pq);
        assert_eq!(ge.grass_tufts.len(), 13);
    }

    #[test]
    fn web_well_autofill_up3() {
        let mut p = Profile::new();
        p.upgrades[0] = 3;
        let mut g = Game::new(0, false, &p);
        g.stage = GameStage::Playing;
        g.money = 100;
        assert_eq!(g.well_params(&p), (1.0, 4.0, 7.0));
        // cWell load 0x47105f: a well loaded at Up3 starts with autoFill = 1.
        assert!(g.auto_fill);
        // cWell::clicked 0x46ec47..0x46ecaf toggles well+0x2e6 and always
        // plays ClickWellAutoSound; game+0x2a0 (auto-fill timer) is untouched.
        assert_eq!(g.well_click(&p), 3);
        assert!(!g.auto_fill);
        assert_eq!(g.money, 100);
        assert_eq!(g.well_click(&p), 3);
        assert!(g.auto_fill);
        // field clicks do nothing on Up3 (3 != curUp && addGrass(e))
        assert_eq!(g.add_grass(&p, vec2(300.0, 300.0)), 0);
        assert!(g.grass_tufts.is_empty());
        // cGame::process 0x42b752..0x42b991: timer += dt; pay when timer is
        // strictly greater than GrassAppearanceTime (Game.xml 1 s); equal 1.0
        // does not pay. Pays FillWellCost 7, spawns grass, never touches water.
        let mut q = p.clone();
        g.update(0.5, &mut q);
        g.update(0.5, &mut q);
        assert!(g.grass_tufts.is_empty());
        assert_eq!(g.money, 100);
        g.update(0.02, &mut q);
        assert_eq!(g.money, 93);
        assert_eq!(g.water, 100.0);
        assert!(!g.grass_tufts.is_empty());
        for t in &g.grass_tufts {
            assert!(t.pos.x >= 175.0 && t.pos.x <= 615.0 && t.pos.y >= 185.0 && t.pos.y <= 445.0, "{:?}", t.pos);
            assert!(t.value > 0.0 && t.value <= 30.0);
        }
        g.update(1.0, &mut q); // timer == 1.0, not > 1.0
        assert_eq!(g.money, 93);
        g.update(0.01, &mut q);
        assert_eq!(g.money, 86);
        assert!(!g.grass_tufts.is_empty());
        for t in &g.grass_tufts {
            assert!(t.pos.x >= 175.0 && t.pos.x <= 615.0 && t.pos.y >= 185.0 && t.pos.y <= 445.0, "{:?}", t.pos);
            assert!(t.value > 0.0 && t.value <= 30.0);
        }
        // 0x425420 skips GrassSound for well level 3: no watering SFX
        assert_eq!(g.sfx.iter().filter(|s| matches!(s, Sfx::AutoWater)).count(), 0);
        // money below FillWellCost: autoFill stays on, timer keeps running
        g.money = 3;
        g.update(2.5, &mut q);
        assert!(g.auto_fill);
        assert_eq!(g.money, 3);
        // once money covers the cost, the pending timer pays immediately
        g.money = 100;
        g.update(0.01, &mut q);
        assert_eq!((g.money, g.auto_fill_t), (93, 0.0));
        // toggling autoFill off freezes the timer, toggling on resumes it
        g.update(0.6, &mut q);
        assert!((g.auto_fill_t - 0.6).abs() < 1e-4);
        assert_eq!(g.well_click(&p), 3); // off
        g.update(0.6, &mut q);
        assert!((g.auto_fill_t - 0.6).abs() < 1e-4);
        assert_eq!(g.money, 93);
        assert_eq!(g.well_click(&p), 3); // on
        g.update(0.45, &mut q);
        assert_eq!(g.money, 86);
        // autoFill regulates on real store money: endless well level 3 bought
        // through the money step turns autoFill on immediately
        let mut pn = Profile::new();
        let mut gn = Game::new(0, true, &pn);
        gn.stage = GameStage::Playing;
        gn.endless_stars = 1000;
        gn.money = 5000;
        for _ in 0..2 { assert!(gn.buy_endless_star(0) && gn.buy_endless_money(0)); }
        assert!(!gn.auto_fill);
        assert!(gn.buy_endless_star(0) && gn.buy_endless_money(0));
        assert!(gn.auto_fill); // Well.upgrade(): curUp==3 -> switchToAutoFill()
        assert_eq!(gn.well_params(&pn), (1.0, 4.0, 7.0));
        let _ = &mut pn;
    }

    #[test]
    fn exe_well_water_goes_negative_and_empty_threshold() {
        let mut p = Profile::new();
        p.upgrades[0] = 1; // DeltaWater 15, ReloadTime 4, FillWellCost 17
        let mut q = p.clone();
        let mut g = Game::new(0, false, &p);
        g.stage = GameStage::Playing;
        g.money = 100;
        // 0x42ba01..0x40fba0: setWater(water - DeltaWater) only clamps from
        // above, so 100 - 7*15 = -5 is stored as is.
        for _ in 0..7 { assert_eq!(g.add_grass(&p, vec2(300.0, 300.0)), 1); }
        assert_eq!(g.water, -5.0);
        // <= 0 -> "not enough water" (0x42b9e2); <= 1e-5 -> can fill (0x470177)
        assert_eq!(g.add_grass(&p, vec2(300.0, 300.0)), 2);
        assert_eq!(g.well_click(&p), 1);
        assert_eq!((g.money, g.water_reloading), (83, true));
        g.update(4.0, &mut q); // -5 + 100*4/4 = 95
        assert!((g.water - 95.0).abs() < 0.01, "water {}", g.water);
        assert!(g.water_reloading);
        g.update(0.2, &mut q);
        assert_eq!((g.water, g.water_reloading), (100.0, false));
    }

    #[test]
    fn exe_moving_zone_octagon_and_autofill_grass_bounds() {
        // 0x43ac30: rect "175 185 615 445" cut by the four cut points
        // 240 230 / 550 230 / 550 380 / 220 380 into a convex octagon.
        assert!(in_moving_zone(vec2(400.0, 300.0)));
        assert!(in_moving_zone(vec2(225.0, 220.0)));
        assert!(in_moving_zone(vec2(565.0, 410.0)));
        assert!(!in_moving_zone(vec2(180.0, 190.0))); // top-left cut corner
        assert!(!in_moving_zone(vec2(610.0, 190.0))); // top-right cut corner
        assert!(!in_moving_zone(vec2(610.0, 440.0))); // bottom-right cut corner
        assert!(!in_moving_zone(vec2(180.0, 440.0))); // bottom-left cut corner
        assert!(!in_moving_zone(vec2(174.0, 300.0)));
        // 0x43b4a0 + clamp 0x42b7b3..0x42b84f: 500 samples lie in the inset rect.
        let mut p = Profile::new();
        p.upgrades[0] = 3;
        let g = Game::new(0, false, &p);
        let (mut minx, mut maxx, mut miny, mut maxy) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
        for _ in 0..500 {
            let q = g.random_grass_point();
            assert!(q.x >= 225.0 && q.x <= 565.0 && q.y >= 220.0 && q.y <= 410.0, "{q:?}");
            minx = minx.min(q.x); maxx = maxx.max(q.x);
            miny = miny.min(q.y); maxy = maxy.max(q.y);
        }
        assert!(maxx - minx > 200.0 && maxy - miny > 100.0, "{minx} {maxx} {miny} {maxy}");
    }

    #[test]
    fn web_endless_house_place_two_step() {
        let mut p = Profile::new();
        let mut g = Game::new(0, true, &p);
        g.stage = GameStage::Playing;
        g.money = 1000;
        g.endless_stars = 100;
        // BuildingPlaces mapping (verified against the web endless frame):
        // spot 0 sub 0 at BordPos1 (60,90) -> web (112.5, 168.75), virtual
        // (62.5, 168.75); sub 1 at BordPos2 (100,90) -> (187.5, 168.75).
        assert!((place_center(0, 0) - vec2(62.5, 168.75)).length() < 0.01);
        assert!((place_center(0, 1) - vec2(137.5, 168.75)).length() < 0.01);
        assert!((place_button_pos(0, 0) - vec2(100.0, 192.19)).length() < 0.02);
        assert!((place_button_pos(0, 1) - vec2(175.0, 192.19)).length() < 0.02);
        // backs/place1 dirt plot at (.6*185, .533*195) stage -> virtual (158.1, 194.9)
        assert!((place_back_center(0) - vec2(158.125, 194.9)).length() < 0.05);
        // spot 5 sub 1 (CarnivalDress) place centre -> web (787.5, 421.9) ✓
        assert!((place_center(5, 1) - vec2(737.5, 421.875)).length() < 0.01);
        // game.js addStartPlaces(): endless spot e offers Type e (sub 0) and
        // Type e+6 (sub 1) -> spot 2: FlouryCake (2) and Cheese (8).
        assert_eq!((HouseKind::ALL[2], HouseKind::ALL[8]), (HouseKind::FlouryCake, HouseKind::Cheese));
        // hit test on the field: the star button of spot 2 sub 0
        let b20 = place_button_pos(2, 0);
        assert_eq!(endless_place_hit(&g, b20), Some((2, 0)));
        assert_eq!(endless_place_hit(&g, b20 + vec2(34.0, 0.0)), None);
        // a campaign game has no field places
        let pc0 = Profile::new();
        let gc0 = Game::new(0, false, &pc0);
        assert_eq!(endless_place_hit(&gc0, b20), None);
        // step 1: star opening only, no house, the same button becomes money
        assert_eq!(place_click(&mut g, &mut p, 2, 0), 1);
        assert_eq!(g.endless_stars, 100 - 40);
        assert_eq!(g.money, 1000);
        assert!(g.houses.is_empty());
        assert!(g.place_opened[2][0] && !g.place_opened[2][1]);
        assert_eq!(endless_place_hit(&g, b20), Some((2, 0)));
        // not enough stars for the second place: nothing changes
        g.endless_stars = 10;
        assert_eq!(place_click(&mut g, &mut p, 2, 1), 3);
        assert_eq!(g.endless_stars, 10);
        assert!(!g.place_opened[2][1]);
        // not enough money: opening is kept, the button stays the money one
        g.money = 10;
        assert_eq!(place_click(&mut g, &mut p, 2, 0), 4);
        assert_eq!((g.money, g.place_opened[2][0]), (10, true));
        assert!(g.houses.is_empty());
        // step 2: money builds the house at level star_houses[kind] (here 0)
        g.money = 1000;
        assert_eq!(place_click(&mut g, &mut p, 2, 0), 2);
        assert_eq!(g.money, 1000 - HOUSE_COSTS[2][0]);
        assert_eq!(g.houses.len(), 1);
        assert_eq!((g.houses[0].kind, g.houses[0].spot, g.houses[0].level), (HouseKind::FlouryCake, 2, 0));
        assert!(!g.place_opened[2][0] && !g.place_opened[2][1]);
        assert_eq!(p.houses_built, 1);
        // the spot is taken: its places are gone from the field
        assert_eq!(endless_place_hit(&g, b20), None);
        assert_eq!(place_click(&mut g, &mut p, 2, 1), 0);
        // the built house then uses the usual two-step endless upgrade buttons
        g.endless_stars = 1000;
        g.money = 1000;
        let hidx = HouseKind::FlouryCake as usize;
        assert_eq!(g.endless_star_cost(4 + hidx), Some(STAR_HOUSE_COSTS[hidx][0]));
        assert!(g.buy_endless_star(4 + hidx) && g.buy_endless_money(4 + hidx));
        assert_eq!(g.houses[0].level, 1);
        // campaign levels keep the one-step money build in the panel
        let mut pc = Profile::new();
        let lvl = (0..LEVELS90.len()).find(|&i| !LEVELS90[i].houses.is_empty()).unwrap_or(0);
        let mut gc = Game::new(lvl, false, &pc);
        gc.stage = GameStage::Playing;
        gc.money = 100_000;
        let spot = (0..6).find(|&s| gc.spot_free(s)).unwrap_or(0);
        gc.build_spot = Some(spot);
        let rows = build_rows(&gc);
        assert!(!rows.is_empty() && rows.iter().all(|r| r.2));
        let hk = rows[0].0;
        let n0 = gc.houses.len();
        assert_eq!(build_row_click(&mut gc, &mut pc, spot, 0), 2);
        assert_eq!(gc.houses.len(), n0 + 1);
        let built = gc.houses.last().unwrap();
        assert_eq!((built.kind, built.spot, built.level), (hk, spot, 0));
        assert_eq!(gc.money, 100_000 - hk.cost(0));
    }

    #[test]
    fn web_production_pet_hunger_and_eating() {
        // data/pets/*.xml: HungryValue / HungrySpeed / OneTimeBite / HungryPart,
        // AnimationStates s1EAT and s2Death anim_length.
        assert_eq!((Kind::Chicken.hungry_value(), Kind::Chicken.hungry_speed(), Kind::Chicken.one_time_bite(),
            Kind::Chicken.hungry_part(), Kind::Chicken.eat_duration(), Kind::Chicken.death_duration()),
            (50.0, 3.0, 10.0, 0.4, 1.5, 3.0));
        assert_eq!((Kind::Pig.hungry_value(), Kind::Pig.hungry_speed(), Kind::Pig.death_duration()), (200.0, 10.0, 1.0));
        assert_eq!((Kind::Cow.hungry_value(), Kind::Cow.hungry_speed(), Kind::Cow.eat_duration(), Kind::Cow.death_duration()),
            (500.0, 20.0, 2.0, 1.7));
        assert_eq!((Kind::Ostrich.hungry_value(), Kind::Ostrich.hungry_speed(), Kind::Ostrich.hungry_move_speed()),
            (500.0, 20.0, 103.125));
        // cProductionPet::loadXML 0x4960a4: HungryMovingSpeed = 2 * Speed
        // (goToGrass ratio 2.0); Chicken normal 50/2*1.875 = 46.875.
        assert_eq!(Kind::Chicken.hungry_move_speed(), 2.0 * 46.875);
        assert_eq!(Kind::Pig.hungry_move_speed(), 2.0 * 46.875);
        assert_eq!(Kind::Cow.hungry_move_speed(), 2.0 * 37.5);
        // Life position XML (0,5 / Pig 0,10) * 1.5 as in the ProductionPet
        // constructor -> runtime local y 7.5 / 15 stage units
        assert_eq!((Kind::Chicken.life_y(), Kind::Pig.life_y(), Kind::Cow.life_y(), Kind::Ostrich.life_y()),
            (7.5, 15.0, 7.5, 7.5));

        let mut p = Profile::new();
        // ProductionPet constructor: life = HungryValue, productionTime = 0,
        // productionPeriod = 20 * random(750..1250) ms = 15..25 s.
        let mut g = Game::new(0, false, &p);
        g.stage = GameStage::Playing;
        g.animals.clear();
        g.products.clear();
        g.spawn_animal(Kind::Chicken, true);
        {
            let a = &g.animals[0];
            assert_eq!((a.life, a.action, a.prod_t, a.target), (50.0, PetAction::Normal, 0.0, None));
            assert!(a.prod_period >= 15.0 && a.prod_period <= 25.0, "{}", a.prod_period);
        }
        // Production runs even when starving (web: only ACTION_DEATH stops it).
        g.animals[0].life = 1.0;
        g.animals[0].prod_t = g.animals[0].prod_period - 0.05;
        g.update(0.05, &mut p);
        assert_eq!(g.products.iter().filter(|pr| pr.prod == Prod::Egg).count(), 1);
        assert_eq!(g.animals[0].prod_t, 0.0);
        assert!((g.animals[0].life - (1.0 - 3.0 * 0.05)).abs() < 1e-4);

        // Without grass life decays at HungrySpeed (Chicken 3/s); Pig 10/s.
        let mut g2 = Game::new(0, false, &p);
        g2.stage = GameStage::Playing;
        g2.animals.clear();
        g2.products.clear();
        g2.spawn_animal(Kind::Chicken, true);
        g2.spawn_animal(Kind::Pig, true);
        g2.animals[0].pos = vec2(400.0, 300.0);
        g2.update(2.0, &mut p);
        assert!((g2.animals[0].life - 44.0).abs() < 1e-3, "chicken {}", g2.animals[0].life);
        assert!((g2.animals[1].life - 180.0).abs() < 1e-3, "pig {}", g2.animals[1].life);
        assert!(g2.sfx.is_empty());
        // life <= 0: dead, pets_lost, die sound, goals ignore the pet
        g2.animals.remove(1);
        g2.animals[0].life = 0.05;
        g2.animals[0].prod_t = 0.0;
        g2.update(0.1, &mut p);
        assert_eq!((g2.animals[0].action, g2.animals[0].life), (PetAction::Dead, 0.0));
        assert!(g2.pets_lost);
        assert!(matches!(g2.sfx.last(), Some(Sfx::PetDie(Kind::Chicken))));
        assert_eq!(g2.goal_current(&(GoalKind::Animals(Kind::Chicken), 1)), 0);
        // s2Death animation lasts 3 s for a chicken; dead pets do not produce; the
        // death sprite is destroyed afterwards (web removePet + onchangeframe)
        let eggs = g2.products.len();
        g2.animals[0].prod_t = g2.animals[0].prod_period - 0.001;
        g2.update(2.8, &mut p);
        assert_eq!(g2.animals.len(), 1);
        assert_eq!(g2.products.len(), eggs, "dead pets do not produce");
        g2.update(0.2, &mut p);
        assert!(g2.animals.is_empty(), "death animation removed after 3 s");

        // Grass present and life < HungryValue*HungryPart (strict < 20 for
        // Chicken, 0x494c2e): state 1 FIND_EAT, hungry sound, life still
        // decays outside EAT (0x494d5c only skips state 2), speed 2x normal.
        let mut g3 = Game::new(0, false, &p);
        g3.stage = GameStage::Playing;
        g3.animals.clear();
        g3.products.clear();
        assert_eq!(g3.add_grass(&p, vec2(300.0, 300.0)), 1);
        g3.spawn_animal(Kind::Chicken, true);
        g3.animals[0].pos = vec2(300.0, 330.0);
        g3.animals[0].life = 20.0; // == 50 * 0.4: strict < not met
        g3.animals[0].prod_t = 0.0;
        g3.update(0.01, &mut p);
        assert_eq!(g3.animals[0].action, PetAction::Normal);
        assert!((g3.animals[0].life - 19.97).abs() < 1e-4);
        assert!(g3.sfx.is_empty());
        g3.animals[0].life = 19.99;
        g3.update(0.01, &mut p);
        assert_eq!(g3.animals[0].action, PetAction::FindEat);
        assert!(matches!(g3.sfx.as_slice(), [Sfx::PetHungry(_, Kind::Chicken)]));
        let hid = g3.animals[0].id;
        assert!(matches!(g3.sfx[0], Sfx::PetHungry(i, _) if i == hid));
        assert!((g3.animals[0].life - 19.96).abs() < 1e-4, "life decays in FIND_EAT");
        let gi = g3.animals[0].eating_grass.unwrap();
        // fix the random jitter target to measure 2*Speed:
        // 2 * 46.875 = 93.75 px/s -> 9.375 px per 0.1 s
        let target = g3.animals[0].pos + vec2(110.0, 0.0);
        g3.animals[0].target = Some(target);
        let d0 = g3.animals[0].pos.distance(target);
        g3.update(0.1, &mut p);
        let d1 = g3.animals[0].pos.distance(target);
        assert!((d0 - d1 - 9.375).abs() < 0.01, "hungry walk {} -> {}", d0, d1);
        assert!((g3.animals[0].life - 19.66).abs() < 1e-3);
        // arrival -> EAT (s1EAT 1.5 s); middle frame: +OneTimeBite and tuft.Value -= 1
        let mut arrived = false;
        for _ in 0..400 {
            if g3.animals[0].action == PetAction::Eat { arrived = true; break; }
            g3.update(0.01, &mut p);
        }
        assert!(arrived, "reaches the grass and starts eating");
        let v0 = g3.grass_tufts[gi].value;
        let n0 = g3.grass_tufts.len();
        g3.animals[0].life = 45.0; // one bite brings it to 55 >= HungryValue 50
        g3.update(0.74, &mut p);
        assert_eq!(g3.animals[0].life, 45.0);
        assert!((g3.grass_tufts[gi].value - (v0 - 0.74 * GRASS_DECAY_RATE)).abs() < 1e-3,
            "tuft slowly decays while flowering finished: {}", g3.grass_tufts[gi].value);
        // bite when bite timer is strictly > anim_length/2 (0.75 s)
        g3.update(0.02, &mut p);
        assert_eq!(g3.animals[0].life, 55.0, "OneTimeBite at the middle frame");
        let v_bite = v0 - 0.76 * GRASS_DECAY_RATE - 10.0;
        assert!((g3.grass_tufts[gi].value - v_bite).abs() < 1e-3,
            "{} vs {}", g3.grass_tufts[gi].value, v_bite);
        assert_eq!(g3.animals[0].action, PetAction::Eat);
        // second bite 0.75 s later removes the remaining ~1.5; tuft is empty,
        // taskEndEatGrass clamps life to HungryValue 50 and returns Normal.
        g3.update(0.76, &mut p);
        assert_eq!(g3.animals[0].action, PetAction::Normal);
        assert_eq!(g3.animals[0].life, 50.0, "clamped to HungryValue");
        assert!(g3.animals[0].target.is_none());
        assert_eq!(g3.grass_tufts.len(), n0 - 1, "tuft depleted by second bite");

        // A tuft with Value 2 (< OneTimeBite 10): one bite removes 2, adds
        // 2 life, empties the tuft and ends the eat task.
        let mut g4 = Game::new(0, false, &p);
        g4.stage = GameStage::Playing;
        g4.animals.clear();
        let tpos = grass_cell_center(4, 7);
        g4.grass_tufts.push(GrassTuft { pos: tpos, value: 2.0, show: 2.0, growing: false });
        g4.spawn_animal(Kind::Chicken, true);
        g4.animals[0].pos = tpos;
        g4.animals[0].life = 10.0;
        g4.animals[0].target = None;
        let mut done = false;
        for _ in 0..240 {
            g4.update(0.02, &mut p);
            if g4.grass_tufts.is_empty() && g4.animals[0].action == PetAction::Normal { done = true; break; }
        }
        assert!(done, "the small tuft is eaten up and the pet stops eating");
        // One or two tiny pre-bite hunger ticks (93.75 * dt) may occur before
        // the chicken reaches EAT, so the +2 bite yields ~11.19..12.0 rather
        // than exactly 12; the upper bound still rejects a 10-point bite
        // (which would land at ~19.99).
        assert!(g4.animals[0].life > 11.0 && g4.animals[0].life <= 12.0001,
            "value 2 bite: {}", g4.animals[0].life);
        assert!(!g4.pets_lost);
    }

    #[test]
    fn web_truck_parked_position() {
        // Car.xml position 160 290 -> x=160-20=140 logical -> web x=262.5,
        // centre x virtual = 212.5 (sprite drawn at 151 width 124 -> 213).
        assert!((CAR_PARK_Y + 62.0 - 290.0 * 1.875).abs() < 0.01);
        assert!((151.0_f32 + 62.0 + 50.0 - 262.5).abs() < 0.6);
    }

    #[test]
    fn web_animation_rates_and_avia_cart() {
        assert_eq!(HouseKind::anim_frame(0.7), 16);
        assert_eq!(Kind::Chicken.anim_frame(0.7, Motion::Left), 0);
        assert_eq!(Kind::Chicken.anim_frame(2.0, Motion::Idle), 0);
        let p = Profile::new();
        let mut g = Game::new(12, false, &p);
        g.plane_panel = true;
        g.money = 100;
        // carLen=2 at plane level 0: 6 flour = box(5) + box(1)
        assert!(g.avia_add(Prod::Flour, 6));
        assert_eq!((g.avia_debt(), g.avia_boxes.len()), (60, 2));
        assert!(!g.avia_add(Prod::Hat, 1)); // car is full
        // click the first box (child -130,55): its 5 flour are removed
        assert!(matches!(avia::click(&mut g, vec2(156.25, 403.125)), avia::ClickResult::BoxCancel));
        assert_eq!((g.avia_debt(), g.avia_boxes.len()), (10, 1));
        assert!(g.avia_add(Prod::Hat, 2));
        assert_eq!((g.avia_debt(), g.avia_boxes.len()), (80, 2));
        assert!(matches!(avia::click(&mut g, vec2(681.25, 525.0)), avia::ClickResult::Closed));
        assert!(g.avia_boxes.is_empty() && !g.plane_panel && g.money == 100);
    }

    #[test]
    fn web_imports_timers_and_endless_costs() {
        assert_eq!(LEVELS90[12].imports, &[Prod::Flour]);
        assert_eq!(LEVELS90[13].imports, &[Prod::Flour]);
        assert_eq!(LEVELS90[89].imports.len(), 5);
        let mut p = Profile::new();
        let mut g = Game::new(12, false, &p);
        g.stage = GameStage::Playing;
        g.money = 100;
        g.plane_panel = true;
        plane_click(&mut g, vec2(218.125, 206.25), None); // row 1 does not exist on level 13
        assert_eq!(g.money, 100);
        assert!(g.avia_boxes.is_empty() && g.products.is_empty());
        plane_click(&mut g, vec2(218.125, 163.125), None); // +1 Flour into the plane
        assert_eq!((g.money, g.avia_debt()), (100, 10));
        plane_click(&mut g, vec2(512.5, 525.0), None); // Ok: dispatch starts flight
        assert_eq!(g.money, 90);
        assert!(g.avia_boxes.is_empty() && !g.plane_panel);
        assert_eq!(g.avia_flight, 1);
        assert_eq!(g.avia_booking, vec![(Prod::Flour, 1)]);
        assert_eq!(g.avia_x, PLANE_FARM.x);
        for _ in 0..3000 { g.update(0.01, &mut p); } // flight + parachute fall
        assert_eq!(g.avia_flight, 0);
        assert!(g.products.iter().any(|pr| pr.prod == Prod::Flour && pr.flying.is_none()));
        let mut pe = Profile::new();
        let mut e = Game::new(0, true, &pe);
        e.stage = GameStage::Playing;
        e.money = 100;
        e.plane_panel = true;
        plane_click(&mut e, vec2(218.125, 163.125 + 2. * 43.125), None); // CheeseFerment
        assert_eq!(e.avia_debt(), 30);
        plane_click(&mut e, vec2(512.5, 525.0), None);
        assert_eq!(e.money, 70);
        assert_eq!(e.avia_booking, vec![(Prod::CheeseFerment, 1)]);
        for _ in 0..3000 { e.update(0.01, &mut pe); }
        assert!(e.products.iter().any(|pr| pr.prod == Prod::CheeseFerment && pr.flying.is_none()));
        // 0x4e2aa0: full trip lasts HorsePeriod (20 s at plane level 0); the
        // outbound half covers FarmPos 630 -> MarketPos 775 => 14.5 px/s.
        let mut pf = Profile::new();
        let mut gf = Game::new(0, false, &pf);
        gf.stage = GameStage::Playing;
        gf.avia_flight = 1;
        gf.avia_x = PLANE_FARM.x;
        gf.update(1.0, &mut pf);
        assert!((gf.avia_x - (PLANE_FARM.x + 145.0 / 10.0)).abs() < 0.001, "mini plane speed");
        // cGame::process accumulates game+0x668/+0x66c from level start;
        // both start at zero and advance only while playing (no resets).
        let mut pn = Profile::new();
        let mut gn = Game::new(0, false, &pn);
        gn.stage = GameStage::Playing;
        gn.update(1.0, &mut pn);
        assert_eq!(gn.endless_time, 0.0);
        let mut pe = Profile::new();
        let mut ge = Game::new(0, true, &pe);
        ge.stage = GameStage::Playing;
        ge.update(1.0, &mut pe);
        assert_eq!(ge.endless_time, 1.0);
        // exact EndlessMode/OpeningCosts order from xmlNameToUp()
        let c = Game::new(0, true, &Profile::new());
        assert_eq!([c.endless_star_cost(0), c.endless_star_cost(1), c.endless_star_cost(2), c.endless_star_cost(3)],
            [Some(30), Some(15), Some(30), Some(30)]);
        assert_eq!((c.endless_star_cost(4), c.endless_star_cost(15)), (Some(15), Some(3000)));
    }

    #[test]
    fn web_key_levels_balance_match() {
        let l = LEVELS90;
        assert_eq!((l[0].money, l[0].gold, l[0].silver, l[0].prize, l[0].gold_prize), (100, 60., 120., 25, 100));
        assert_eq!(l[10].money, 190);
        assert_eq!((l[64].gold, l[64].silver), (80., 120.));
        assert_eq!((l[78].gold, l[78].silver), (150., 240.));
        assert!(l[10].goals.contains(&(GoalKind::Money, 1500)));
        assert_eq!(l[12].goals, &[(GoalKind::Animals(Kind::Chicken), 4), (GoalKind::Prod(Prod::FlouryCake), 2), (GoalKind::Prod(Prod::Cake), 20)]);
        assert_eq!(Kind::Ostrich.price(), 70000);
        assert_eq!(Kind::Dog.price(), 2600);
        assert_eq!(Kind::Cat.price(), 2500);
        assert_eq!(HouseKind::Meat.prod_time(4), 7.0);
        assert_eq!(HouseKind::Fan.max_level(), 4);
        assert_eq!(Prod::Cake.value(), 80);
    }

    #[test]
    fn web_missing_award_mechanics() {
        // award 3: 15 configured gags (4 absent slots count as found)
        let mut p = Profile::new();
        let g = Game::new(0, false, &p);
        assert!(!p.awards[3]);
        for i in 0..gag::COUNT { p.gags[i] = true; }
        check_all_awards(&g, &mut p);
        assert!(p.awards[3]);
        let mut p1 = Profile::new();
        let mut g1 = Game::new(0, false, &p1);
        g1.gag = Some(0);
        assert!(g1.click_gag(&mut p1, gag::center(0)));
        assert!(p1.gags[0]);
        // award 4: all 7 tools at 3 and all 12 houses at 5
        let mut p2 = Profile::new();
        p2.upgrades = [3; 7];
        p2.house_upgrades = [5; 12];
        let g2 = Game::new(0, false, &p2);
        check_all_awards(&g2, &mut p2);
        assert!(p2.awards[4]);
        // award 18: two overloaded houses
        let mut p3 = Profile::new();
        let mut g3 = Game::new(12, false, &p3);
        g3.stage = GameStage::Playing;
        g3.time = 10.;
        g3.houses.clear();
        for spot in 0..2 {
            g3.houses.push(House { kind: HouseKind::Cake, spot, level: 0,
                batch_size: 1, progress: 0.0, drop: 0.0, anim: 0.0, overload: 150.0,
                overload_idle_t: 0.5, overload_boost: false, finishing: false, clicks: 0 });
        }
        // Cake Up0: ClicksNumMax=150 (overload bar max), ClicksNum=50 (clicks
        // per production batch, 0x4607fc guard), DeltaTimePart=0.25, Recovery=2.
        // A house is destroyed after 150 busy clicks across 3 batches of 50.
        assert_eq!(HouseKind::Cake.overload_params(0), (0.25, 150, 2.0));
        for _house in 0..2 {
            for batch in 0..3 {
                g3.houses[0].clicks = 0; // reset by 0x45dce0 at production start
                let mut destroyed = false;
                for _ in 0..50 { destroyed = g3.overload_house(0); }
                assert_eq!(destroyed, batch == 2);
                if batch < 2 {
                    let expect = if batch == 0 { 100.0 } else { 50.0 };
                    assert_eq!(g3.houses[0].overload, expect);
                    // 51st click in the batch is ignored by the ClicksNum=50 cap.
                    assert!(!g3.overload_house(0));
                    assert_eq!(g3.houses[0].overload, expect);
                }
            }
        }
        assert!(g3.houses.is_empty());
        g3.finish_level(&mut p3);
        assert_eq!(p3.destroyed_houses, 2);
        // finish_level shows one popup at a time (new-record award 15 first).
        g3.new_award = None;
        check_all_awards(&g3, &mut p3);
        assert!(p3.awards[18]);
        // award 12 + timers 13/14 in endless
        let mut p4 = Profile::new();
        let mut g4 = Game::new(0, true, &p4);
        g4.endless_stars = 1_000_000;
        g4.money = 1_000_000;
        assert!(!g4.star_buttons_hidden());
        // Every endless level is two-step: star opening, then money upgrade.
        for slot in 0..4 {
            // access == 3 for every tool (Up0..Up3): three two-step upgrades.
            for _ in 0..3 { assert!(g4.buy_endless_star(slot)); assert!(g4.buy_endless_money(slot)); }
            assert!(g4.endless_star_cost(slot).is_none() && g4.endless_money_cost(slot).is_none());
        }
        for slot in 4..16 {
            let levels = HouseKind::ALL[slot - 4].max_level();
            for _ in 0..levels { assert!(g4.buy_endless_star(slot)); assert!(g4.buy_endless_money(slot)); }
            assert!(g4.endless_star_cost(slot).is_none() && g4.endless_money_cost(slot).is_none());
        }
        assert!(g4.star_buttons_hidden());
        assert!(!p4.awards[13] && !p4.awards[14]);
        g4.endless_time = 1800.0;
        check_all_awards(&g4, &mut p4);
        assert!(p4.awards[12] && p4.awards[14] && !p4.awards[13]);
        g4.endless_time = 3600.0;
        check_all_awards(&g4, &mut p4);
        assert!(p4.awards[13]);
    }

    #[test]
    fn web_shop_houses_access_and_purchase() {
        let mut p = Profile::new();
        assert!(p.access_houses().iter().all(|v| *v == 0));
        p.completed[1] = true; // accessible level 2 unlocks DriedEggs house level 1
        assert!(p.access_houses()[0] >= 1);
        p.completed.fill(true);
        assert!(p.access_houses().iter().all(|v| *v == 5));
        let mut q = Profile::new();
        q.stars = 1000;
        let mut spent = 0;
        for _ in 0..5 {
            let c = q.house_cost(0).unwrap();
            spent += c;
            assert!(q.buy_house(0));
            assert_eq!(q.stars, 1000 - spent);
        }
        assert_eq!(q.house_upgrades[0], 5);
        assert_eq!(q.house_cost(0), None);
        assert_eq!(spent, 640);
        assert!(!q.buy_house(0));
    }

    #[test]
    fn pack_pet_idle_frames_and_sizes() {
        for (k, size, cols, rows, idle) in [
            (Kind::Chicken,64.,4.,4.,2.), (Kind::Pig,112.,4.,4.,1.),
            (Kind::Cow,150.,3.,6.,1.5), (Kind::Ostrich,150.,3.,6.,1.),
            (Kind::Dog,75.,3.,6.,1.), (Kind::Cat,78.,3.,6.,1.),
        ] {
            assert_eq!((k.size(), k.cols(), k.rows()), (size, cols, rows));
            for i in 0..32 {
                assert_eq!(k.anim_frame((i as f32 + 0.5) * idle / 16., Motion::Idle), i % 16, "{k:?} frame {i}");
            }
        }
    }

    #[test]
    fn pack_pet_death_frames() {
        for (k, duration) in [(Kind::Chicken,3.), (Kind::Pig,1.), (Kind::Cow,1.7), (Kind::Ostrich,1.)] {
            assert_eq!(k.death_duration(), duration);
            for i in 0..17 {
                assert_eq!(k.death_frame((i as f32 + 0.5) * duration / 16.), i.min(15), "{k:?}");
            }
        }
    }

    #[test]
    fn pet_turn_restarts_new_motion_but_preserves_mirrored_stride() {
        let mut p = Profile::new();
        let mut g = Game::new(0, false, &p);
        g.stage = GameStage::Playing;
        g.animals.clear();
        g.spawn_animal(Kind::Chicken, true);
        let a = &mut g.animals[0];
        a.pos = vec2(400., 300.);
        a.target = Some(vec2(200., 300.));
        g.update(0.1, &mut p);
        assert_eq!(g.animals[0].anim, 0., "idle -> left");
        g.update(0.1, &mut p);
        assert_eq!(Kind::Chicken.anim_frame(g.animals[0].anim, Motion::Left), 2);
        g.animals[0].target = Some(vec2(600., 300.));
        g.update(0.1, &mut p);
        assert_eq!(Kind::Chicken.anim_frame(g.animals[0].anim, Motion::Left), 4);
        let pos = g.animals[0].pos;
        g.animals[0].target = Some(pos + vec2(100., -100.));
        g.update(0.1, &mut p);
        assert_eq!(g.animals[0].anim, 0., "right -> up-right");
        g.update(0.08, &mut p);
        assert_eq!(Kind::Chicken.anim_frame(g.animals[0].anim, Motion::UpLeft), 2);
    }

    #[test]
    fn pet_spawn_and_eat_exit_start_at_frame_zero() {
        let mut p = Profile::new();
        let mut g = Game::new(0, false, &p);
        g.stage = GameStage::Playing;
        g.animals.clear();
        for kind in Kind::ALL {
            g.spawn_animal(kind, true);
            assert_eq!(g.animals.last().unwrap().anim, 0., "{kind:?}");
        }
        g.animals.truncate(1);
        let a = &mut g.animals[0];
        a.pos = vec2(400., 300.);
        a.action = PetAction::FindEat;
        a.target = Some(a.pos);
        a.eating_grass = Some(0);
        a.anim = 0.45;
        g.grass_tufts.push(GrassTuft { pos: a.pos, value: 2.0, show: 2.0, growing: false });
        g.update(0.1, &mut p);
        assert_eq!((g.animals[0].action, g.animals[0].eat_t), (PetAction::Eat, 0.));
        g.update(1.5, &mut p);
        assert_eq!((g.animals[0].action, g.animals[0].anim), (PetAction::Normal, 0.));
        g.animals[0].life = 0.01;
        g.grass_tufts.clear();
        g.update(0.1, &mut p);
        assert_eq!((g.animals[0].action, g.animals[0].death_t), (PetAction::Dead, 0.));
    }

    #[test]
    fn bear_idle_animation_advances_and_does_not_chase_animals() {
        // cBear has no chase task (only 0x481800 falling and 0x480230
        // landing/bounce): an animal outside CollisionRadius=30 is ignored
        // and the bear stays in place playing its idle animation.
        let mut p = Profile::new();
        let mut g = Game::new(0, false, &p);
        g.stage = GameStage::Playing;
        g.animals.clear();
        g.spawn_bear(1);
        g.bears[0].pos = vec2(200., 300.);
        g.bears[0].arrival_age = 10.;
        g.update(0.2, &mut p);
        assert_eq!(g.bears[0].anim, 0.2);
        g.spawn_animal(Kind::Chicken, true);
        g.animals[0].pos = vec2(500., 300.);
        g.animals[0].target = Some(vec2(550., 300.));
        g.update(2.0, &mut p);
        assert_eq!(g.bears[0].anim, 2.2);
        assert_eq!(g.bears[0].pos, vec2(200., 300.));
        assert!(g.animals[0].alive());
    }

    #[test]
    fn pack_movement_and_mirroring() {
        use Motion::*;
        for (x, y, motion, flip) in [
            (0.,0.,Idle,false), (0.,-1.,Up,false), (0.,1.,Down,false),
            (-1.,0.,Left,false), (1.,0.,Left,true), (-1.,-1.,UpLeft,false),
            (1.,-1.,UpLeft,true), (-1.,1.,DownLeft,false), (1.,1.,DownLeft,true),
        ] {
            assert_eq!(Motion::facing(vec2(x,y)), (motion,flip));
        }
        for (k, durations) in [
            (Kind::Chicken,[0.7,0.6,0.7,0.7,0.7]), (Kind::Cow,[1.2,1.5,1.7,1.5,1.2]),
            (Kind::Cat,[1.5,1.2,1.,1.2,1.5]), (Kind::Pig,[1.;5]),
            (Kind::Dog,[1.;5]), (Kind::Ostrich,[1.;5]),
        ] {
            for (m,d) in [Up,UpLeft,Left,DownLeft,Down].into_iter().zip(durations) {
                for i in 0..32 {
                    assert_eq!(k.anim_frame((i as f32 + 0.5)*d/16.,m), i%16, "{k:?} {m:?}");
                }
            }
        }
        assert_eq!(Bear::animation(0, Left), (100.,4.,4.,0.8));
        assert_eq!(Bear::animation(1, UpLeft), (128.,4.,4.,0.9));
        assert_eq!(Bear::animation(2, Down), (162.,3.,6.,1.));
        assert_eq!(Bear::animation(3, Idle), (160.,3.,6.,1.));
    }

    #[test]
    fn upgraded_helper_art_uses_independent_levels_and_xml_grids() {
        let mut p = Profile::new();
        for (dog,cat,ds,cs) in [(0,3,75.,90.),(1,2,96.,100.),(2,1,95.,90.),(3,0,90.,78.)] {
            p.upgrades[5] = dog;
            p.upgrades[6] = cat;
            let d = Kind::Dog.art(&p);
            let c = Kind::Cat.art(&p);
            assert_eq!((d.level,d.size), (dog,ds));
            assert_eq!((c.level,c.size), (cat,cs));
            assert_eq!((d.cols,d.rows), if dog < 2 {(3.,6.)} else {(4.,4.)});
            assert_eq!((c.cols,c.rows), if cat == 0 {(3.,6.)} else {(4.,4.)});
            assert_eq!(Kind::Chicken.art(&p).level, 0);
        }
    }

    #[test]
    fn upgraded_helper_motion_cycles_match_all_xml_states() {
        for (kind, level, periods) in [
            (Kind::Dog,1,[2.,2.2,2.1,2.,2.1,2.2]),
            (Kind::Dog,2,[1.,2.6,2.5,2.4,2.5,2.6]),
            (Kind::Dog,3,[1.,2.6,2.5,2.4,2.5,2.6]),
            (Kind::Cat,1,[1.,1.5,1.2,1.,1.2,1.5]),
            (Kind::Cat,2,[1.,1.5,1.2,1.,1.2,1.5]),
            (Kind::Cat,3,[1.,1.,1.2,1.,1.2,1.]),
        ] {
            for (m,period) in [Motion::Idle,Motion::Up,Motion::UpLeft,Motion::Left,
                               Motion::DownLeft,Motion::Down].into_iter().zip(periods) {
                for i in 0..32 {
                    assert_eq!(kind.level_frame(level,(i as f32 + 0.5)*period/16.,m),
                               i%16,"{kind:?}{level} {m:?}");
                }
            }
        }
    }

    #[test]
    fn upgraded_helper_sheets_have_xml_dimensions() {
        for (name,w,h) in [("Dog1",288,576),("Dog2",380,380),("Dog3",360,360),
                            ("Cat1",360,360),("Cat2",400,400),("Cat3",360,360)] {
            for dir in ["up","up_left","left","down_left","down"] {
                let path = format!("assets/Game_Pets_{name}_{dir}.png");
                let bytes = std::fs::read(&path).unwrap_or_default();
                assert!(bytes.len() > 24, "missing {path}");
                assert_eq!(u32::from_be_bytes(bytes[16..20].try_into().unwrap()),w,"{path}");
                assert_eq!(u32::from_be_bytes(bytes[20..24].try_into().unwrap()),h,"{path}");
            }
        }
    }

    #[test]
    fn house_click_starts_production_from_depot_like_exe() {
        let mut p = Profile::new();
        let mut g = Game::new(0, false, &p);
        g.stage = GameStage::Playing;
        g.houses.clear();
        g.houses.push(House { kind: HouseKind::Cake, spot: 0, level: 0,
            batch_size: 0, progress: 0.0, drop: 0.0, anim: 0.0, overload: 150.0,
            overload_idle_t: 0.5, overload_boost: false, finishing: false, clicks: 0 });
        g.depot.insert(Prod::DriedEggs, 2);
        let pos = SPOTS[0];
        field_click(&mut g, &p, pos, None);
        // ProductionNum = 1 at Up0; one DriedEggs consumed.
        assert_eq!(g.houses[0].batch_size, 1);
        assert_eq!(g.depot.get(&Prod::DriedEggs), Some(&1));
        // Level 2 needs ProductionNum=3; only partial 1 left starts a batch of 1.
        g.houses[0].level = 2;
        g.houses[0].batch_size = 0;
        field_click(&mut g, &p, pos, None);
        assert_eq!(g.houses[0].batch_size, 1);
        assert!(!g.depot.contains_key(&Prod::DriedEggs));
        // No inputs: click only selects the house for the upgrade panel.
        g.houses[0].batch_size = 0;
        field_click(&mut g, &p, pos, None);
        assert_eq!(g.selected_house, Some(0));
        g.update(0.1, &mut p);
        assert_eq!(g.houses[0].batch_size, 0, "current stored-input auto-start path stays intact");
    }

    #[test]
    fn rapid_house_clicks_speed_up_production_and_animation() {
        let mut p = Profile::new();
        let mut g = Game::new(0, false, &p);
        g.stage = GameStage::Playing;
        g.houses.clear();
        g.houses.push(House { kind: HouseKind::Cake, spot: 0, level: 0,
            batch_size: 1, progress: 0.0, drop: 0.0, anim: 0.0, overload: 150.0,
            overload_idle_t: 0.5, overload_boost: false, finishing: false, clicks: 0 });
        // 0x460855..0x460874 with loadUpgrade 0x45e79f scaling:
        // DeltaTimePart = 0.25 * MaxProductionTime(15) / ClicksNum(50) = 0.075.
        // First click after the initial 0.5 s gap does not enable the boost.
        assert!(!g.overload_house(0));
        assert!(!g.houses[0].overload_boost);
        assert!((g.houses[0].progress - 0.075).abs() < 1e-5);
        assert_eq!(g.houses[0].clicks, 1);
        // Progress advances by real dt even while the boost is active.
        g.update(0.2, &mut p);
        assert!((g.houses[0].progress - 0.275).abs() < 1e-5);
        assert!((g.houses[0].anim - 0.2).abs() < 1e-5);
        // Second click inside OverloadLastClickTimeMax=0.5 enables 1.5x for
        // the animation only; the click still adds 0.075 to progress.
        assert!(!g.overload_house(0));
        assert!(g.houses[0].overload_boost);
        assert!((g.houses[0].progress - 0.35).abs() < 1e-5);
        g.update(0.2, &mut p);
        assert!((g.houses[0].progress - 0.55).abs() < 1e-5);
        assert!((g.houses[0].anim - (0.2 + 0.3)).abs() < 1e-5);
        // The boost ends once 0.5 s passed since the last click (>= 0.5).
        // This frame still uses boosted animation (0.5+0.4*1.5=1.1 -> 0.4
        // after looping wrap 0x5384b0); progress uses real dt 0.4.
        g.update(0.4, &mut p);
        assert!(!g.houses[0].overload_boost);
        assert!((g.houses[0].progress - 0.95).abs() < 1e-5);
        assert!((g.houses[0].anim - 0.4).abs() < 1e-4, "anim {}", g.houses[0].anim);
        g.update(0.1, &mut p);
        assert!((g.houses[0].progress - 1.05).abs() < 1e-5);
        assert!((g.houses[0].anim - 0.5).abs() < 1e-4);
    }

    #[test]
    fn exe_house_finishing_waits_for_animation_end() {
        let mut p = Profile::new();
        let mut g = Game::new(0, false, &p);
        g.stage = GameStage::Playing;
        g.houses.clear();
        g.products.clear();
        g.houses.push(House { kind: HouseKind::Cake, spot: 0, level: 0,
            batch_size: 1, progress: 14.95, drop: 0.0, anim: 0.0, overload: 150.0,
            overload_idle_t: 0.5, overload_boost: false, finishing: false, clicks: 0 });
        // 0x45f2e2: completion is strict progress > MaxProductionTime (15 s);
        // exceeding clamps to 15 and clears anim_loop (house+0x3c).
        g.update(0.1, &mut p);
        assert!((g.houses[0].progress - 15.0).abs() < 1e-5);
        assert!(g.houses[0].finishing);
        assert!(g.products.is_empty(), "output waits for the animation to end");
        // Animation runs to anim_length 0.7 s, clamped when loop is off
        // (0x5384b0), then finishProduce triggers on the next frame equality.
        g.update(0.5, &mut p);
        assert!((g.houses[0].anim - 0.6).abs() < 1e-4);
        assert!(g.products.is_empty());
        g.update(0.2, &mut p);
        assert!((g.houses[0].anim - 0.7).abs() < 1e-4);
        assert!(g.products.is_empty(), "clamped this frame, finishes next frame");
        g.update(0.01, &mut p);
        assert_eq!(g.houses[0].batch_size, 0);
        assert_eq!(g.houses[0].progress, 0.0);
        assert_eq!(g.houses[0].anim, 0.0);
        assert!(g.products.iter().any(|pr| pr.prod == Prod::Cake), "finishProduce spawns Cake");
        // Idle houses reset to frame 0 (0x45f33b setFrame(0) via 0x53b800).
        g.products.clear();
        g.houses[0].anim = 0.5;
        g.update(0.01, &mut p);
        assert_eq!(g.houses[0].anim, 0.0);
    }

    #[test]
    fn exe_airplane_flight_horse_period_and_import_drop() {
        // 0x4e2aa0: full trip = HorsePeriod (20 s Up0), half outbound along
        // Minimap FarmPos 630 -> MarketPos 775, half return; cargo drops at end.
        let mut p = Profile::new();
        let mut g = Game::new(12, false, &p);
        g.stage = GameStage::Playing;
        g.money = 100;
        g.plane_panel = true;
        assert!(g.avia_add(Prod::Flour, 6)); // boxes (5) + (1)
        assert_eq!(g.avia_debt(), 60);
        assert!(g.avia_dispatch());
        assert_eq!(g.avia_booking, vec![(Prod::Flour, 5), (Prod::Flour, 1)]);
        assert_eq!(g.avia_x, 630.0);
        g.update(9.99, &mut p);
        assert_eq!(g.avia_flight, 1);
        assert!(g.avia_x < 775.0 && g.avia_x > 773.0, "x {}", g.avia_x);
        g.update(0.02, &mut p);
        assert_eq!(g.avia_flight, 2); // turn at market
        assert_eq!(g.avia_x, 775.0);
        g.update(9.95, &mut p);
        assert_eq!(g.avia_flight, 2);
        assert!(g.falling_cargo.is_empty(), "cargo drops only at full HorsePeriod");
        g.update(0.06, &mut p); // total > 20 s HorsePeriod
        assert_eq!(g.avia_flight, 0);
        assert_eq!(g.avia_x, 630.0);
        assert_eq!(g.falling_cargo.len(), 6);
        for c in &g.falling_cargo {
            let target = vec2(c.x, c.target_y);
            assert!(in_moving_zone(target), "{target:?}");
            let start_h = c.target_y - c.y;
            assert!(start_h >= 299.9 && start_h <= 400.1, "start height {start_h}");
            // FallingTime 4..5 => speed 300/t (60..75 px/s); start 300..400,
            // target HeightOffset(Flour)=15.
            assert!(c.dur >= (299.9 - 15.0) / 75.0 - 0.01 && c.dur <= (400.1 - 15.0) / 60.0 + 0.01,
                "dur {}", c.dur);
        }
        // Up1: HorsePeriod=15, ScatteringRadius=100. Units of one (prod,count)
        // pair scatter around one base point within radius 100 (pairwise <=200)
        // and are clamped into MovingZone.
        let mut p1 = Profile::new();
        p1.upgrades[4] = 1;
        assert_eq!((p1.upgrades[4], PLANE_SCATTER[1]), (1, 100.0));
        let mut g1 = Game::new(12, false, &p1);
        g1.stage = GameStage::Playing;
        g1.money = 100;
        assert!(g1.avia_add(Prod::Flour, 3));
        assert!(g1.avia_dispatch());
        let mut guard = 0;
        while g1.avia_flight != 0 && guard < 3000 { g1.update(0.01, &mut p1); guard += 1; }
        assert_eq!(g1.falling_cargo.len(), 3);
        let pts: Vec<Vec2> = g1.falling_cargo.iter().map(|c| vec2(c.x, c.target_y)).collect();
        for &q in &pts { assert!(in_moving_zone(q), "{q:?}"); }
        for i in 0..pts.len() { for j in 0..i {
            assert!(pts[i].distance(pts[j]) <= 200.001, "scatter dist {}", pts[i].distance(pts[j]));
        }}
        // Exact Up1 flight period: 7.5 s outbound + 7.5 s return.
        let mut g2 = Game::new(12, false, &p1);
        g2.stage = GameStage::Playing; g2.money = 100;
        assert!(g2.avia_add(Prod::Flour, 1) && g2.avia_dispatch());
        g2.update(7.49, &mut p1); assert_eq!(g2.avia_flight, 1);
        g2.update(0.02, &mut p1); assert_eq!(g2.avia_flight, 2);
        g2.update(7.45, &mut p1); assert_eq!(g2.avia_flight, 2); assert!(g2.falling_cargo.is_empty());
        g2.update(0.06, &mut p1); assert_eq!(g2.avia_flight, 0); assert_eq!(g2.falling_cargo.len(), 1);
    }

    #[test]
    fn exe_truck_trip_credits_money_on_return_after_full_horse_period() {
        // 0x4eb8c0: trip timer runs 0..HorsePeriod; outbound path in the first
        // half, return path in the second half, money [item+0x230] is credited
        // only when the timer reaches the full HorsePeriod.
        let mut p = Profile::new();
        let mut g = Game::new(0, false, &p);
        g.stage = GameStage::Playing;
        g.animals.clear();
        g.houses.clear();
        g.products.clear();
        g.depot.insert(Prod::Milk, 2);
        g.load.insert(Prod::Milk, 2);
        let v = g.load_value();
        assert!(v > 0);
        let money0 = g.money;
        dispatch_truck(&mut g, &p);
        assert_eq!(g.car_pending, v);
        assert_eq!(g.car_state, CarState::Away);
        assert_eq!(g.car_period, 20.0); // Car.xml Up0 HorsePeriod=20
        assert_eq!(g.car_timer, 20.0);
        // First half outbound: still Away, no payout yet.
        g.update(9.9, &mut p);
        assert_eq!(g.car_state, CarState::Away);
        assert_eq!(g.money, money0);
        // Crossing period*0.5 switches to the return path only.
        g.update(0.2, &mut p);
        assert_eq!(g.car_state, CarState::Returning);
        assert_eq!(g.money, money0);
        assert_eq!(g.car_pending, v);
        // Still returning just before the full period: money not credited.
        g.update(9.8, &mut p);
        assert_eq!(g.car_state, CarState::Returning);
        assert_eq!(g.money, money0);
        // Full HorsePeriod elapsed: trip completes, money is credited.
        g.update(0.2, &mut p);
        assert_eq!(g.car_state, CarState::Parked);
        assert_eq!(g.car_pending, 0);
        assert_eq!(g.money, money0 + v);
        assert_eq!(g.money_earned, v);
        assert!(g.sfx.iter().all(|s| !matches!(s, Sfx::AutoWater)));
    }

    #[test]
    fn exe_house_click_cap_and_scaled_delta_per_level() {
        // loadUpgrade 0x45e79f: delta = raw * MaxProductionTime / ClicksNum(50).
        let cases: [(u8, f32, f32); 5] = [
            (0, 0.25, 0.075), (1, 0.3, 0.084), (2, 0.5, 0.13),
            (3, 0.7, 0.154), (4, 1.0, 0.16),
        ];
        let p = Profile::new();
        for (lvl, raw, delta) in cases {
            let mut g = Game::new(0, false, &p);
            g.stage = GameStage::Playing;
            g.houses.clear();
            g.houses.push(House { kind: HouseKind::Cake, spot: 0, level: lvl,
                batch_size: 1, progress: 0.0, drop: 0.0, anim: 0.0, overload: 150.0,
                overload_idle_t: 0.5, overload_boost: false, finishing: false, clicks: 0 });
            assert_eq!(HouseKind::Cake.overload_params(lvl).0, raw);
            assert!(!g.overload_house(0));
            assert!((g.houses[0].progress - delta).abs() < 1e-5,
                "level {lvl}: {}", g.houses[0].progress);
        }
        // Up4 production times differ by kind: Meat=7 (0.14), FlouryCake=7.5 (0.15).
        for (kind, time, delta) in [(HouseKind::Meat, 7.0, 0.14), (HouseKind::FlouryCake, 7.5, 0.15)] {
            let mut g = Game::new(0, false, &p);
            g.stage = GameStage::Playing;
            g.houses.clear();
            g.houses.push(House { kind, spot: 0, level: 4,
                batch_size: 1, progress: 0.0, drop: 0.0, anim: 0.0, overload: 150.0,
                overload_idle_t: 0.5, overload_boost: false, finishing: false, clicks: 0 });
            assert_eq!(kind.prod_time(4), time);
            g.overload_house(0);
            assert!((g.houses[0].progress - delta).abs() < 1e-5);
        }
        // ClicksNum=50 cap: 50 busy clicks per batch, 51st is ignored entirely.
        let mut g = Game::new(0, false, &p);
        g.stage = GameStage::Playing;
        g.houses.clear();
        g.houses.push(House { kind: HouseKind::Cake, spot: 0, level: 0,
            batch_size: 1, progress: 0.0, drop: 0.0, anim: 0.0, overload: 150.0,
            overload_idle_t: 0.5, overload_boost: false, finishing: false, clicks: 0 });
        for _ in 0..50 { assert!(!g.overload_house(0)); }
        assert_eq!(g.houses[0].clicks, 50);
        assert_eq!(g.houses[0].overload, 100.0);
        let prog = g.houses[0].progress;
        assert!(!g.overload_house(0));
        assert_eq!(g.houses[0].clicks, 50);
        assert_eq!(g.houses[0].progress, prog);
        assert_eq!(g.houses[0].overload, 100.0);
    }

    #[test]
    fn all_house_recipes_match_exe_constructors() {
        // c*House constructors write +0x2d0 (input1), +0x2d4 (input2 or 27
        // = none) and +0x2d8 (output) using cGame::eProductionType ids.
        use HouseKind as H;
        use Prod as P;
        let cases: [(HouseKind, &[Prod], Prod); 12] = [
            (H::DriedEggs, &[P::Egg], P::DriedEggs),
            (H::Cake, &[P::DriedEggs], P::Cake),
            (H::FlouryCake, &[P::Cake, P::Flour], P::FlouryCake),
            (H::Meat, &[P::Meat], P::Sirloin),
            (H::MeatSpice, &[P::Sirloin], P::Bacon),
            (H::MeatPacket, &[P::Bacon, P::MeatPack], P::Packet),
            (H::SourCream, &[P::Milk], P::SourCream),
            (H::Butter, &[P::SourCream], P::Butter),
            (H::Cheese, &[P::Butter, P::CheeseFerment], P::Cheese),
            (H::Fan, &[P::Plume], P::Fan),
            (H::PlumedHat, &[P::Fan, P::Hat], P::PlumedHat),
            (H::CarnivalDress, &[P::PlumedHat, P::Textile], P::CarnivalDress),
        ];
        for (kind, inputs, output) in cases {
            assert_eq!(kind.inputs(), inputs, "{kind:?} inputs");
            assert_eq!(kind.output(), output, "{kind:?} output");
        }
    }

    #[test]
    fn all_house_prod_times_match_pack_upgrades() {
        use HouseKind::*;
        let expected: [(HouseKind, [f32; 5]); 12] = [
            (Butter, [15., 14., 13., 11., 8.]),
            (Cake, [15., 14., 13., 11., 8.]),
            (CarnivalDress, [15., 14., 13., 11., 8.]),
            (Cheese, [15., 14., 13., 11., 8.]),
            (DriedEggs, [15., 14., 13., 11., 8.]),
            (Fan, [15., 14., 13., 11., 7.5]),
            (FlouryCake, [15., 14., 13., 11., 7.5]),
            (Meat, [15., 14., 13., 11., 7.]),
            (MeatPacket, [15., 14., 13., 11., 7.5]),
            (MeatSpice, [15., 14., 13., 11., 7.5]),
            (PlumedHat, [15., 14., 13., 11., 7.5]),
            (SourCream, [15., 14., 13., 11., 7.5]),
        ];
        for (kind, times) in expected {
            for lvl in 0..=4u8 {
                assert_eq!(kind.prod_time(lvl), times[lvl as usize], "{kind:?} up{lvl}");
            }
        }
    }

    #[test]
    fn house_and_pet_fall_delay_use_game_xml_ranges() {
        // Game.xml: HousesFallDelay="0 2", PetFallDelay="1 3".
        let mut p = Profile::new();
        let mut g = Game::new(0, false, &p);
        g.stage = GameStage::Playing;
        g.animals.clear();
        let mut pmin = f32::INFINITY;
        let mut pmax = f32::NEG_INFINITY;
        for _ in 0..2000 {
            g.spawn_animal(Kind::Chicken, false);
            let d = g.animals.last().unwrap().drop;
            assert!((1.0..3.0).contains(&d), "pet delay {d}");
            pmin = pmin.min(d);
            pmax = pmax.max(d);
        }
        assert!(pmin < 1.2 && pmax > 2.8, "uniform 1..3: {pmin}..{pmax}");
        let level = LEVELS90.iter().position(|d| !d.houses_pre.is_empty())
            .expect("a level with prebuilt houses");
        let mut hmin = f32::INFINITY;
        let mut hmax = f32::NEG_INFINITY;
        for _ in 0..400 {
            let g = Game::new(level, false, &p);
            for h in &g.houses {
                assert!((0.0..2.0).contains(&h.drop), "house delay {}", h.drop);
                hmin = hmin.min(h.drop);
                hmax = hmax.max(h.drop);
            }
        }
        assert!(hmin < 0.2 && hmax > 1.8, "uniform 0..2: {hmin}..{hmax}");
    }

    #[test]
    fn pack_pet_sheet_dimensions() {
        for (folder, width, height) in [
            ("Chicken",256,256), ("Pig",448,448), ("Cow",450,900), ("Ostrich",450,900),
            ("Dog0",225,450), ("Cat0",234,468), ("Bear0Panda",400,400), ("Bear1Brown",512,512),
            ("Bear2Grizzly",486,972), ("Bear3White",480,960),
        ] {
            let mut states = vec!["left","up","down","up_left","down_left"];
            match folder {
                "Chicken" | "Pig" | "Cow" | "Ostrich" => states.extend(["eat","death"]),
                "Dog0" => states.push("gaw"),
                _ => {}
            }
            for state in states {
                let path = format!("assets/Game_Pets_{folder}_{state}.png");
                let png = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
                assert_eq!(&png[12..16], b"IHDR", "{path}");
                let w = u32::from_be_bytes(png[16..20].try_into().unwrap());
                let h = u32::from_be_bytes(png[20..24].try_into().unwrap());
                assert_eq!((w,h), (width,height), "{path}");
            }
        }
    }

    #[test]
    fn awards_15_to_18_ignore_unrelated_profile_stats() {
        let mut p = Profile::new();
        p.gold_count = 7;
        p.stars_earned_total = 500;
        p.completed[..45].fill(true);
        for i in 15..=18 { assert!(!award_unlocked(i, &p), "award {i}"); }
    }

    #[test]
    fn award_15_first_completion_is_new_record_and_replay_needs_improvement() {
        let mut first = Profile::new();
        let mut fg = Game::new(0, false, &first);
        fg.stage = GameStage::Playing;
        fg.time = 2000.; // bronze still sets the first best time
        fg.finish_level(&mut first);
        assert_eq!(first.best[0], Some(2000.));
        // Results panel is counting (0x412930 +0x1de==0): no award yet.
        assert_eq!(fg.new_award, None, "results sequence blocks award checks");
        fg.update(results::COUNT_SECS, &mut first);
        assert_eq!(fg.new_award, Some(5), "lowest eligible rule (time > 1800) first");
        assert!(!first.awards[15], "award 15 waits for popup 5 to close");
        fg.new_award = None;
        check_all_awards(&fg, &mut first);
        assert!(first.awards[15]);
        assert!(first.awards[5]);
        for (time, earned) in [(40., false), (41., false), (39., true), (75., true)] {
            let mut p = Profile::new();
            p.best[0] = Some(if time == 75. { 80. } else { 40. });
            let mut g = Game::new(0, false, &p);
            g.time = time;
            g.finish_level(&mut p);
            g.update(results::COUNT_SECS, &mut p);
            assert_eq!(p.awards[15], earned, "time {time}");
        }
    }

    #[test]
    fn awards_16_and_18_count_harvested_products_and_overloads() {
        let mut p = Profile::new();
        let mut g = Game::new(12, false, &p);
        g.stage = GameStage::Playing;
        p.products_dispatched = 1000; // sales are not harvested products
        p.products_harvested = 299;
        p.destroyed_houses = 1;
        check_all_awards(&g, &mut p);
        assert!(!p.awards[16] && !p.awards[18]);
        g.mark_harvest();
        assert_eq!(g.products_harvested, 1);
        check_all_awards(&g, &mut p);
        assert!(p.awards[16]);
        g.destroyed_houses_level = 1;
        g.finish_level(&mut p);
        assert_eq!(p.products_harvested, 300);
        assert_eq!(p.destroyed_houses, 2);
        // finish_level awards one popup at a time (15 first as new record);
        // closing popups lets 18 appear.
        g.new_award = None;
        check_all_awards(&g, &mut p);
        assert!(p.awards[18]);

        let mut endless = Game::new(0, true, &Profile::new());
        endless.mark_harvest();
        assert_eq!(endless.products_harvested, 0);
    }

    #[test]
    fn all_house_kinds_have_five_upgrade_stages_from_pack() {
        for kind in HouseKind::ALL {
            assert_eq!(kind.max_level(), 4, "{kind:?}");
            for lvl in 0..=4u8 {
                let path = format!("assets/Game_Houses_{}_{:02}.png", kind.folder(), lvl + 1);
                assert!(std::fs::metadata(&path).map(|m| m.len() > 24).unwrap_or(false), "missing {path}");
            }
        }
    }

    #[test]
    fn award_11_counts_banked_remaining_money_not_sales() {
        let mut p = Profile::new();
        p.money_earned_total = 2_000_000;
        let mut g = Game::new(0, false, &p);
        g.stage = GameStage::Playing;
        g.money = 100;
        g.finish_level(&mut p);
        g.update(results::COUNT_SECS, &mut p);
        assert_eq!(p.banked_money, 100);
        assert!(!p.awards[11], "sales alone do not count");

        let mut p2 = Profile::new();
        let mut g2 = Game::new(0, false, &p2);
        g2.stage = GameStage::Playing;
        g2.money = 1_000_000;
        g2.finish_level(&mut p2);
        g2.update(results::COUNT_SECS, &mut p2);
        assert_eq!(p2.banked_money, 1_000_000);
        assert!(p2.awards[11]);
        assert_eq!(p2.money_earned_total, 0);
    }

    #[test]
    fn endless_mode_does_not_unlock_campaign_only_awards() {
        let mut p = Profile::new();
        p.upgrades = [3; 7];
        p.house_upgrades = [5; 12];
        p.products_harvested = 300;
        p.destroyed_houses = 2;
        p.no_pets_lost.fill(true);
        let mut g = Game::new(5, true, &p);
        g.stage = GameStage::Playing;
        g.time = 2000.;
        g.air_catches = 7;
        g.products_harvested = 10;
        check_all_awards(&g, &mut p);
        for i in [4, 5, 16, 17, 18] {
            assert!(!p.awards[i], "award {i} must not unlock in Endless");
        }
        g.endless = false;
        check_all_awards(&g, &mut p);
        for i in [4, 5, 16, 17, 18] {
            assert!(p.awards[i], "award {i} must unlock in campaign");
        }
    }

    #[test]
    fn award_10_requires_complex_level_number_above_five() {
        for (level, expected) in [(4, false), (5, true), (89, true)] {
            let mut p = Profile::new();
            let mut g = Game::new(level, false, &p);
            g.stage = GameStage::Playing;
            g.finish_level(&mut p);
            g.update(results::COUNT_SECS, &mut p);
            assert_eq!(p.awards[10], expected, "level index {level}");
        }
        let mut p = Profile::new();
        let mut g = Game::new(5, false, &p);
        g.stage = GameStage::Playing;
        g.used_hint = true;
        g.finish_level(&mut p);
        g.update(results::COUNT_SECS, &mut p);
        assert!(!p.awards[10]);
    }

    #[test]
    fn award_9_requires_every_spawned_bear_caught_by_dogs_without_clicks() {
        let mut p = Profile::new();
        let mut g = Game::new(2, false, &p);
        g.stage = GameStage::Playing;
        g.animals.clear();
        g.spawn_animal(Kind::Dog, true);
        g.insert_bear(0, vec2(300., 300.), 0., Bear::fall_duration(0));
        g.insert_bear(0, vec2(300., 300.), 0., Bear::fall_duration(0));
        assert_eq!(g.bears_spawned, 2);
        g.bears_scared = 1;
        g.bears.clear();
        g.finish_level(&mut p);
        assert!(!p.awards[9], "one of two bears was not caught by a dog");
        assert_eq!(p.dog_catch_bear_levels, 0);

        // Dog1/Dog2 only scare bears away: game+0x65c (Dog3 catchBear) stays
        // 0, so award 9 must NOT be granted even if all bears were scared.
        let mut p_scared = Profile::new();
        let mut g_scared = Game::new(2, false, &p_scared);
        g_scared.stage = GameStage::Playing;
        g_scared.bears_spawned = 2;
        g_scared.bears_scared = 2;
        g_scared.finish_level(&mut p_scared);
        assert!(!p_scared.awards[9], "scaring away is not catchBear (0x4867c9)");

        let mut p2 = Profile::new();
        let mut g2 = Game::new(2, false, &p2);
        g2.stage = GameStage::Playing;
        g2.bears_spawned = 2;
        g2.bears_dog_caught = 2;
        g2.finish_level(&mut p2);
        g2.update(results::COUNT_SECS, &mut p2);
        // Award 8 (bear fell, no clicks) is lower index and shown first.
        assert_eq!(g2.new_award, Some(8));
        g2.new_award = None;
        check_all_awards(&g2, &mut p2);
        assert!(p2.awards[9]);

        let mut p3 = Profile::new();
        let mut g3 = Game::new(2, false, &p3);
        g3.stage = GameStage::Playing;
        g3.bears_spawned = 1;
        g3.bears_dog_caught = 1;
        g3.without_bear_click = false;
        g3.finish_level(&mut p3);
        assert!(!p3.awards[9], "clicking bears is not allowed");
    }

    #[test]
    fn award_6_counts_no_death_completions_including_replays() {
        let mut p = Profile::new();
        for _ in 0..9 {
            let mut g = Game::new(0, false, &p);
            g.stage = GameStage::Playing;
            g.finish_level(&mut p);
        }
        assert_eq!(p.no_death_levels, 9);
        assert!(!p.awards[6]);
        let mut bad = Game::new(0, false, &p);
        bad.stage = GameStage::Playing;
        bad.pets_lost = true;
        bad.finish_level(&mut p);
        assert_eq!(p.no_death_levels, 9, "a loss does not count");
        assert!(!p.awards[6]);
        let mut g = Game::new(0, false, &p);
        g.stage = GameStage::Playing;
        g.finish_level(&mut p);
        g.update(results::COUNT_SECS, &mut p);
        assert_eq!(p.no_death_levels, 10);
        assert!(p.awards[6]);
    }

    #[test]
    fn award_6_no_death_excludes_bear_destroyed_products() {
        // cBearDestroying::bearDestroy 0x401ca8 increments game+0x658 even
        // when only a field product is destroyed; 0x431c20 then skips the
        // no-death stat. pets_lost stays false in that case.
        let mut p = Profile::new();
        let mut g = Game::new(2, false, &p);
        g.stage = GameStage::Playing;
        g.animals.clear();
        g.spawn_bear(0);
        g.bears[0].pos = vec2(300., 300.);
        g.bears[0].fall_delay = 0.;
        g.bears[0].arrival_age = 10.;
        g.bears[0].eat_timer = 0.5;
        g.bears[0].spawn_time = g.time;
        let ppos = vec2(310., 300.);
        g.products.push(Product { prod: Prod::Egg, pos: ppos, age: 0.,
            flying: None, from: ppos, dest: Dest::Depot });
        g.update(0.01, &mut p);
        assert!(g.products.is_empty());
        assert!(!g.pets_lost);
        assert!(g.bear_destroyed_any);
        g.finish_level(&mut p);
        assert_eq!(p.no_death_levels, 0, "bear-eaten product blocks award 6 counter");
        let mut g2 = Game::new(2, false, &p);
        g2.animals.clear();
        g2.stage = GameStage::Playing;
        g2.finish_level(&mut p);
        assert_eq!(p.no_death_levels, 1);
    }

    #[test]
    fn award_8_requires_fallen_bear_and_no_product_or_bear_clicks() {
        for (spawned, product_click, bear_click, expected) in [
            (0, false, false, false),
            (1, false, false, true),
            (1, true, false, false),
            (1, false, true, false),
        ] {
            let mut p = Profile::new();
            let mut g = Game::new(2, false, &p);
            g.stage = GameStage::Playing;
            g.bears_spawned = spawned;
            g.without_click = !product_click;
            g.without_bear_click = !bear_click;
            g.finish_level(&mut p);
            g.update(results::COUNT_SECS, &mut p);
            assert_eq!(p.awards[8], expected,
                "spawned={spawned} product_click={product_click} bear_click={bear_click}");
            assert_eq!(p.no_click_bear_levels, i32::from(expected));
        }
    }

    #[test]
    fn medals_require_time_strictly_below_threshold() {
        let p = Profile::new();
        let mut g = Game::new(0, false, &p);
        let (gold, silver) = { let d = g.def(); (d.gold, d.silver) };
        g.time = gold;
        assert_eq!(g.stars_earned().1, "SILVER", "equality with gold is not gold");
        g.time = silver;
        assert_eq!(g.stars_earned().1, "BRONZE", "equality with silver is not silver");
        g.time = gold - 0.001;
        assert_eq!(g.stars_earned().1, "GOLD");
        g.time = silver - 0.001;
        assert_eq!(g.stars_earned().1, "SILVER");
    }

    #[test]
    fn award_12_checks_all_16_endless_levels_not_placement_or_opening() {
        let mut p = Profile::new();
        let mut g = Game::new(0, true, &p);
        g.stage = GameStage::Playing;
        // Paying the star opening only leaves levels at 0 and must not count.
        for slot in 0..16 { g.endless_stars = 1_000_000; assert!(g.buy_endless_star(slot)); }
        check_all_awards(&g, &mut p);
        assert!(!p.awards[12]);
        g.star_tools = [3; 4];
        g.star_houses = [4; 12];
        g.houses.clear();
        check_all_awards(&g, &mut p);
        assert!(p.awards[12], "all 16 levels maxed counts even with no placed houses");
    }

    #[test]
    fn award_7_requires_open_market_full_depot_and_four_farm_animals() {
        let build = |kinds: &[Kind], drop_cage4: bool| -> Game {
            let mut g = Game::new(12, false, &Profile::new());
            g.stage = GameStage::Playing;
            for pr in [Prod::Egg, Prod::DriedEggs, Prod::Cake, Prod::FlouryCake, Prod::Meat,
                Prod::Sirloin, Prod::Bacon, Prod::Packet, Prod::Milk, Prod::SourCream,
                Prod::Butter, Prod::Cheese, Prod::Plume, Prod::Fan, Prod::PlumedHat,
                Prod::CarnivalDress, Prod::Flour, Prod::MeatPack, Prod::CheeseFerment,
                Prod::Hat, Prod::Textile] {
                g.depot.insert(pr, 1);
            }
            for n in 1..=4 {
                if !(drop_cage4 && n == 4) { g.depot.insert(Prod::CagedBear(n), 1); }
            }
            g.animals.clear();
            for &k in kinds { g.spawn_animal(k, true); }
            g
        };
        let four = [Kind::Chicken, Kind::Pig, Kind::Cow, Kind::Ostrich];
        let mut p = Profile::new();
        let mut g = build(&four, false);
        check_all_awards(&g, &mut p);
        assert!(!p.awards[7], "ToMarket panel must be open");
        g.car_state = CarState::Panel;
        check_all_awards(&g, &mut p);
        assert!(p.awards[7]);

        let mut p2 = Profile::new();
        let mut g2 = build(&four, true);
        g2.car_state = CarState::Panel;
        check_all_awards(&g2, &mut p2);
        assert!(!p2.awards[7], "all 25 depot product counts are required");

        let mut p3 = Profile::new();
        let mut g3 = build(&four[..3], false);
        g3.car_state = CarState::Panel;
        check_all_awards(&g3, &mut p3);
        assert!(!p3.awards[7], "all four sellable animal kinds are required");
    }

    #[test]
    fn award_18_counts_overload_destroyed_houses_in_campaign_only() {
        let mut p = Profile::new();
        for n in 1..=2 {
            let mut g = Game::new(0, false, &p);
            g.stage = GameStage::Playing;
            g.destroyed_houses_level = 1;
            g.finish_level(&mut p);
            g.update(results::COUNT_SECS, &mut p);
            g.new_award = None; // close new-record popup (15) first
            check_all_awards(&g, &mut p);
            assert_eq!(p.destroyed_houses, n);
            assert_eq!(p.awards[18], n == 2);
        }
        let mut ep = Profile::new();
        let mut eg = Game::new(0, true, &ep);
        eg.stage = GameStage::Playing;
        eg.destroyed_houses_level = 2;
        eg.finish_level(&mut ep);
        assert_eq!(ep.destroyed_houses, 0);
        assert!(!ep.awards[18]);
    }

    #[test]
    fn product_click_counts_harvest_in_campaign_only() {
        let p = Profile::new();
        let mut g = Game::new(0, false, &p);
        g.stage = GameStage::Playing;
        let pos = vec2(400., 300.);
        g.products.push(Product { prod: Prod::Egg, pos, age: 0., flying: None, from: pos, dest: Dest::Depot });
        field_click(&mut g, &p, pos, None);
        assert!(g.products[0].flying.is_some());
        assert_eq!(g.products_harvested, 1);
        let mut e = Game::new(0, true, &p);
        e.stage = GameStage::Playing;
        e.products.push(Product { prod: Prod::Egg, pos, age: 0., flying: None, from: pos, dest: Dest::Depot });
        field_click(&mut e, &p, pos, None);
        assert_eq!(e.products_harvested, 0);
    }

    #[test]
    fn award_17_airdrop_alone_does_not_count() {
        let mut p = Profile::new();
        let mut g = Game::new(12, false, &p);
        g.stage = GameStage::Playing;
        g.avia_flight = 2;
        g.avia_x = PLANE_FARM.x + 0.01;
        g.avia_booking = vec![(Prod::Flour, 1); 7];
        g.update(0.01, &mut p);
        assert_eq!(g.falling_cargo.len(), 7);
        g.finish_level(&mut p);
        assert!(!p.awards[17]);
    }

    #[test]
    fn award_17_counts_total_midair_catches_not_a_streak() {
        let mut p = Profile::new();
        let mut g = Game::new(12, false, &p);
        g.stage = GameStage::Playing;
        let cargo = || FallingCargo { prod: Prod::Flour, x: 400., y: 200., target_y: 400., t: 0.5, dur: 5. };
        let hit = vec2(400., 282.5);
        for n in 0..14 {
            g.falling_cargo.push(cargo());
            if n == 6 {
                g.falling_cargo[0].t = 0.999;
                g.update(0.01, &mut p);
            } else {
                field_click(&mut g, &p, hit, None);
            }
            assert!(g.falling_cargo.is_empty());
            check_all_awards(&g, &mut p);
            // One cargo landed at n=6, but those catches are still counted.
            assert_eq!(p.awards[17], n >= 7, "drop {n}, catches {}", g.air_catches);
        }
        assert_eq!(g.air_catches, 13);
        assert_eq!(g.products_harvested, 13);
        assert!(!g.without_click);
        assert_eq!(g.products.iter().filter(|pr| pr.flying.is_some()).count(), 13);
        g.falling_cargo.push(cargo());
        g.falling_cargo[0].t = 0.999;
        g.update(0.01, &mut p);
        p.awards[17] = false;
        g.finish_level(&mut p);
        g.new_award = None;
        check_all_awards(&g, &mut p);
        assert!(p.awards[17]);
    }

    #[test]
    fn award_17_full_depot_leaves_cargo_in_air() {
        let mut p = Profile::new();
        let mut g = Game::new(12, false, &p);
        g.depot.insert(Prod::Egg, g.depot_capacity(&p));
        g.falling_cargo.push(FallingCargo { prod: Prod::Flour, x: 400., y: 200., target_y: 400., t: 0.5, dur: 5. });
        field_click(&mut g, &p, vec2(400., 282.5), None);
        assert_eq!(g.falling_cargo.len(), 1);
        g.depot.clear();
        field_click(&mut g, &p, vec2(400., 282.5), None);
        assert!(g.falling_cargo.is_empty());
        g.finish_level(&mut p);
        assert!(!p.awards[17]);
    }

    #[test]
    fn tutorial_tip_tail_points_directly_at_target() {
        // Tip box at x=250,y=148,w=300,h=74; target is the chicken buy button
        // centre (-21.875, 33.98) from hud::buy_center(0).
        let (x, y, w, h) = (250.0, 148.0, 300.0, 74.0);
        let c = vec2(x + w / 2.0, y + h / 2.0);
        let target = vec2((15.0f32) * 1.875 - 50.0, 0.533 * 34.0 * 1.875);
        let (a, b, apex) = tip_tail(x, y, w, h, target);
        let dir = (target - c).normalize();
        // Base lies on the box border on the ray to the target; apex is 20 px
        // further along the same ray (upper-left, toward the HUD button).
        let mid = (a + b) * 0.5;
        let base_t = (mid - c).dot(dir);
        assert!(base_t > 0.0);
        assert!((a.distance(b) - 22.0).abs() < 1e-4);
        assert!(((apex - mid).normalize() - dir).length() < 1e-4, "tail aims at target");
        assert!(((apex - mid).length() - 20.0).abs() < 1e-4);
        assert!(apex.y < y && apex.x < mid.x, "points up-left toward HUD button");
        // The old tail was clamped to the box top edge and pointed straight
        // up (dx=0), visually toward the well above the box instead.
        assert!(((apex - mid).normalize().x) < -0.8, "diagonal, not straight up");
    }

    #[test]
    fn awards_blocked_while_level_not_started_or_results_counting() {
        // game+0x64c==0 + cLevelStartPanel active (0x412930) blocks awards
        // before the level starts; Rust GameStage::Intro returns before the
        // award check in update().
        let mut p = Profile::new();
        let mut g = Game::new(0, false, &p);
        g.time = 2000.;
        g.update(0.1, &mut p);
        assert!(!p.awards[5] && g.new_award.is_none(), "Intro must not check awards");
        g.stage = GameStage::Playing;
        g.update(0.01, &mut p);
        assert!(p.awards[5], "award check runs after the level has started");

        // cLevelResultsPanel visible with +0x1de==0 blocks checks until the
        // results sequence is finished.
        let mut p2 = Profile::new();
        let mut g2 = Game::new(0, false, &p2);
        g2.stage = GameStage::Playing;
        g2.time = 2000.;
        g2.finish_level(&mut p2);
        assert!(!p2.awards[5] && g2.new_award.is_none(), "results started");
        g2.update(1.0, &mut p2);
        assert!(!p2.awards[5] && g2.new_award.is_none(), "results counting");
        g2.update(results::COUNT_SECS, &mut p2);
        assert_eq!(g2.new_award, Some(5), "results finished -> award 5");
    }

    #[test]
    fn web_check_awards_and_popup_trigger() {
        let mut p = Profile::new();
        let mut g = Game::new(0, false, &p);
        g.stage = GameStage::Playing;
        g.time = 2000.;
        g.finish_level(&mut p);
        assert!(g.new_award.is_none(), "results counting blocks awards");
        g.update(results::COUNT_SECS, &mut p);
        assert!(p.awards[5]);
        assert!(!p.awards[8], "rule 8 needs a bear that fell during the level");
        assert!(!p.awards[10], "level 1 is not a complex level (game+0x48 must be > 5)");
        // 0x51d6f0: rules are checked from index 0 and the manager stops at the
        // FIRST satisfied rule; award 15 waits for the next popup.
        assert_eq!(g.new_award, Some(5), "lowest eligible rule is shown first");
        assert!(!p.awards[15], "award 15 waits until popup 5 is closed");
        // The game loop (update / market input) skips check_awards while
        // g.new_award is Some; verify that gate keeps award 15 unearned.
        g.update(0.01, &mut p);
        assert_eq!(g.new_award, Some(5), "update() must not replace the open popup");
        assert!(!p.awards[15], "popup blocks further rules in update()");
        g.new_award = None; // Ok clicked
        assert_eq!(check_awards(&g, &mut p), Some(15));
        assert!(check_awards(&g, &mut p).is_none());
        let mut exact = Game::new(0, false, &Profile::new());
        exact.stage = GameStage::Playing;
        exact.time = 1800.0;
        let mut exact_p = Profile::new();
        assert!(check_awards(&exact, &mut exact_p).is_none(), "ruleManyXSecondsLevel uses strict >");
        exact.time = 1800.001;
        assert_eq!(check_awards(&exact, &mut exact_p), Some(5));
        assert!(check_awards(&exact, &mut exact_p).is_none());
        assert!(p.awards[15]);
        assert!(p.no_pets_lost[0]);
        let mut p2 = Profile::new();
        let mut g2 = Game::new(0, false, &p2);
        g2.stage = GameStage::Playing;
        g2.time = 30.;
        g2.used_hint = true;
        g2.without_click = false;
        g2.finish_level(&mut p2);
        g2.update(results::COUNT_SECS, &mut p2);
        assert!(!p2.awards[8] && !p2.awards[10] && p2.awards[15]);
        assert_eq!(g2.new_award, Some(15));
    }

    #[test]
    fn web_awards_coordinates() {
        let mut p = Profile::new();
        p.completed[0] = true;
        let center = vec2(161.0 * 1.875 - 50.0, 252.0 * 1.875);
        assert_eq!(awards::hit_icon(&p, center), Some(0));
        assert_eq!(awards::hit_icon(&p, vec2(432.0 * 1.875 - 50.0, 60.0 * 1.875)), None);
        let ok = awards::ok_rect();
        assert!(in_rect(vec2(450.0 - 50.0, 553.125), ok.x, ok.y, ok.w, ok.h));
        assert!(!in_rect(vec2(450.0 - 50.0, 520.0), ok.x, ok.y, ok.w, ok.h));
    }

    #[test]
    fn web_shop_prices_and_hover_rects() {
        let mut p = Profile::new();
        assert_eq!(p.up_cost(0), Some(200));
        assert_eq!(p.up_cost(1), Some(150));
        assert_eq!(p.up_cost(2), Some(100));
        p.upgrades[0] = 1;
        assert_eq!(p.up_cost(0), Some(400));
        p.upgrades[0] = 2;
        assert_eq!(p.up_cost(0), Some(8000));
        p.upgrades[0] = 3;
        assert_eq!(p.up_cost(0), None);
        let r = shop::button_rect(&p, 0);
        assert!(r.is_none());
        p.upgrades[0] = 0;
        let r = shop::button_rect(&p, 0).unwrap();
        // web pixel centre of Well card buy button is x=729, y=0.533*(142+4+38-1)*1.875=731.6
        assert!((r.x + r.w / 2.0 + 50.0 - 729.0).abs() < 0.01);
        let yc = r.y + r.h / 2.0;
        let ye = (0.533 * (142.0 + 4.0 + 38.0) - 1.0) * 1.875;
        assert!((yc - ye).abs() < 0.2, "{yc} vs {ye}");
    }

    #[test]
    fn web_hud_coordinates_match_stage() {
        let hit = |wx: f32, wy: f32, i: usize| hud::animal_hit(i, vec2(wx - 50., wy));
        assert!(hit(28.125, 33.975, 0));
        assert!(hit(304.6875, 33.975, 5));
        assert!(hit(187.8125, 33.975, 3)); // dog slot in GameUI.xml order
        assert!(!hit(65., 33.975, 0));
        assert!(hud::hit_button(0, vec2(65.625 - 50., 562.5)));
        assert!(hud::hit_button(1, vec2(140.625 - 50., 562.5)));
        assert!(!hud::hit_button(0, vec2(140.625 - 50., 562.5)));
        assert!(!hud::hit_button(1, vec2(65.625 - 50., 562.5)));
    }

    #[test]
    fn web_menu_and_options_coordinates() {
        let hit = |x: f32, y, r: Rect| in_rect(vec2(x - 50., y), r.x, r.y, r.w, r.h);
        let career = results::button_rect(400., 346.875);
        assert!(hit(450., 346.875, career));
        assert!(!hit(450., 380., career));
        let options = results::button_rect(212.5, 571.875);
        assert!(hit(262.5, 571.875, options));
        let ok = results::button_rect(400., 403.125);
        assert!(hit(450., 403.125, ok));
        let check = Rect { x: 475. - 15., y: 279.375 - 15., w: 30., h: 30. };
        assert!(hit(525., 279.375, check));
        assert!(!hit(525., 300., check));
    }

    #[test]
    fn results_credit_once_and_count_up() {
        let mut p = Profile::new();
        p.money_earned_total = 1000;
        let mut g = Game::new(0, false, &p);
        g.stage = GameStage::Playing;
        g.time = 30.;
        g.earned_coins = 500;
        g.finish_level(&mut p);
        g.finish_level(&mut p);
        assert_eq!(p.stars, 125);
        assert!(p.completed[0]);
        assert_eq!(p.money_earned_total, 1000);
        assert_eq!(g.stage, GameStage::Trophy);
        assert_eq!(results::counted(100, 0.), 0);
        assert_eq!(results::counted(100, 1.), 50);
        assert_eq!(results::counted(100, 2.), 100);
        assert_eq!(results::counted(100, 5.), 100);
        assert_eq!(results::countdown_time(63, 0.), 63);
        assert_eq!(results::countdown_time(63, 1.), 31);
        assert_eq!(results::countdown_time(63, 2.), 0);
        assert_eq!(results::countdown_time(63, 9.), 0);
    }

    #[test]
    fn sound_volume_stays_in_range() {
        for (input,expected) in [(-1.,0.),(1.5,1.),(0.25,0.25),(f32::NAN,0.)] {
            set_sfx_vol(input);
            assert_eq!(f32::from_bits(SFX_VOL_BITS.load(std::sync::atomic::Ordering::Relaxed)),expected);
        }
        set_sfx_vol(1.);
    }

    #[test]
    fn building_markers_clear_hud() {
        for pos in SPOTS {
            assert!(pos.y+27. < 480. || pos.x+27. < 579.);
        }
    }

    #[test]
    fn no_build_panel_without_recipes() {
        let p=Profile::new();
        let mut g=Game::new(0,false,&p);
        g.stage=GameStage::Playing;
        field_click(&mut g,&p,SPOTS[0],None);
        assert!(g.build_spot.is_none());
    }

    #[test]
    fn goals_button_matches_web_frame() {
        let hit = |x:f32,y| in_rect(vec2(x-50.,y),GOALS_OK.x,GOALS_OK.y,GOALS_OK.w,GOALS_OK.h);
        assert!(hit(450.,467.) && hit(400.,466.) && hit(500.,470.));
        assert!(!hit(450.,430.) && !hit(450.,495.));
    }

    #[test]
    fn local_save_starts_first_level_for_new_player() {
        let mut p = Profile::new();
        assert!(matches!(local_start(&p),Screen::Game));
        p.completed[0] = true;
        assert!(matches!(local_start(&p),Screen::Map));
    }

    #[test]
    fn desktop_boot_and_career_skip_browser_screens() {
        assert_eq!(INITIAL_SCREEN, Screen::Menu);
        let mut p = Profile::new();
        let mut game = None;
        assert_eq!(enter_career(&p, &mut game), Screen::Game);
        assert!(game.is_some());
        p.seen_map_tip = true;
        game = None;
        assert_eq!(enter_career(&p, &mut game), Screen::Map);
        assert!(game.is_none());
    }

    #[test]
    fn map_uses_archive_positions() {
        assert_eq!(map_marker_pos(0),vec2(310.,495.));
        assert_eq!(map_marker_pos(12),vec2(717.,429.));
        for i in 0..90 {
            for j in 0..i {
                assert!(map_marker_pos(i).distance(map_marker_pos(j))>30.);
            }
        }
    }

    #[test]
    fn original_market_first_button() {
        let p = Profile::new();
        let mut g = Game::new(0,false,&p);
        g.depot.insert(Prod::Egg,3);
        let r = market_rows(&g)[0].one();
        assert!(in_rect(vec2(280.,180.),r.x,r.y,r.w,r.h));
    }

    #[test]
    fn pack_depot_sizes_and_warning_thresholds() {
        use Prod::*;
        for (prod, size) in [
            (Egg,1.), (DriedEggs,2.5), (Cake,3.5), (FlouryCake,5.),
            (Meat,8.), (Sirloin,10.), (Bacon,10.), (Packet,10.),
            (Milk,40.), (SourCream,40.), (Butter,30.), (Cheese,20.),
            (Plume,5.), (Fan,8.), (PlumedHat,12.), (CarnivalDress,16.),
            (Flour,2.5), (MeatPack,5.), (CheeseFerment,10.), (Hat,5.), (Textile,5.),
            (CagedBear(1),25.), (CagedBear(2),35.), (CagedBear(3),40.), (CagedBear(4),45.),
        ] {
            assert_eq!(prod.depot_size(), size, "{prod:?}");
        }
        for (prod, start) in [(Egg,6.67), (Flour,13.34)] {
            let mut item = Product { prod, pos: Vec2::ZERO, age: start - 0.01,
                flying: None, from: Vec2::ZERO, dest: Dest::Depot };
            assert!(!item.warning_visible());
            item.age = start;
            assert!(item.warning_visible());
            item.flying = Some(0.);
            assert!(!item.warning_visible());
        }
    }

    #[test]
    fn pack_depot_reserves_fractional_space_for_pending_goods() {
        let mut p = Profile::new();
        let mut g = Game::new(12, false, &p);
        g.stage = GameStage::Playing;
        g.depot.insert(Prod::Milk, 1);
        g.depot.insert(Prod::Egg, 14);
        for (i, prod) in [Prod::Flour, Prod::Cake, Prod::Egg].into_iter().enumerate() {
            let pos = vec2(300. + i as f32 * 90., 310.);
            g.products.push(Product { prod, pos, age: 0., flying: None, from: pos, dest: Dest::Depot });
            field_click(&mut g, &p, pos, None);
        }
        assert!(g.products[0].flying.is_some() && g.products[1].flying.is_some());
        assert!(g.products[2].flying.is_none(), "54 + 2.5 + 3.5 fills the depot");
        g.update(0.5, &mut p);
        assert_eq!(g.depot.get(&Prod::Cake), Some(&1));
        assert_eq!(g.depot.get(&Prod::Flour), Some(&1));
        assert_eq!(g.products.len(), 1);
        assert_eq!(p.products_dispatched, 2);
    }

    #[test]
    fn pack_depot_airdrop_requires_enough_space() {
        let p = Profile::new();
        let mut g = Game::new(12, false, &p);
        let pos = vec2(400., 300.);
        g.depot.insert(Prod::Egg, 58);
        g.falling_cargo.push(FallingCargo { prod: Prod::Flour, x: 400., y: 300., target_y: 400., t: 0., dur: 5. });
        field_click(&mut g, &p, pos, None);
        assert_eq!(g.falling_cargo.len(), 1);
        g.depot.insert(Prod::Egg, 57);
        field_click(&mut g, &p, pos, None);
        assert!(g.falling_cargo.is_empty());
    }

    #[test]
    fn pack_imports_survive_until_twenty_seconds() {
        let mut p = Profile::new();
        let mut g = Game::new(12, false, &p);
        g.stage = GameStage::Playing;
        g.animals.clear();
        for prod in [Prod::Egg, Prod::PlumedHat, Prod::Flour, Prod::MeatPack, Prod::CheeseFerment, Prod::Hat, Prod::Textile] {
            g.products.push(Product { prod, pos: Vec2::ZERO, age: 9.5, flying: None, from: Vec2::ZERO, dest: Dest::Depot });
        }
        g.update(0.5, &mut p);
        assert_eq!(g.products.len(), 5);
        assert!(g.products.iter().all(|pr| pr.prod.import_price() > 0));
        g.update(9.5, &mut p);
        assert_eq!(g.products.len(), 5);
        g.update(0.5, &mut p);
        assert!(g.products.is_empty());
    }

    #[test]
    fn dog_level_resolution_matches_onDogScareFinish_0x486770() {
        // Dog0: taskScareBear 0x479bf9 never finishes (holds indefinitely).
        let mut p = Profile::new();
        let mut g = Game::new(0, false, &p);
        g.stage = GameStage::Playing;
        g.animals.clear();
        g.spawn_animal(Kind::Dog, true);
        g.spawn_bear(0);
        let pos = vec2(350., 300.);
        g.animals[0].pos = pos;
        g.bears[0].pos = pos;
        for _ in 0..60 { g.update(0.25, &mut p); } // 15 s > Panda ScareTime 10 s
        assert_eq!(g.bears.len(), 1, "Dog0 must keep holding the bear");
        assert_eq!(g.bears_scared, 0);
        assert!(g.fleeing.is_empty() && g.products.is_empty());

        // Upgrades 1..3: ScareTime table [[3,5,7,9],[2,4,6,8],[1,3,5,6]].
        // Dog1 -> startRunningBearEffect + ScareFleeSound, bear_scared++;
        // Dog2 -> cMoveSizeRotateEffect (bear removed, no CagedBear);
        // Dog3 -> catchBear 0x4861b0: CagedBear field product, p.bears_caged++.
        for (level, times) in [[3,5,7,9],[2,4,6,8],[1,3,5,6]].into_iter().enumerate() {
            let up = (level + 1) as u8;
            for (bt, seconds) in times.into_iter().enumerate() {
                let mut p = Profile::new();
                p.upgrades[5] = up;
                let mut g = Game::new(0, false, &p);
                g.stage = GameStage::Playing;
                g.animals.clear();
                g.spawn_animal(Kind::Dog, true);
                g.spawn_bear(bt as u8);
                let pos = vec2(350., 300.);
                g.animals[0].pos = pos;
                g.bears[0].pos = pos;
                for _ in 0..seconds * 4 - 1 { g.update(0.25, &mut p); }
                assert_eq!(g.bears.len(), 1, "dog {up} bear {bt} before ScareTime");
                g.update(0.25, &mut p);
                assert!(g.bears.is_empty(), "dog {up} bear {bt} resolves at ScareTime");
                match up {
                    1 => {
                        assert_eq!(g.bears_scared, 1, "Dog1 bear {bt}");
                        assert_eq!(g.fleeing.len(), 1, "Dog1 bear {bt}");
                        assert!(g.sfx.iter().any(|s| matches!(s, Sfx::BearScared(_))));
                        assert!(g.products.is_empty());
                        assert_eq!(p.bears_caged, 0);
                    }
                    2 => {
                        assert_eq!(g.bears_scared, 1, "Dog2 bear {bt}");
                        assert!(g.fleeing.is_empty(), "Dog2 uses cMoveSizeRotateEffect, not Escape");
                        assert_eq!(g.fx_spawned, 1, "Dog2 bear {bt} spin effect spawned");
                        assert!(g.spin_fx.len() <= 1);
                        if let Some(fx) = g.spin_fx.first() {
                            assert!(matches!(fx.target, SpinTarget::Bear(b) if b == bt as u8));
                        }
                        assert!(g.products.is_empty(), "Dog2 must not create CagedBear");
                        assert_eq!(p.bears_caged, 0);
                    }
                    _ => {
                        assert_eq!(g.bears_scared, 0, "Dog3 catches instead of scaring");
                        assert!(g.fleeing.is_empty());
                        assert_eq!(g.products.len(), 1, "Dog3 bear {bt} CagedBear");
                        assert_eq!(g.products[0].prod, Prod::CagedBear(bt as u8 + 1));
                        assert_eq!(g.products[0].pos, pos);
                        assert_eq!(p.bears_caged, 1);
                    }
                }
            }
        }
    }

    #[test]
    fn move_size_rotate_effect_matches_0x4120a0_trajectory() {
        // Game/Effects/MoveSizeRotateEffect.xml: SizeY=250, MaxY=70, EndY=110,
        // RotateSpeed=1500, Gravity=400, Intervals 200-300 and 500-600.
        // ctor 0x50bd20: T=t1+t2, vx=(dest.x-x0)/T, parabola
        // y=y0-t*vy+t^2*g/2 reaching dest.y=EndY at t=T; after split time the
        // size shrinks linearly to 0 at t=T; angle = +/-RotateSpeed*t.
        for _ in 0..64 {
            let origin = vec2(350., 320.);
            let fx = SpinFx::new(SpinTarget::Bear(0), origin);
            assert!(fx.dest.x >= 200. && fx.dest.x <= 600., "dest.x {}", fx.dest.x);
            assert!(fx.dest.x <= 300. || fx.dest.x >= 500., "interval union x {}", fx.dest.x);
            assert_eq!(fx.dest.y, FX_END_Y);
            assert!(fx.total >= 0.05);
            assert_eq!(fx.scale(), 1.0);
            let mut f = SpinFx { t: fx.total, ..fx };
            let end = f.pos();
            assert!((end.x - f.dest.x).abs() < 1e-2, "end.x {} dest {}", end.x, f.dest.x);
            assert!((end.y - f.dest.y).abs() < 1e-2, "end.y {} dest {}", end.y, f.dest.y);
            if f.split < f.total {
                assert!(f.scale() <= 1e-4);
                f.t = (f.split + f.total) * 0.5;
                let expected = ((f.total - f.t) / (f.total - f.split)).clamp(0., 1.);
                assert!((f.scale() - expected).abs() < 1e-5);
            } else {
                assert_eq!(f.scale(), 1.0, "no shrink when split >= total");
            }
            f.t = 0.5;
            assert!((f.angle().abs() - FX_ROTATE_SPEED.to_radians() * 0.5).abs() < 1e-4);
        }
    }

    #[test]
    fn pack_cat_collects_goods_without_scaring_bears() {
        let mut p = Profile::new();
        let mut g = Game::new(0, false, &p);
        g.stage = GameStage::Playing;
        g.animals.clear();
        g.spawn_animal(Kind::Cat, true);
        g.spawn_bear(0);
        let pos = vec2(350.,300.);
        g.animals[0].pos = pos;
        g.bears[0].pos = pos;
        g.products.push(Product { prod: Prod::Egg, pos, age: 0., flying: None, from: pos, dest: Dest::Depot });
        for _ in 0..6 { g.update(0.1, &mut p); }
        assert_eq!(g.bears.len(), 1);
        assert_eq!(g.bears_scared, 0);
        assert_eq!(g.depot.get(&Prod::Egg), Some(&1));
        assert!(g.without_click);
    }

    #[test]
    fn bear_scan_uses_reload_timer_radius_and_is_stationary() {
        // cBear::process 0x485960: +0x3d4 accumulates dt, scan only when it
        // exceeds ReloadTime=0.5 (reset to 0), radius CollisionRadius=30;
        // bear position itself does not change.
        let mut p = Profile::new();
        let mut g = Game::new(0, false, &p);
        g.stage = GameStage::Playing;
        g.animals.clear();
        g.spawn_bear(0);
        g.bears[0].pos = vec2(200., 300.);
        g.bears[0].arrival_age = 10.;
        g.bears[0].eat_timer = 0.;
        g.bears[0].spawn_time = g.time;
        let near = vec2(225., 300.); // distance 25 <= 30
        g.products.push(Product { prod: Prod::Egg, pos: near, age: 0., flying: None, from: near, dest: Dest::Depot });
        let far = vec2(231., 300.); // distance 31 > 30
        g.products.push(Product { prod: Prod::Egg, pos: far, age: 0., flying: None, from: far, dest: Dest::Depot });
        g.update(0.5, &mut p);
        assert_eq!(g.products.len(), 2, "no scan at exactly ReloadTime (strict >)");
        g.update(0.01, &mut p);
        assert_eq!(g.products.len(), 1, "near product destroyed, far product kept");
        assert_eq!(g.products[0].pos, far);
        assert_eq!(g.bears[0].pos, vec2(200., 300.));
        assert_eq!(g.products[0].prod, Prod::Egg);
    }

    #[test]
    fn caged_bear_field_product_uses_own_lifespan_and_is_safe_in_depot() {
        let mut p = Profile::new();
        let mut g = Game::new(0, false, &p);
        g.stage = GameStage::Playing;
        g.animals.clear();
        g.spawn_bear(0);
        g.bears[0].pos = vec2(420., 300.);
        g.bears[0].arrival_age = 10.;
        for _ in 0..10 { g.cage_click(0, &mut p); }
        assert!(g.bears.is_empty());
        assert_eq!(g.products.len(), 1);
        assert_eq!(g.products[0].prod, Prod::CagedBear(1));
        assert_eq!(g.products[0].pos, vec2(420., 300.));
        // OwnProductLifespan=10, OwnProductWarningTime=3.33 -> warning at 6.67.
        g.update(6.66, &mut p);
        assert_eq!(g.products.len(), 1);
        assert!(!g.products[0].warning_visible());
        g.update(0.02, &mut p);
        assert!(g.products[0].warning_visible());
        // Harvest before expiry: direct deposit and permanently safe.
        field_click(&mut g, &p, vec2(420., 300.), None);
        assert!(g.products.is_empty());
        assert_eq!(g.depot.get(&Prod::CagedBear(1)), Some(&1));
        g.update(20.0, &mut p);
        assert_eq!(g.depot.get(&Prod::CagedBear(1)), Some(&1));
        assert!(g.fleeing.is_empty());

        // Left unharvested: breaks free at the field position after 10 s.
        let mut p2 = Profile::new();
        let mut g2 = Game::new(0, false, &p2);
        g2.stage = GameStage::Playing;
        g2.animals.clear();
        g2.spawn_bear(1);
        g2.bears[0].pos = vec2(410., 290.);
        g2.bears[0].arrival_age = 10.;
        for _ in 0..10 { g2.cage_click(0, &mut p2); }
        assert_eq!(g2.products[0].prod, Prod::CagedBear(2));
        g2.update(10.0, &mut p2);
        assert!(g2.products.is_empty() && g2.depot.is_empty());
        assert_eq!(g2.fleeing.len(), 1);
        assert_eq!(g2.fleeing[0].btype, 1);
        assert_eq!(g2.fleeing[0].pos(), vec2(410., 290.));
        assert_eq!(g2.debris.len(), 1);
    }

    #[test]
    fn market_freezes_inventory() {
        let mut p = Profile::new();
        let mut g = Game::new(0,false,&p);
        g.stage = GameStage::Playing;
        g.car_state = CarState::Panel;
        g.depot.insert(Prod::CagedBear(1),1);
        g.update(0.1,&mut p);
        assert_eq!(g.depot_count(),1);
    }

    #[test]
    fn level13_clicks_to_depot() {
        let mut p = Profile::new();
        let mut g = Game::new(12, false, &p);
        g.stage = GameStage::Playing;
        for _ in 0..120 { g.update(1.0/60.0, &mut p); }
        let dryer = vec2(621.,205.); // DriedEggs house, spot 3, level 4
        let oven = vec2(660.,340.);  // Cake house, spot 4, level 4
        // Collect 5 eggs to depot.
        for i in 0..5 {
            let pos = vec2(300. + 45. * i as f32, 350.);
            g.products.push(Product { prod: Prod::Egg, pos, age: 0., flying: None, from: pos, dest: Dest::Depot });
            field_click(&mut g, &p, pos, None);
        }
        for _ in 0..30 { g.update(1.0/60.0, &mut p); }
        assert_eq!(g.depot.get(&Prod::Egg), Some(&5));
        // Click DriedEggs house: consumes 5 eggs from depot, 8 s at Up4.
        field_click(&mut g, &p, dryer, None);
        let di = g.houses.iter().position(|h| h.kind == HouseKind::DriedEggs).unwrap();
        assert_eq!(g.houses[di].batch_size, 5);
        assert!(!g.depot.contains_key(&Prod::Egg));
        for _ in 0..540 { g.update(1.0/60.0, &mut p); }
        let eggs: Vec<Vec2> = g.products.iter().filter(|v| v.prod == Prod::DriedEggs && v.flying.is_none())
            .map(|v| v.pos).collect();
        assert_eq!(eggs.len(), 5);
        for pos in eggs { field_click(&mut g, &p, pos, None); }
        for _ in 0..30 { g.update(1.0/60.0, &mut p); }
        assert_eq!(g.depot.get(&Prod::DriedEggs), Some(&5));
        // Click Cake house: consumes 5 DriedEggs, 8 s at Up4.
        field_click(&mut g, &p, oven, None);
        let ci = g.houses.iter().position(|h| h.kind == HouseKind::Cake).unwrap();
        assert_eq!(g.houses[ci].batch_size, 5);
        assert!(!g.depot.contains_key(&Prod::DriedEggs));
        for _ in 0..540 { g.update(1.0/60.0, &mut p); }
        let cakes: Vec<Vec2> = g.products.iter().filter(|v| v.prod == Prod::Cake && v.flying.is_none())
            .map(|v| v.pos).collect();
        assert_eq!(cakes.len(), 5);
        // Collect one Cake to depot for the FlouryCake house.
        field_click(&mut g, &p, cakes[0], None);
        for _ in 0..30 { g.update(1.0/60.0, &mut p); }
        assert_eq!(g.depot.get(&Prod::Cake), Some(&1));
        // Buy 1 Flour via the plane, then place the landed cargo.
        field_click(&mut g, &p, vec2(530.,520.), None);
        assert!(g.plane_panel);
        plane_click(&mut g, vec2(218.125, 163.125), None);
        plane_click(&mut g, vec2(512.5, 525.0), None);
        assert_eq!(g.money, 290);
        g.avia_flight = 0; g.avia_booking.clear(); g.falling_cargo.clear();
        g.products.push(Product { prod: Prod::Flour, pos: vec2(530., 500.), age: 0.0,
            flying: None, from: vec2(530., 500.), dest: Dest::Depot });
        field_click(&mut g, &p, vec2(530.,500.), None);
        assert!(!g.plane_panel, "flour intercepted");
        for _ in 0..30 { g.update(1.0/60.0, &mut p); }
        assert_eq!(g.depot.get(&Prod::Flour), Some(&1));
        // Click FlouryCake house (spot 1, Up0): consumes 1 Cake + 1 Flour.
        field_click(&mut g, &p, vec2(135.,349.), None);
        let fi = g.houses.iter().position(|h| h.kind == HouseKind::FlouryCake).unwrap();
        assert_eq!(g.houses[fi].batch_size, 1);
        assert!(!g.depot.contains_key(&Prod::Cake));
        assert!(!g.depot.contains_key(&Prod::Flour));
        for _ in 0..960 { g.update(1.0/60.0, &mut p); }
        let fc = g.products.iter().position(|v| v.prod == Prod::FlouryCake && v.flying.is_none())
            .expect("FlouryCake on field");
        let fc_pos = g.products[fc].pos;
        field_click(&mut g, &p, fc_pos, None);
        for _ in 0..30 { g.update(1.0/60.0, &mut p); }
        let goal = g.def().goals.iter().find(|v| matches!(v.0, GoalKind::Prod(Prod::FlouryCake))).unwrap();
        assert_eq!(g.depot.get(&Prod::FlouryCake), Some(&1));
        assert_eq!((g.goal_current(goal),goal.1), (1,2));
    }

    #[test]
    fn full_hd_window() {
        let conf = window_conf();
        assert_eq!((conf.window_width,conf.window_height),(1920,1080));
    }

    #[test]
    fn selected_upgrade_over_other_house() {
        let mut p = Profile::new();
        let mut g = Game::new(12,false,&p);
        g.stage = GameStage::Playing;
        g.money = 100000;
        for _ in 0..120 { g.update(1.0/60.0,&mut p); }
        field_click(&mut g,&p,vec2(135.,349.),None);
        let hi = g.selected_house.unwrap();
        field_click(&mut g,&p,vec2(135.,196.),None);
        assert_eq!(g.houses[hi].level,1);
    }

    // Multi-input house cycle: FlouryCake house needs Cake + Flour; clicking
    // it consumes both from depot, and finishProduce spawns output products on
    // the field which are then clicked into depot.
    #[test]
    fn floury_cake_multi_input_cycle() {
        let mut profile = Profile::new();
        let mut g = Game::new(12, false, &profile);
        g.stage = GameStage::Playing;
        let hi = g.houses.iter().position(|h| h.kind == HouseKind::FlouryCake).expect("FlouryCake house pre-placed on level 13");
        g.houses[hi].level = 0;
        g.houses[hi].drop = 0.0;
        g.depot.insert(Prod::Cake, 1);
        g.depot.insert(Prod::Flour, 1);
        let hpos = SPOTS[g.houses[hi].spot];
        field_click(&mut g, &profile, hpos, None);
        assert_eq!(g.houses[hi].batch_size, 1);
        assert!(!g.depot.contains_key(&Prod::Cake));
        assert!(!g.depot.contains_key(&Prod::Flour));
        for _ in 0..17 { g.update(1.0, &mut profile); }
        let out = g.products.iter().position(|p| p.prod == Prod::FlouryCake)
            .expect("FlouryCake output spawned on field");
        assert!(g.houses[hi].batch_size == 0);
        let pos = g.products[out].pos;
        field_click(&mut g, &profile, pos, None);
        for _ in 0..2 { g.update(1.0, &mut profile); }
        assert_eq!(g.depot.get(&Prod::FlouryCake), Some(&1));
    }

    // Single-input chain step: egg -> DriedEggs house consumes eggs from depot
    // on click and spawns finished DriedEggs products on the field.
    #[test]
    fn dried_eggs_single_input_cycle() {
        let mut profile = Profile::new();
        let mut g = Game::new(12, false, &profile);
        g.stage = GameStage::Playing;
        let hi = g.houses.iter().position(|h| h.kind == HouseKind::DriedEggs).expect("DriedEggs house");
        g.houses[hi].level = 0;
        g.houses[hi].drop = 0.0;
        g.depot.insert(Prod::Egg, 1);
        let hpos = SPOTS[g.houses[hi].spot];
        field_click(&mut g, &profile, hpos, None);
        assert_eq!(g.houses[hi].batch_size, 1);
        for _ in 0..17 { g.update(1.0, &mut profile); }
        let out = g.products.iter().find(|p| p.prod == Prod::DriedEggs)
            .expect("DriedEggs output spawned on field");
        assert!(g.depot.contains_key(&Prod::DriedEggs) == false);
        let pos = out.pos;
        field_click(&mut g, &profile, pos, None);
        for _ in 0..2 { g.update(1.0, &mut profile); }
        assert_eq!(g.depot.get(&Prod::DriedEggs), Some(&1));
    }

    // All 90 level records load with sane fields
    #[test]
    fn all_levels_present() {
        assert_eq!(LEVELS90.len(), 90);
        for d in LEVELS90 {
            assert!(d.gold > 0.0 && d.silver >= d.gold, "level {} times", d.name);
            assert!(!d.goals.is_empty(), "level {} goals", d.name);
        }
    }
}

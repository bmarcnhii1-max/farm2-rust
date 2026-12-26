use super::*;
use macroquad::audio::set_sound_volume;

#[derive(Default)]
pub(super) struct Music {
    track: u8,
    gain: f32,
}

impl Music {
    pub(super) fn update(&mut self, a: &Assets, track: u8, level: f32) {
        let gain = volume(level) * 0.45;
        let track = if gain == 0. { 0 } else { track };
        let clip = |id| match id {
            1 => a.snd_music_menu.as_ref(),
            2 => a.snd_music_game.as_ref(),
            _ => None,
        };
        if self.track != track {
            if let Some(old) = clip(self.track) {
                stop_sound(old);
            }
            if let Some(new) = clip(track) {
                play_sound(
                    new,
                    PlaySoundParams {
                        looped: true,
                        volume: gain,
                    },
                );
            }
        } else if self.gain != gain {
            if let Some(s) = clip(track) {
                set_sound_volume(s, gain);
            }
        }
        self.track = track;
        self.gain = gain;
    }
}

pub(super) fn sliders(
    v: &View,
    a: &Assets,
    m: Vec2,
    click: bool,
    down: bool,
    drag: &mut Option<u8>,
    sfx: &mut f32,
    music: &mut f32,
) {
    for (i, y, level) in [(0, 245., sfx), (1, 295., music)] {
        if click && in_rect(m, 469., y - 14., 92., 28.) {
            *drag = Some(i);
        }
        if *drag == Some(i) {
            *level = volume((m.x - 476.) / 78.);
            if i == 0 {
                set_sfx_vol(*level);
            }
            if !down {
                *drag = None;
                if i == 0 {
                    play(&a.snd_click);
                }
            }
        }
        v.rect(476., y - 3., 78., 6., BROWN);
        v.rect(476., y - 3., 78. * *level, 6., GOLD);
        v.circle(476. + 78. * *level, y, 7., DARKBLUE);
        v.circle(476. + 78. * *level, y, 5., SKYBLUE);
    }
}

// Run on the capture desktop. No profile is loaded or saved.
pub(super) async fn check(a: &Assets) {
    let clips = [
        &a.snd_click,
        &a.snd_coin,
        &a.snd_water,
        &a.snd_well,
        &a.snd_cage,
        &a.snd_return,
        &a.snd_plane,
        &a.snd_sell,
        &a.snd_error,
        &a.snd_house,
        &a.snd_product,
        &a.snd_upgrade,
        &a.snd_fanfare,
        &a.snd_medal,
        &a.snd_bear_land,
        &a.snd_music_menu,
        &a.snd_music_game,
    ];
    let count = clips
        .into_iter()
        .chain(a.snd_voices.values())
        .chain(a.snd_bear_scream.iter())
        .filter(|s| s.is_some())
        .count();
    assert_eq!(count, 27);
    println!("Loaded {count} audio clips");
    let mut music = Music::default();
    let marker = std::env::temp_dir().join(format!("farm-audio-{}.txt", std::process::id()));
    let mut drag = None;
    let (mut fx, mut bg) = (0., 0.);
    let view = View::new(a.font.clone(), a.bold.clone());
    for (phase, x, track) in [
        ("quiet", 476., 0),
        ("water", 491.6, 0),
        ("low", 483.8, 0),
        ("high", 499.4, 0),
        ("mute", 476., 0),
        ("menu", 476., 1),
        ("game", 476., 2),
        ("off", 476., 0),
    ] {
        std::fs::write(&marker, phase).unwrap();
        let start = std::time::Instant::now();
        sliders(
            &view,
            a,
            vec2(x, 245.),
            true,
            true,
            &mut drag,
            &mut fx,
            &mut bg,
        );
        sliders(
            &view,
            a,
            vec2(x, 245.),
            false,
            false,
            &mut drag,
            &mut fx,
            &mut bg,
        );
        if phase == "water" {
            let p = Profile::new();
            let mut g = Game::new(0, false, &p);
            field_click(&mut g, &p, vec2(400., 300.), Some(a));
            assert!(!g.grass_tufts.is_empty());
        }
        music.update(a, track, if phase == "off" { 0. } else { 0.15 });
        while start.elapsed().as_secs_f32() < 1.2 {
            next_frame().await;
        }
    }
    let _ = std::fs::remove_file(marker);
}

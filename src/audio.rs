//! Audio : musique de fond en boucle + déclenchement des bruitages (WAV procéduraux).
use bevy::audio::{PlaybackMode, Volume};
use bevy::prelude::*;
use std::collections::HashMap;

use crate::assets::AudioAssets;
use crate::{Cli, SfxQueue};

pub fn setup_audio(mut commands: Commands, audio: Res<AudioAssets>, cli: Res<Cli>) {
    if !cli.mute {
        commands.spawn((
            Name::new("Music"),
            AudioPlayer::new(audio.music.clone()),
            PlaybackSettings {
                mode: PlaybackMode::Loop,
                volume: Volume::Linear(0.38),
                ..default()
            },
        ));
    }
}

pub fn play_sfx(
    time: Res<Time>,
    cli: Res<Cli>,
    audio: Option<Res<AudioAssets>>,
    mut queue: ResMut<SfxQueue>,
    mut commands: Commands,
    mut last: Local<HashMap<&'static str, f32>>,
) {
    let Some(audio) = audio else {
        queue.items.clear();
        return;
    };
    let now = time.elapsed_secs();
    for (name, gain) in queue.items.drain(..) {
        if cli.mute {
            continue;
        }
        let Some(h) = audio.s(name) else { continue };
        // anti-spam : au moins 22 ms entre deux sons identiques
        let allow = match last.get(name) {
            Some(t) => now - *t > 0.022,
            None => true,
        };
        if !allow {
            continue;
        }
        last.insert(name, now);
        let vol = (0.62 * gain.clamp(0.3, 1.0)).clamp(0.05, 0.9);
        commands.spawn((
            AudioPlayer::new(h),
            PlaybackSettings {
                mode: PlaybackMode::Despawn,
                volume: Volume::Linear(vol),
                ..default()
            },
        ));
    }
}

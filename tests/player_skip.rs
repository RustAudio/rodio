//! `Player::skip_one` and `Player::clear` must drop the sounds they are asked to
//! drop and keep `Player::len` in step, however they are combined.

#![cfg(feature = "playback")]

use std::collections::BTreeSet;

use rodio::buffer::SamplesBuffer;
use rodio::{nz, Player};

/// Queues three sounds at levels 1, 2 and 3 tenths, applies `controls`, then
/// plays the queue out. Returns the length right after the controls and the
/// levels that were heard.
fn play_after(controls: impl FnOnce(&Player)) -> (usize, Vec<i32>) {
    let (player, mut output) = Player::new();
    for level in [0.1, 0.2, 0.3] {
        player.append(SamplesBuffer::new(nz!(1), nz!(1000), vec![level; 500]));
    }

    controls(&player);
    let len = player.len();

    player.play();
    let heard: BTreeSet<i32> = (0..3000)
        .filter_map(|_| output.next())
        .map(|sample| (sample as f64 * 10.0).round() as i32)
        .filter(|level| *level != 0)
        .collect();
    assert_eq!(player.len(), 0, "length once everything has played");

    (len, heard.into_iter().collect())
}

#[test]
fn every_skip_drops_one_sound() {
    let (len, heard) = play_after(|player| {
        player.skip_one();
        player.skip_one();
        player.skip_one();
    });
    assert_eq!((len, heard), (0, vec![]));
}

#[test]
fn skipping_more_sounds_than_are_queued_does_nothing_extra() {
    let (len, heard) = play_after(|player| {
        for _ in 0..4 {
            player.skip_one();
        }
    });
    assert_eq!((len, heard), (0, vec![]));
}

#[test]
fn clear_after_skip_drops_everything() {
    let (len, heard) = play_after(|player| {
        player.skip_one();
        player.clear();
    });
    assert_eq!((len, heard), (0, vec![]));
}

#[test]
fn clear_twice_still_drops_everything() {
    let (len, heard) = play_after(|player| {
        player.clear();
        player.clear();
    });
    assert_eq!((len, heard), (0, vec![]));
}

#[test]
fn skip_on_an_empty_player_leaves_it_empty() {
    let (player, _output) = Player::new();
    player.skip_one();
    assert_eq!(player.len(), 0);
    assert!(player.empty());
}

/// A skip is applied on the audio thread every few milliseconds, so a sound can
/// play out on its own before the skip reaches it. That must count once, and the
/// pending skip must not move on to the next sound.
#[test]
fn skip_just_before_a_sound_ends_spares_the_next_one() {
    let (player, mut output) = Player::new();
    // At 1 kHz the controls are read every 5 samples: at sample 500, then 505.
    player.append(SamplesBuffer::new(nz!(1), nz!(1000), vec![0.1; 503]));
    player.append(SamplesBuffer::new(nz!(1), nz!(1000), vec![0.2; 500]));

    for _ in 0..501 {
        output.next();
    }
    player.skip_one();
    assert_eq!(player.len(), 1);

    let second = (0..1500)
        .filter_map(|_| output.next())
        .filter(|sample| (*sample as f64 - 0.2).abs() < 1e-6)
        .count();
    assert_eq!(second, 500, "samples heard from the second sound");
    assert_eq!(player.len(), 0);
}

//! `TrackPosition` must not accumulate rounding error while a long source plays.

use std::num::NonZero;
use std::time::Duration;

use rodio::source::SeekError;
use rodio::{ChannelCount, Sample, SampleRate, Source};

/// Endless silence in 1152-frame spans, the size of an MP3 frame.
struct Silence;

impl Iterator for Silence {
    type Item = Sample;

    fn next(&mut self) -> Option<Sample> {
        Some(0.0)
    }
}

impl Source for Silence {
    fn current_span_len(&self) -> Option<usize> {
        Some(2304)
    }

    fn channels(&self) -> ChannelCount {
        NonZero::new(2).unwrap()
    }

    fn sample_rate(&self) -> SampleRate {
        NonZero::new(44_100).unwrap()
    }

    fn total_duration(&self) -> Option<Duration> {
        None
    }

    fn try_seek(&mut self, _: Duration) -> Result<(), SeekError> {
        Ok(())
    }
}

#[test]
fn position_after_seek_to_start_does_not_drift() {
    let mut source = Silence.track_position();
    source.try_seek(Duration::ZERO).unwrap();

    // 10 minutes of stereo 44.1 kHz. With an f32 accumulator `get_pos` is already
    // 13 ms ahead here, and the error keeps growing.
    let samples = 10 * 60 * 44_100 * 2;
    for _ in 0..samples {
        source.next();
    }

    let exact = Duration::from_secs(10 * 60);
    let error = source.get_pos().abs_diff(exact);
    assert!(
        error < Duration::from_micros(10),
        "get_pos is off by {error:?}"
    );
}

#[test]
fn seek_target_is_reported_exactly() {
    let mut source = Silence.track_position();

    // f32 cannot hold two hours to the nanosecond; its step there is half a millisecond.
    let target = Duration::new(2 * 60 * 60, 123_456_789);
    source.try_seek(target).unwrap();

    assert_eq!(source.get_pos(), target);
}

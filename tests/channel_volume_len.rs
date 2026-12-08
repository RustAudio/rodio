//! `ChannelVolume` changes the channel count, so it yields a different number of
//! samples than its input. Its length must describe its own output.

use rodio::buffer::SamplesBuffer;
use rodio::source::{ChannelVolume, Spatial, Zero};
use rodio::{nz, ChannelCount};

/// Checks `len()` against the number of samples really left, before every sample.
fn assert_exact_len<S: ExactSizeIterator + Clone>(mut source: S, name: &str) {
    loop {
        let left = source.clone().count();
        assert_eq!(source.len(), left, "{name} with {left} samples left");
        if source.next().is_none() {
            break;
        }
    }
}

fn buffer(channels: ChannelCount) -> SamplesBuffer {
    SamplesBuffer::new(channels, nz!(1000), vec![0.5; 12])
}

#[test]
fn channel_volume_length_is_exact() {
    for channels in [nz!(1), nz!(2), nz!(3)] {
        for outputs in 1..=3 {
            assert_exact_len(
                ChannelVolume::new(buffer(channels), vec![1.0; outputs]),
                &format!("{channels} to {outputs} channels"),
            );
        }
    }
}

#[test]
fn spatial_length_is_exact() {
    for channels in [nz!(1), nz!(2), nz!(3)] {
        let spatial = Spatial::new(
            buffer(channels),
            [0.0, 1.0, 0.0],
            [-1.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
        );
        assert_exact_len(spatial, &format!("{channels} channels"));
    }
}

#[test]
fn endless_input_does_not_overflow_the_size_hint() {
    let mut source = ChannelVolume::new(Zero::new(nz!(1), nz!(1000)), vec![1.0; 2]);
    source.next();
    assert_eq!(source.size_hint(), (usize::MAX, None));
}

use std::cmp;
use std::time::Duration;

use crate::common::{ChannelCount, SampleRate};
use crate::source::uniform::UniformSourceIterator;
use crate::source::SeekError;
use crate::Source;

/// Internal function that builds a `Mix` object.
pub fn mix<I1, I2>(input1: I1, input2: I2) -> Mix<I1, I2>
where
    I1: Source,
    I2: Source,
{
    let channels = input1.channels();
    let rate = input1.sample_rate();

    Mix {
        input1: UniformSourceIterator::new(input1, channels, rate),
        input2: UniformSourceIterator::new(input2, channels, rate),
    }
}

/// Filter that modifies each sample by a given value.
#[derive(Clone)]
pub struct Mix<I1, I2>
where
    I1: Source,
    I2: Source,
{
    input1: UniformSourceIterator<I1>,
    input2: UniformSourceIterator<I2>,
}

impl<I1, I2> Iterator for Mix<I1, I2>
where
    I1: Source,
    I2: Source,
{
    type Item = I1::Item;

    #[inline]
    fn next(&mut self) -> Option<I1::Item> {
        let s1 = self.input1.next();
        let s2 = self.input2.next();

        match (s1, s2) {
            (Some(s1), Some(s2)) => Some(s1 + s2),
            (Some(s1), None) => Some(s1),
            (None, Some(s2)) => Some(s2),
            (None, None) => None,
        }
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        let s1 = self.input1.size_hint();
        let s2 = self.input2.size_hint();

        let min = cmp::max(s1.0, s2.0);
        let max = match (s1.1, s2.1) {
            (Some(s1), Some(s2)) => Some(cmp::max(s1, s2)),
            _ => None,
        };

        (min, max)
    }
}

// No ExactSizeIterator: inputs pass through UniformSourceIterator, whose
// converted length (resampling, channel conversion, per-span format changes)
// cannot be derived exactly from the inputs' lengths, so size_hint has no
// exact upper bound for len() to rely on.

impl<I1, I2> Source for Mix<I1, I2>
where
    I1: Source,
    I2: Source,
{
    #[inline]
    fn current_span_len(&self) -> Option<usize> {
        let f1 = self.input1.current_span_len();
        let f2 = self.input2.current_span_len();

        match (f1, f2) {
            (Some(f1), Some(f2)) => Some(cmp::min(f1, f2)),
            _ => None,
        }
    }

    #[inline]
    fn channels(&self) -> ChannelCount {
        self.input1.channels()
    }

    #[inline]
    fn sample_rate(&self) -> SampleRate {
        self.input1.sample_rate()
    }

    #[inline]
    fn total_duration(&self) -> Option<Duration> {
        let f1 = self.input1.total_duration();
        let f2 = self.input2.total_duration();

        match (f1, f2) {
            (Some(f1), Some(f2)) => Some(cmp::max(f1, f2)),
            _ => None,
        }
    }

    /// Will only attempt a seek if both underlying sources support seek.
    #[inline]
    fn try_seek(&mut self, _: Duration) -> Result<(), SeekError> {
        Err(SeekError::NotSupported {
            underlying_source: std::any::type_name::<Self>(),
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::buffer::SamplesBuffer;
    use crate::math::nz;
    use crate::Source;

    fn buffer(data: Vec<crate::Sample>) -> SamplesBuffer {
        SamplesBuffer::new(nz!(1), nz!(1), data)
    }

    #[test]
    fn empty_mix_yields_no_samples() {
        let mix = buffer(vec![]).mix(buffer(vec![]));
        assert_eq!(mix.count(), 0);
    }

    #[test]
    fn mix_uses_longer_input_length() {
        // next() keeps yielding while either input has samples, so the
        // output length is the max of the two input lengths.
        let mix = buffer(vec![0.25]).mix(buffer(vec![0.25, 0.5]));
        // Only the lower bound: the upper bound is UniformSourceIterator
        // internals, not part of Mix's length semantics.
        assert_eq!(mix.size_hint().0, 2);
        assert_eq!(mix.collect::<Vec<_>>(), vec![0.5, 0.5]);

        let mix = buffer(vec![0.25, 0.5]).mix(buffer(vec![0.25]));
        assert_eq!(mix.collect::<Vec<_>>(), vec![0.5, 0.5]);
    }

    #[test]
    fn mix_with_one_empty_input_yields_the_other() {
        assert_eq!(
            buffer(vec![]).mix(buffer(vec![0.5])).collect::<Vec<_>>(),
            vec![0.5]
        );
        assert_eq!(
            buffer(vec![0.5]).mix(buffer(vec![])).collect::<Vec<_>>(),
            vec![0.5]
        );
    }
}

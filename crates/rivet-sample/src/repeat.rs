//! Finding a part of a held note that can go on for ever.
//!
//! The loops of SoundFonts last for seconds, which no console has room for. A
//! shorter one is looked for in what is kept of a note: from where it sounds most
//! like at its end. The rest of the difference is hidden by a cross-fade.

use std::ops::Range;

/// The samples that are compared, 32 ms at the usual rate.
const WINDOW: usize = 1024;
/// Where a loop may begin, as parts of the whole.
const EARLIEST: f64 = 0.3;
const LATEST: f64 = 0.75;
/// The most a loop is made louder or quieter to be even.
const MOST: f64 = 4.0;

/// Has `samples` go on from the place that is returned after its last one, and
/// changes what is before the end so that nobody hears it. `None` if they are too
/// few.
pub(crate) fn close(samples: &mut [f64]) -> Option<usize> {
    let length = samples.len();
    let range = |part: f64| (length as f64 * part) as usize;
    let starts = range(EARLIEST).max(WINDOW)..range(LATEST);
    let (from, alike) = starts
        .map(|start| (start, likeness(samples, start)))
        .max_by(|a, b| a.1.total_cmp(&b.1))?;
    level(samples, from);
    blend(samples, from, alike);
    Some(from)
}

fn before(end: usize) -> Range<usize> {
    end - WINDOW..end
}

fn power(samples: &[f64]) -> f64 {
    samples.iter().map(|s| s * s).sum()
}

/// How alike what comes before `start` and before the end are, -1 to 1.
fn likeness(samples: &[f64], start: usize) -> f64 {
    let (a, b) = (&samples[before(start)], &samples[before(samples.len())]);
    let both: f64 = a.iter().zip(b).map(|(a, b)| a * b).sum();
    both / (power(a) * power(b)).sqrt().max(1e-12)
}

/// Makes the end as loud as the samples before `from`, little by little.
fn level(samples: &mut [f64], from: usize) {
    let length = samples.len();
    let ratio = power(&samples[before(from)]) / power(&samples[before(length)]).max(1e-12);
    let gain = ratio.sqrt().clamp(1.0 / MOST, MOST);
    let count = (length - from) as f64;
    for (at, sample) in samples[from..].iter_mut().enumerate() {
        *sample *= gain.powf(at as f64 / count);
    }
}

/// Has the end pass into what comes before `from`, always as loud: `alike` tells
/// how much the two cancel each other.
fn blend(samples: &mut [f64], from: usize, alike: f64) {
    let length = samples.len();
    let passed = from.min((length - from) / 2);
    for at in 0..passed {
        let weight = (at + 1) as f64 / passed as f64;
        let rest = 1.0 - weight;
        let left = weight * weight + rest * rest + 2.0 * weight * rest * alike;
        let before = samples[from - passed + at];
        let end = &mut samples[length - passed + at];
        *end = (*end * rest + before * weight) / left.max(0.1).sqrt();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::TAU;

    #[test]
    fn a_tone_goes_on_smoothly() {
        // It also gets quieter, which the loop must not.
        let wave = |i: usize| (i as f64 / 73.3 * TAU).sin() * 0.99995f64.powi(i as i32);
        let mut samples: Vec<f64> = (0..20_000).map(wave).collect();
        let from = close(&mut samples).expect("a loop");
        let steps = samples.windows(2).map(|w| (w[1] - w[0]).abs());
        let most = steps.fold(0.0, f64::max);
        let last = samples[samples.len() - 1];
        assert!((samples[from] - last).abs() <= most * 1.05);
        let loud = |place: usize| power(&samples[before(place)]);
        assert!((loud(samples.len()) / loud(from) - 1.0).abs() < 0.05);
    }

    #[test]
    fn too_little_has_no_loop() {
        assert_eq!(close(&mut [0.5; 600]), None);
        assert_eq!(close(&mut []), None);
    }
}

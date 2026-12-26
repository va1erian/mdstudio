//! Samples at places between others.

use std::f64::consts::PI;

/// The samples on either side that one is made of, at the lower of the two rates.
const REACH: f64 = 12.0;

/// The sample at `place`, for one of `ratio` of these samples each: a windowed
/// sinc, which leaves out the tones that are too high for the new rate.
pub fn at(samples: &[f64], place: f64, ratio: f64) -> f64 {
    let ratio = ratio.max(1.0);
    let reach = REACH * ratio;
    let from = (place - reach).ceil().max(0.0) as usize;
    let to = ((place + reach).floor() + 1.0).max(0.0) as usize;
    let to = to.min(samples.len());
    let part = |at: usize| {
        let distance = (at as f64 - place) / ratio;
        let angle = PI * distance;
        let sinc = if angle.abs() < 1e-9 {
            1.0
        } else {
            angle.sin() / angle
        };
        samples[at] * sinc * (angle / (2.0 * REACH)).cos().powi(2)
    };
    (from.min(to)..to).map(part).sum::<f64>() / ratio
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(per_sample: f64) -> Vec<f64> {
        (0..4000)
            .map(|i| (2.0 * PI * per_sample * f64::from(i)).sin())
            .collect()
    }

    fn loudness(per_sample: f64, ratio: f64) -> f64 {
        let tone = tone(per_sample);
        let made = (100..900).map(|i| at(&tone, f64::from(i) * ratio, ratio).powi(2));
        (made.sum::<f64>() / 400.0).sqrt()
    }

    #[test]
    fn low_tones_stay_and_those_too_high_go() {
        assert!((loudness(0.01, 3.0) - 1.0).abs() < 0.02);
        assert!((loudness(0.2, 0.5) - 1.0).abs() < 0.02);
        assert!(loudness(0.3, 3.0) < 0.02);
    }

    #[test]
    fn places_outside_are_silent() {
        assert_eq!(at(&[1.0; 8], 1000.0, 1.0), 0.0);
        assert_eq!(at(&[1.0; 8], -1000.0, 1.0), 0.0);
        assert_eq!(at(&[], 0.0, 1.0), 0.0);
    }
}

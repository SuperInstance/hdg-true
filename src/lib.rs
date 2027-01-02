//! True heading from lifted magnetic heading and a present variation pair.
//!
//! The caller lifts first. This crate consumes integers. It does not parse
//! NMEA. East variation adds. West variation subtracts. The result wraps
//! into `0..3600`. Missing variation is a refusal. Zero is not invented.
//!
//! The first HDG field is the compass sensor's own reading. When the sentence
//! also carries a deviation it has to be applied too. [`from_hdg`] does both steps
//! and is the call to start with. [`true_heading`] alone cannot tell that a
//! deviation was skipped.
//!
//! ```
//! use hdg_true::{true_heading, TrueError};
//!
//! assert_eq!(true_heading(1234, Some((23, 'W'))), Ok(1211));
//! assert_eq!(true_heading(1234, None), Err(TrueError::MissingVariation));
//! ```
//!
//! With a deviation of 1.2 degrees east, as in `$HCHDG,123.4,1.2,E,2.3,W*56`:
//!
//! ```
//! use hdg_true::from_hdg;
//!
//! let h = from_hdg(1234, Some((12, 'E')), Some((23, 'W'))).unwrap();
//! assert_eq!(h.magnetic_e1deg, 1246);
//! assert_eq!(h.true_e1deg, 1223);
//! ```

#![forbid(unsafe_code)]

use std::fmt;

/// Tenths of a degree in one full turn. Wrap uses this modulus.
pub const FULL_TURN_E1DEG: i64 = 3600;

/// Why true heading was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrueError {
    /// Variation was absent. The crate does not invent zero.
    MissingVariation,
    /// Magnetic heading was outside `0..=3600`.
    HeadingOutOfRange,
    /// Variation tenths were negative. Hemisphere carries the sign.
    NegativeVariation,
    /// Hemisphere was not `E` or `W`.
    BadHemisphere,
    /// The signed sum did not fit in `i64`.
    Overflow,
}

impl fmt::Display for TrueError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TrueError::MissingVariation => write!(f, "missing variation"),
            TrueError::HeadingOutOfRange => write!(f, "heading out of range"),
            TrueError::NegativeVariation => write!(f, "negative variation"),
            TrueError::BadHemisphere => write!(f, "variation hemisphere"),
            TrueError::Overflow => write!(f, "true heading overflow"),
        }
    }
}

impl std::error::Error for TrueError {}

/// Why a deviation was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum DeviationError {
    /// Sensor heading was outside `0..=3600`.
    HeadingOutOfRange,
    /// Deviation tenths were negative. Hemisphere carries the sign.
    NegativeDeviation,
    /// Hemisphere was not `E` or `W`.
    BadHemisphere,
    /// The signed sum did not fit in `i64`.
    Overflow,
}

impl fmt::Display for DeviationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DeviationError::HeadingOutOfRange => write!(f, "sensor heading out of range"),
            DeviationError::NegativeDeviation => write!(f, "negative deviation"),
            DeviationError::BadHemisphere => write!(f, "deviation hemisphere"),
            DeviationError::Overflow => write!(f, "magnetic heading overflow"),
        }
    }
}

impl std::error::Error for DeviationError {}

/// Apply a present deviation to a compass sensor's reading.
///
/// `sensor_e1deg` is the first HDG field, which `nmea-hdg` emits as
/// `heading_mag_e1deg`. `deviation` is `deviation_e1deg` and `deviation_hemi`.
/// Call this only when both were present. An empty deviation field says the
/// instrument did not report one. It does not say the deviation is zero.
///
/// East adds. West subtracts. The result wraps into `0..3600`.
pub fn magnetic_heading(sensor_e1deg: i64, deviation: (i64, char)) -> Result<i64, DeviationError> {
    if !(0..=FULL_TURN_E1DEG).contains(&sensor_e1deg) {
        return Err(DeviationError::HeadingOutOfRange);
    }
    let (tenths, hemi) = deviation;
    if tenths < 0 {
        return Err(DeviationError::NegativeDeviation);
    }
    let signed = match hemi {
        'E' => tenths,
        'W' => -tenths,
        _ => return Err(DeviationError::BadHemisphere),
    };
    let sum = sensor_e1deg
        .checked_add(signed)
        .ok_or(DeviationError::Overflow)?;
    Ok(wrap_e1deg(sum))
}

/// Return true heading in tenths of a degree.
///
/// `heading_mag_e1deg` is magnetic heading, with any reported deviation
/// already applied by [`magnetic_heading`]. `variation` is `Some`
/// only when both `variation_e1deg` and `variation_hemi` were present.
/// Pass `None` when that pair is absent.
///
/// East adds. West subtracts. A result below `0` adds `3600`. A result at
/// or above `3600` subtracts `3600`, repeating until the value is in
/// `0..3600`.
///
/// Heading is checked before the sum. Heading outside `0..=3600` is
/// [`TrueError::HeadingOutOfRange`]. `None` is
/// [`TrueError::MissingVariation`]. A present variation of `0` is a real
/// zero. Negative variation tenths are [`TrueError::NegativeVariation`].
pub fn true_heading(
    heading_mag_e1deg: i64,
    variation: Option<(i64, char)>,
) -> Result<i64, TrueError> {
    if !(0..=FULL_TURN_E1DEG).contains(&heading_mag_e1deg) {
        return Err(TrueError::HeadingOutOfRange);
    }
    let Some((tenths, hemi)) = variation else {
        return Err(TrueError::MissingVariation);
    };
    if tenths < 0 {
        return Err(TrueError::NegativeVariation);
    }
    let signed = match hemi {
        'E' => tenths,
        'W' => tenths.checked_neg().ok_or(TrueError::Overflow)?,
        _ => return Err(TrueError::BadHemisphere),
    };
    let sum = heading_mag_e1deg
        .checked_add(signed)
        .ok_or(TrueError::Overflow)?;
    Ok(wrap_e1deg(sum))
}

/// Both headings worked out from one HDG sentence by [`from_hdg`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct HdgHeading {
    /// Sensor reading with the deviation applied, if one was reported.
    pub magnetic_e1deg: i64,
    /// Magnetic heading with the variation applied.
    pub true_e1deg: i64,
    /// Whether the sentence reported a deviation. When false, both headings
    /// carry whatever error the compass has where it is mounted.
    pub deviation_applied: bool,
}

/// Why [`from_hdg`] gave no heading.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum HdgError {
    /// The deviation step was refused.
    Deviation(DeviationError),
    /// The variation step was refused. A missing variation lands here.
    Variation(TrueError),
}

impl fmt::Display for HdgError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HdgError::Deviation(reason) => reason.fmt(f),
            HdgError::Variation(reason) => reason.fmt(f),
        }
    }
}

impl std::error::Error for HdgError {}

/// Work out magnetic and true heading from everything one HDG sentence reports.
///
/// This does [`magnetic_heading`] and [`true_heading`] in the right order. You
/// must say what the deviation field held, so it cannot be left out by accident:
/// pass `None` when it was empty, and check
/// [`deviation_applied`](HdgHeading::deviation_applied) if that matters to you.
///
/// ```
/// use hdg_true::{from_hdg, HdgError, TrueError};
///
/// // $HCHDG,123.4,1.2,E,2.3,W*56
/// let h = from_hdg(1234, Some((12, 'E')), Some((23, 'W'))).unwrap();
/// assert_eq!((h.magnetic_e1deg, h.true_e1deg), (1246, 1223));
/// assert!(h.deviation_applied);
///
/// // Variation is still required.
/// let missing = from_hdg(1234, Some((12, 'E')), None);
/// assert_eq!(missing, Err(HdgError::Variation(TrueError::MissingVariation)));
/// ```
pub fn from_hdg(
    sensor_e1deg: i64,
    deviation: Option<(i64, char)>,
    variation: Option<(i64, char)>,
) -> Result<HdgHeading, HdgError> {
    let magnetic_e1deg = match deviation {
        Some(pair) => magnetic_heading(sensor_e1deg, pair).map_err(HdgError::Deviation)?,
        None if (0..=FULL_TURN_E1DEG).contains(&sensor_e1deg) => wrap_e1deg(sensor_e1deg),
        None => return Err(HdgError::Deviation(DeviationError::HeadingOutOfRange)),
    };
    let true_e1deg = true_heading(magnetic_e1deg, variation).map_err(HdgError::Variation)?;
    Ok(HdgHeading {
        magnetic_e1deg,
        true_e1deg,
        deviation_applied: deviation.is_some(),
    })
}

fn wrap_e1deg(value: i64) -> i64 {
    value.rem_euclid(FULL_TURN_E1DEG)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deviation_is_applied_before_variation() {
        assert_eq!(magnetic_heading(1234, (12, 'E')), Ok(1246));
        assert_eq!(magnetic_heading(1234, (12, 'W')), Ok(1222));
        assert_eq!(true_heading(1246, Some((23, 'W'))), Ok(1223));
        assert_eq!(magnetic_heading(3595, (12, 'E')), Ok(7));
        assert_eq!(magnetic_heading(5, (12, 'W')), Ok(3593));
    }

    #[test]
    fn bad_deviation_is_refused() {
        assert_eq!(
            magnetic_heading(3601, (0, 'E')),
            Err(DeviationError::HeadingOutOfRange)
        );
        assert_eq!(
            magnetic_heading(1, (-1, 'E')),
            Err(DeviationError::NegativeDeviation)
        );
        assert_eq!(
            magnetic_heading(1, (1, 'N')),
            Err(DeviationError::BadHemisphere)
        );
        assert_eq!(
            magnetic_heading(1, (i64::MAX, 'E')),
            Err(DeviationError::Overflow)
        );
        assert!(magnetic_heading(3600, (i64::MAX, 'W')).is_ok());
    }

    #[test]
    fn west_variation_subtracts_1234_minus_23() {
        assert_eq!(true_heading(1234, Some((23, 'W'))), Ok(1211));
        assert_ne!(true_heading(1234, Some((23, 'W'))), Ok(1257));
    }

    #[test]
    fn missing_variation_is_refused() {
        assert_eq!(true_heading(1234, None), Err(TrueError::MissingVariation));
    }

    #[test]
    fn present_zero_variation_returns_magnetic_heading() {
        assert_eq!(true_heading(1234, Some((0, 'E'))), Ok(1234));
        assert_eq!(true_heading(1234, Some((0, 'W'))), Ok(1234));
        assert_ne!(true_heading(1234, None), true_heading(1234, Some((0, 'W'))));
    }

    #[test]
    fn east_variation_adds() {
        assert_eq!(true_heading(1234, Some((23, 'E'))), Ok(1257));
    }

    #[test]
    fn wrap_across_zero() {
        assert_eq!(true_heading(10, Some((23, 'W'))), Ok(3587));
    }

    #[test]
    fn wrap_across_3600() {
        assert_eq!(true_heading(3590, Some((23, 'E'))), Ok(13));
    }

    #[test]
    fn heading_3600_with_zero_wraps_to_zero() {
        assert_eq!(true_heading(3600, Some((0, 'E'))), Ok(0));
    }

    #[test]
    fn heading_outside_range_is_refused_before_the_sum() {
        assert_eq!(
            true_heading(-1, Some((23, 'W'))),
            Err(TrueError::HeadingOutOfRange)
        );
        assert_eq!(
            true_heading(3601, Some((23, 'E'))),
            Err(TrueError::HeadingOutOfRange)
        );
        assert_eq!(true_heading(-1, None), Err(TrueError::HeadingOutOfRange));
    }

    #[test]
    fn negative_variation_tenths_are_refused() {
        assert_eq!(
            true_heading(1234, Some((-23, 'W'))),
            Err(TrueError::NegativeVariation)
        );
        assert_eq!(
            true_heading(1234, Some((-1, 'E'))),
            Err(TrueError::NegativeVariation)
        );
    }

    #[test]
    fn hemisphere_must_be_e_or_w() {
        assert_eq!(
            true_heading(1234, Some((23, 'N'))),
            Err(TrueError::BadHemisphere)
        );
    }

    #[test]
    fn overflow_is_refused() {
        assert_eq!(
            true_heading(1234, Some((i64::MAX, 'E'))),
            Err(TrueError::Overflow)
        );
    }

    #[test]
    fn errors_are_distinct() {
        assert_ne!(TrueError::MissingVariation, TrueError::HeadingOutOfRange);
        assert_eq!(TrueError::MissingVariation.to_string(), "missing variation");
        assert_eq!(
            TrueError::NegativeVariation.to_string(),
            "negative variation"
        );
    }
}

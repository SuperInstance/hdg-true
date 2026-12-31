//! True heading from lifted magnetic heading and a present variation pair.
//!
//! The caller lifts first. This crate consumes integers. It does not parse
//! NMEA. East variation adds. West variation subtracts. The result wraps
//! into `0..3600`. Missing variation is a refusal. Zero is not invented.
//! Deviation is not an input and is not added.
//!
//! ```
//! use hdg_true::{true_heading, TrueError};
//!
//! assert_eq!(true_heading(1234, Some((23, 'W'))), Ok(1211));
//! assert_eq!(true_heading(1234, None), Err(TrueError::MissingVariation));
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

/// Return true heading in tenths of a degree.
///
/// `heading_mag_e1deg` is lifted magnetic heading. `variation` is `Some`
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

fn wrap_e1deg(value: i64) -> i64 {
    value.rem_euclid(FULL_TURN_E1DEG)
}

#[cfg(test)]
mod tests {
    use super::*;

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

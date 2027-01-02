# hdg-true agent contract

## Call

- `true_heading(heading_mag_e1deg: i64, variation: Option<(i64, char)>) -> Result<i64, TrueError>`
- `from_hdg(sensor_e1deg: i64, deviation: Option<(i64, char)>, variation: Option<(i64, char)>) -> Result<HdgHeading, HdgError>` for an HDG sentence. Prefer it: it applies deviation, then variation, and reports `deviation_applied`.
- `variation` is `Some((tenths, hemi))` only when both `variation_e1deg` and `variation_hemi` exist
- `hemi` is `E` or `W`
- `FULL_TURN_E1DEG` is `3600`
- `TrueError::MissingVariation`
- `TrueError::HeadingOutOfRange`
- `TrueError::NegativeVariation`
- `TrueError::BadHemisphere`
- `TrueError::Overflow`

The caller lifts first. Pass the lifted integers. Do not parse NMEA here. Do not call a lifter from the library.

Pass `None` when the variation pair is absent. Pass `Some((0, hemi))` when the pair is present and the tenths are zero.

## Success

`Ok(true_e1deg)` is true heading in tenths of a degree, wrapped into `0..3600`.

- East variation adds: `heading_mag_e1deg + tenths`
- West variation subtracts: `heading_mag_e1deg - tenths`
- A result below `0` adds `3600`
- A result at or above `3600` subtracts `3600`

Heading `1234` with variation `23` `W` returns `Ok(1211)`. The same heading with `23` `E` returns `Ok(1257)`.

The returned integer is true heading. It is not an HDT fact and it is not `heading_e1deg`.

## Failure

| Error | Meaning |
|---|---|
| `TrueError::MissingVariation` | `variation` was `None`. True heading is refused. Zero is not invented. |
| `TrueError::HeadingOutOfRange` | heading was outside `0..=3600`. Checked before the sum. |
| `TrueError::NegativeVariation` | variation tenths were negative. Hemisphere carries the sign. |
| `TrueError::BadHemisphere` | hemisphere was not `E` or `W`. |
| `TrueError::Overflow` | the signed sum did not fit in `i64`. |

On any error, return no true heading. Keep `heading_mag_e1deg` as magnetic heading. Do not retry a missing variation as `Some((0, 'E'))`.

## Invariants

- `heading_mag_e1deg` is magnetic heading. It is not true heading until variation is applied.
- A missing variation is not zero.
- A present variation of `0` is a real zero. `true_heading(1234, Some((0, 'W')))` returns `Ok(1234)`.
- East adds. West subtracts. Heading `1234` with `23` `W` is `1211`, and `1257` is the east result.
- Wrap lands in `0..3600`. Heading `10` with `23` `W` returns `3587`. Heading `3590` with `23` `E` returns `13`.
- Heading `3600` is accepted, matching `nmea-hdg`. With present zero it wraps to `0`.
- Heading is refused outside `0..=3600` before the sum.
- Negative variation tenths are refused.
- `true_heading` does not take a deviation. `from_hdg` does. To do it by hand, first call `magnetic_heading(sensor_e1deg, (tenths, hemi)) -> Result<i64, DeviationError>`. An empty deviation field is not zero.
- Integers stay integers. Do not round-trip them through floating point before a later equality check.
- This arithmetic does not belong inside the lifter.
- The library does not emit facts.

## Out of scope

NMEA parsing, checksums, serial I/O, calling a lifter from the library, inventing a missing deviation, inventing a missing variation, emitting an HDT fact, treating HDG as HDT, unit conversion, query answering, and certifying a compass.

## does-not-prove

`Ok(true_e1deg)` does not prove that the compass is certified.

A successful sum does not prove that HDG is HDT.

A successful sum does not prove that a missing variation was zero. A missing variation is a refusal.

A computed true heading does not prove that an HDT sentence was received. This crate does not emit an HDT fact.

This crate does not prove that true-heading arithmetic belongs inside the lifter. The caller lifts first. This crate consumes the integers.

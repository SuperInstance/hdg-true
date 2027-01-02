# hdg-true guide

## Why true heading is a separate job

An HDG sentence reports the compass sensor's reading. Optional deviation and variation stay separate facts. Magnetic heading is the reading plus east deviation, or minus west deviation. True heading is magnetic heading plus east variation, or magnetic heading minus west variation. A lifter that keeps those facts separate leaves the sum to the caller.

`nmea-hdg` lifts HDG. It does not add variation to heading. `nmea-course` lifts HDT as `heading_e1deg` from a different sentence. `hdg-true` is the caller sum. It takes integers. It does not parse NMEA. The caller lifts first.

Published `nmea-hdg` 0.1.0 on `$HCHDG,123.4,1.2,E,2.3,W*56` emits `heading_mag_e1deg` `1234`, `deviation_e1deg` `12`, `deviation_hemi` `E`, `variation_e1deg` `23`, and `variation_hemi` `W`. On `$HCHDG,123.4,1.2,E,,*2E` it emits heading and deviation, and no variation pair. This crate consumes the heading and the variation pair. Deviation is unused.

## The call

`true_heading(heading_mag_e1deg, variation)` needs magnetic heading and a present variation pair:

```text
east: true = heading_mag_e1deg + variation_e1deg
west: true = heading_mag_e1deg - variation_e1deg
```

Then wrap into `0..3600`:

```text
below 0: add 3600
at or above 3600: subtract 3600
```

Heading `1234` with variation `23` `W` is `1211`. Adding west would yield `1257`, which is the east result.

## Missing variation

`variation` is `Option<(i64, char)>`. `None` means the variation pair was absent. The crate returns `Err(TrueError::MissingVariation)`. It does not invent `0`.

A present variation of `0` is different. `Some((0, 'E'))` and `Some((0, 'W'))` are a real zero. True heading then equals magnetic heading, except that heading `3600` wraps to `0`.

| Variation argument | Meaning | True heading from `1234` |
|---|---|---|
| `None` | variation pair absent | refused: missing variation |
| `Some((0, 'W'))` | variation present and zero | `Ok(1234)` |
| `Some((23, 'W'))` | west variation present | `Ok(1211)` |
| `Some((23, 'E'))` | east variation present | `Ok(1257)` |

Keep magnetic heading after a missing-variation refusal. The HDG reading is still magnetic heading.

## Range checks

Heading is checked before the sum. Published `nmea-hdg` 0.1.0 stores heading `0` through `3600` tenths, including `360.0` as `3600`. This crate accepts that same closed range. Heading `-1` or `3601` is `HeadingOutOfRange`.

Variation tenths are a magnitude. A negative tenth is `NegativeVariation`. Hemisphere `E` or `W` supplies the sign. Any other hemisphere letter is `BadHemisphere`.

## Wrap

Heading `10` with `23` `W` sums to `-13`. The result is below `0`, so the crate adds `3600` and returns `3587`.

Heading `3590` with `23` `E` sums to `3613`. The result is at or above `3600`, so the crate subtracts `3600` and returns `13`.

Heading `3600` with present zero sums to `3600` and wraps to `0`.

## Worked missing variation

Published `nmea-hdg` 0.1.0 lift of `$HCHDG,123.4,1.2,E,,*2E` yields `heading_mag_e1deg = 1234` and no variation pair.

```rust
use hdg_true::{true_heading, TrueError};

assert_eq!(
    true_heading(1234, None),
    Err(TrueError::MissingVariation)
);
```

A later display that needs true heading must wait for a variation pair. Filling `0` would invent a measurement the sentence did not carry.

## Worked west variation

Published `nmea-hdg` 0.1.0 lift of `$HCHDG,123.4,1.2,E,2.3,W*56` yields `heading_mag_e1deg = 1234` and variation `23` `W`. Deviation `12` `E` is present: `magnetic_heading(1234, (12, 'E'))` is `1246`, and true heading from that is `1223`. The example below leaves it out to show the variation step alone.

```rust
use hdg_true::true_heading;

assert_eq!(true_heading(1234, Some((23, 'W'))), Ok(1211));
```

## Composing with a lifter

1. Lift the sentence.
2. Read `heading_mag_e1deg`.
3. Read `variation_e1deg` and `variation_hemi` only if both facts exist.
4. If both deviation facts exist, call `magnetic_heading` first. Then call `true_heading`.
5. On success, keep magnetic heading and true heading as separate integers.
6. Do not write the result as an HDT fact.

The lifter stays a lifter. This arithmetic does not belong inside the lifter. HDG is not HDT.

## What a successful true heading does not prove

The compass is not certified. HDG is not HDT. A missing variation is not zero. This crate does not convert units.

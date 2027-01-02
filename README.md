# hdg-true

[Source](https://github.com/SuperInstance/hdg-true) · [API docs](https://docs.rs/hdg-true) · [crates.io](https://crates.io/crates/hdg-true)

`hdg-true` returns true heading from lifted magnetic heading and a present variation pair. The result is integer tenths of a degree, wrapped into `0..3600`. East variation adds. West variation subtracts. If variation is absent, true heading is refused. The crate does not invent zero.

This crate does not parse NMEA. The caller lifts first, then passes the integers. `nmea-hdg` on `$HCHDG,123.4,1.2,E,2.3,W*56` emits `heading_mag_e1deg` `1234`, `variation_e1deg` `23`, and `variation_hemi` `W`. It also emits the deviation, `12` `E`. This crate consumes those integers. The first HDG field is the compass sensor's own reading, so a reported deviation has to be applied too: `from_hdg` does both. Community parsers such as `nmea` 0.8.0 already parse HDG as floats. This crate consumes lifted integers and refuses a missing variation.

This is an independent crate. The library has no dependencies. A test may lift with `nmea-hdg` and then call `true_heading`.

## Install

```sh
cargo add hdg-true
```

The library name is `hdg_true`. The crate is independent.

```rust
use hdg_true::{true_heading, TrueError};

let heading_mag_e1deg = 1234;
let variation = Some((23, 'W'));
match true_heading(heading_mag_e1deg, variation) {
    Ok(true_e1deg) => println!("true heading {true_e1deg}"),
    Err(TrueError::MissingVariation) => {
        println!("true heading refused: missing variation")
    }
    Err(reason) => println!("true heading refused: {reason}"),
}
```

## Start here: one HDG sentence, one call

```rust
use hdg_true::from_hdg;

// $HCHDG,123.4,1.2,E,2.3,W*56
let h = from_hdg(1234, Some((12, 'E')), Some((23, 'W'))).unwrap();
assert_eq!(h.magnetic_e1deg, 1246);
assert_eq!(h.true_e1deg, 1223);
assert!(h.deviation_applied);
```

Since 0.1.3. You have to say what the deviation field held, so it cannot be left out by accident. Pass `None` when it was empty; `deviation_applied` is then false. `true_heading` alone gives `1211` here and cannot warn you.

## Level 1 — apply a present variation

`true_heading(heading_mag_e1deg, variation)` needs a heading in `0..=3600` and a present pair `(tenths, hemi)`. Heading `1234` with variation `23` `W` returns `1211`. The same heading with `23` `E` returns `1257`. A present variation of `0` is a real zero and returns the magnetic heading, after wrap when the heading is `3600`.

A result below `0` adds `3600`. A result at or above `3600` subtracts `3600`. Heading `10` with `23` `W` returns `3587`. Heading `3590` with `23` `E` returns `13`.

## Level 2 — missing variation and range refusals

| Call | Result |
|---|---|
| `true_heading(1234, Some((23, 'W')))` | `Ok(1211)` |
| `true_heading(1234, Some((23, 'E')))` | `Ok(1257)` |
| `true_heading(1234, Some((0, 'W')))` | `Ok(1234)` |
| `true_heading(1234, None)` | `Err(TrueError::MissingVariation)` |
| `true_heading(10, Some((23, 'W')))` | `Ok(3587)` |
| `true_heading(3590, Some((23, 'E')))` | `Ok(13)` |
| `true_heading(-1, Some((23, 'W')))` | `Err(TrueError::HeadingOutOfRange)` |
| `true_heading(1234, Some((-23, 'W')))` | `Err(TrueError::NegativeVariation)` |

`MissingVariation` is a refusal. Do not replace `None` with `Some((0, 'E'))`. A missing variation is not zero.

Heading is checked before the sum. Variation tenths stay non-negative. Hemisphere `E` or `W` carries the sign.

## Level 3 — lift first, then apply variation

1. Lift the HDG sentence with the caller's lifter.
2. Keep `heading_mag_e1deg` as magnetic heading.
3. Pass `Some((variation_e1deg, hemi))` only when both variation facts were emitted.
4. Pass `None` when the variation pair is absent.
5. Do the same for the deviation pair, and call `from_hdg(heading_mag_e1deg, deviation, variation)`. For the sentence above it gives magnetic `1246` and true `1223`, and `deviation_applied` is true.
6. Use true heading only on `Ok`. The integer is not an HDT fact.

This crate does not call a lifter in the library. True-heading arithmetic stays outside the lifter.

## Level 4 — what a successful true heading does not prove

`Ok(true_e1deg)` shows that a variation pair was present, that the heading was in range, and that the signed sum wrapped into `0..3600`. The compass is not certified. It does not show that a reported deviation was applied. HDG is not HDT. A missing variation is not zero. A computed true heading is not an HDT sentence and is not `heading_e1deg`.

The tests cover the `1234` / `23` `W` case, missing variation, present zero variation, east adds, and wrap across `0` and `3600`.

## For agents

1. Call `true_heading` with the lifted integers. Do not parse NMEA in this crate.
2. On `MissingVariation`, keep magnetic heading. Do not invent zero.
3. East adds. West subtracts. Heading `1234` with `23` `W` is `1211`.
4. For an HDG sentence call `from_hdg`, which applies a reported deviation before the variation. Do not invent one when the field was empty. Do not emit an HDT fact.
5. Read [docs/guide.md](docs/guide.md) for the sum and wrap, and [docs/agents.md](docs/agents.md) for the call contract.

## Related crates

- [`nmea-hdg`](https://crates.io/crates/nmea-hdg): lifts the heading and variation this crate adds
- [`nmea-course`](https://crates.io/crates/nmea-course): lifts HDT, a true heading sent by the instrument
- [`dpt-surface`](https://crates.io/crates/dpt-surface): the same kind of checked sum, for depth

## License

MIT OR Apache-2.0.

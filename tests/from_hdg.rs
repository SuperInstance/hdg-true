use hdg_true::*;

const SIGNS: [(char, i64); 2] = [('E', 1), ('W', -1)];

/// Against plain arithmetic, for every heading and a spread of both corrections.
#[test]
fn matches_the_sum_for_every_heading() {
    for sensor in 0..=3600 {
        for dev in [0, 12, 1800] {
            for var in [0, 23, 1795] {
                for (dh, ds) in SIGNS {
                    for (vh, vs) in SIGNS {
                        let h = from_hdg(sensor, Some((dev, dh)), Some((var, vh))).unwrap();
                        assert_eq!(h.magnetic_e1deg, (sensor + ds * dev + 3600) % 3600);
                        assert_eq!(h.true_e1deg, (sensor + ds * dev + vs * var + 7200) % 3600);
                        assert!(h.deviation_applied);
                    }
                }
            }
        }
    }
}

#[test]
fn an_empty_deviation_is_reported_not_hidden() {
    let h = from_hdg(1234, None, Some((23, 'W'))).unwrap();
    assert_eq!((h.magnetic_e1deg, h.true_e1deg), (1234, 1211));
    assert!(!h.deviation_applied);
    let zero = from_hdg(1234, Some((0, 'E')), Some((23, 'W'))).unwrap();
    assert!(
        zero.deviation_applied,
        "a reported zero is not an empty field"
    );
}

#[test]
fn each_refusal_says_which_step() {
    use DeviationError as D;
    use TrueError as T;
    let v = Some((23, 'W'));
    for (got, want) in [
        (
            from_hdg(3601, None, v),
            HdgError::Deviation(D::HeadingOutOfRange),
        ),
        (
            from_hdg(-1, Some((1, 'E')), v),
            HdgError::Deviation(D::HeadingOutOfRange),
        ),
        (
            from_hdg(0, Some((-1, 'E')), v),
            HdgError::Deviation(D::NegativeDeviation),
        ),
        (
            from_hdg(0, Some((1, 'N')), v),
            HdgError::Deviation(D::BadHemisphere),
        ),
        (
            from_hdg(0, None, None),
            HdgError::Variation(T::MissingVariation),
        ),
        (
            from_hdg(0, None, Some((1, 'N'))),
            HdgError::Variation(T::BadHemisphere),
        ),
    ] {
        assert_eq!(got, Err(want));
    }
    assert_eq!(
        from_hdg(0, None, None).unwrap_err().to_string(),
        "missing variation"
    );
}

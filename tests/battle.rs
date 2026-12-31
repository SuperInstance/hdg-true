use hdg_true::{true_heading, TrueError};
use nmea_hdg::{lift_sentence, Arg, Lifted};

fn int_pred(facts: &[nmea_hdg::Fact], pred: &str) -> i64 {
    match facts.iter().find(|f| f.pred == pred).map(|f| &f.args[1]) {
        Some(Arg::Int(value)) => *value,
        other => panic!("{pred}: {other:?}"),
    }
}

fn atom_pred<'a>(facts: &'a [nmea_hdg::Fact], pred: &str) -> &'a str {
    match facts.iter().find(|f| f.pred == pred).map(|f| &f.args[1]) {
        Some(Arg::Atom(value)) => value,
        other => panic!("{pred}: {other:?}"),
    }
}

fn hemi_char(letter: &str) -> char {
    let mut chars = letter.chars();
    let hemi = chars.next().expect("hemisphere letter");
    assert!(chars.next().is_none(), "hemisphere is one letter");
    hemi
}

#[test]
fn heading_1234_with_variation_23_west_is_1211() {
    assert_eq!(true_heading(1234, Some((23, 'W'))), Ok(1211));
    assert_ne!(true_heading(1234, Some((23, 'W'))), Ok(1257));
}

#[test]
fn missing_variation_refuses() {
    assert_eq!(true_heading(1234, None), Err(TrueError::MissingVariation));
}

#[test]
fn present_zero_variation_returns_the_magnetic_heading() {
    assert_eq!(true_heading(1234, Some((0, 'W'))), Ok(1234));
    assert_eq!(true_heading(450, Some((0, 'E'))), Ok(450));
}

#[test]
fn present_zero_is_distinct_from_missing() {
    assert_eq!(true_heading(1234, Some((0, 'E'))), Ok(1234));
    assert_eq!(true_heading(1234, None), Err(TrueError::MissingVariation));
}

#[test]
fn east_adds() {
    assert_eq!(true_heading(1234, Some((23, 'E'))), Ok(1257));
}

#[test]
fn wrap_across_zero_adds_3600() {
    assert_eq!(true_heading(10, Some((23, 'W'))), Ok(3587));
}

#[test]
fn wrap_across_3600_subtracts_3600() {
    assert_eq!(true_heading(3590, Some((23, 'E'))), Ok(13));
}

#[test]
fn heading_outside_0_through_3600_is_refused() {
    assert_eq!(
        true_heading(-1, Some((0, 'E'))),
        Err(TrueError::HeadingOutOfRange)
    );
    assert_eq!(
        true_heading(3601, Some((0, 'W'))),
        Err(TrueError::HeadingOutOfRange)
    );
}

#[test]
fn negative_variation_tenths_are_refused() {
    assert_eq!(
        true_heading(1234, Some((-23, 'W'))),
        Err(TrueError::NegativeVariation)
    );
}

#[test]
fn lifted_hdg_then_true_heading_ignores_deviation() {
    let line = "$HCHDG,123.4,1.2,E,2.3,W*56";
    match lift_sentence("nmea1", line) {
        Lifted::Facts(facts) => {
            let heading = int_pred(&facts, "heading_mag_e1deg");
            let variation = int_pred(&facts, "variation_e1deg");
            let hemi = hemi_char(atom_pred(&facts, "variation_hemi"));
            assert_eq!(heading, 1234);
            assert_eq!(variation, 23);
            assert_eq!(hemi, 'W');
            assert_eq!(int_pred(&facts, "deviation_e1deg"), 12);
            assert_eq!(atom_pred(&facts, "deviation_hemi"), "E");
            assert_eq!(true_heading(heading, Some((variation, hemi))), Ok(1211));
            assert!(facts.iter().all(|f| f.pred != "heading_e1deg"));
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn lifted_hdg_without_variation_refuses_true_heading() {
    let line = "$HCHDG,123.4,1.2,E,,*2E";
    match lift_sentence("nmea1", line) {
        Lifted::Facts(facts) => {
            let heading = int_pred(&facts, "heading_mag_e1deg");
            assert_eq!(heading, 1234);
            assert!(facts.iter().all(|f| f.pred != "variation_e1deg"));
            assert!(facts.iter().all(|f| f.pred != "variation_hemi"));
            let variation: Option<(i64, char)> = None;
            assert_eq!(
                true_heading(heading, variation),
                Err(TrueError::MissingVariation)
            );
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn lifted_present_zero_variation_returns_magnetic_heading() {
    let line = "$HCHDG,360.0,0.0,E,0.0,W*55";
    match lift_sentence("nmea1", line) {
        Lifted::Facts(facts) => {
            let heading = int_pred(&facts, "heading_mag_e1deg");
            let variation = int_pred(&facts, "variation_e1deg");
            let hemi = hemi_char(atom_pred(&facts, "variation_hemi"));
            assert_eq!(heading, 3600);
            assert_eq!(variation, 0);
            assert_eq!(true_heading(heading, Some((variation, hemi))), Ok(0));
        }
        other => panic!("{other:?}"),
    }
}

use super::*;

#[test]
fn seoul_december_transit() {
    let r = simulate(&Scene::default(), WINTER);
    assert!((r.transit_alt - 29.1).abs() < 0.3);
}
#[test]
fn seoul_june_transit() {
    assert!((simulate(&Scene::default(), 172).transit_alt - 76.).abs() < 0.3);
}
#[test]
fn equinox_sunrise_faces_east() {
    let s = Scene::default();
    let rise = simulate(&s, 80).rise;
    assert!((sun(&s, 80, rise.into()).az - 90.).abs() < 2.);
}
#[test]
fn unobstructed_south_passes() {
    let r = simulate(&Scene::default(), WINTER);
    assert!(r.passes());
    assert_eq!((r.continuous, r.total), (360, 480));
}
fn blocked() -> Scene {
    Scene {
        blocks: vec![Building {
            distance: 10.,
            height: 70.,
            width: 100.,
            offset: 0.,
        }],
        ..Scene::default()
    }
}
#[test]
fn tall_obstruction_blocks_all() {
    let r = simulate(&blocked(), WINTER);
    assert_eq!(r.total, 0);
    assert!(!r.passes());
    assert!(r.transit_alt > 0.);
}
#[test]
fn higher_floors_can_only_help() {
    let mut s = blocked();
    let mut prev = 0;
    for floor in 1..=30 {
        s.floor = floor;
        let r = simulate(&s, WINTER);
        assert!(r.total >= prev);
        prev = r.total;
    }
    assert_eq!(prev, 480);
}
#[test]
fn north_gets_nothing_in_winter() {
    let r = simulate(
        &Scene {
            az: 0.,
            ..Scene::default()
        },
        WINTER,
    );
    assert_eq!((r.continuous, r.total), (0, 0));
    assert!(r.rise > 400);
}
#[test]
fn invalid_input_is_bounded() {
    let mut s = blocked();
    s.lat = f64::NAN;
    s.floor = 0;
    s.lon = f64::INFINITY;
    s.height = -5.;
    s.blocks[0].distance = f64::NEG_INFINITY;
    let r = simulate(&s, u16::MAX);
    assert!(r.transit_alt.is_finite() && r.rise > 0 && r.total <= 480);
}
#[test]
fn either_threshold_suffices() {
    for (continuous, total, pass) in [(119, 239, false), (120, 120, true), (90, 240, true)] {
        assert_eq!(
            Report {
                continuous,
                total,
                ..Report::default()
            }
            .passes(),
            pass
        );
    }
}
#[test]
fn longitude_moves_kst() {
    let mut s = Scene::default();
    let t = simulate(&s, WINTER).rise;
    s.lon += 3.;
    assert_eq!(t - simulate(&s, WINTER).rise, 12);
}

#[test]
fn mitigation_is_verified() {
    let s = blocked();
    let r = simulate(&s, WINTER);
    let (floor, trial) = mitigation(&s, &r).unwrap();
    assert!(trial.passes());
    let mut changed = s;
    changed.floor = floor;
    assert_eq!(trial.total, simulate(&changed, WINTER).total);
    changed.floor -= 1;
    assert!(!simulate(&changed, WINTER).passes());
}
#[test]
fn share_round_trip_and_invalid_versions() {
    let snap = Snapshot {
        scene: blocked(),
        pin: Some(Scene::default()),
        date: 3,
        time: 1200,
    };
    assert_eq!(Snapshot::decode(&snap.encode()), Some(snap));
    for bad in [
        "",
        "#v2;1;0;1;",
        "#v1;1;9999;37,127,7,3,180,4,2;",
        "#v1;1;0;NaN,127,7,3,180,4,2;",
    ] {
        assert!(Snapshot::decode(bad).is_none());
    }
}
#[test]
fn hourly_causes_and_clipping() {
    let r = simulate(&blocked(), WINTER);
    assert_eq!(r.hourly[0], Cause::Horizon);
    assert_eq!(r.hourly[12], Cause::Block(0));
    let north = Scene {
        az: 0.,
        ..Scene::default()
    };
    assert_eq!(simulate(&north, WINTER).hourly[12], Cause::Angle);
    let summer = simulate(&Scene::default(), 172);
    assert!(summer.full() > summer.total);
}

#[test]
fn reference_windows_clip_intervals_independently() {
    let mut r = Report::default();
    r.record(420, 660);
    r.record(890, 980);
    assert_eq!((r.continuous, r.total, r.full()), (120, 250, 330));
    assert_eq!(r.verdict(), "아슬아슬");
}

#[test]
fn offset_clockwise_from_south_blocks_western_sun() {
    let mut s = blocked();
    s.blocks[0].width = 6.;
    s.blocks[0].offset = 40.;
    assert_eq!(exposure(&s, Sun { az: 220., alt: 15. }), Cause::Block(0));
    assert_eq!(exposure(&s, Sun { az: 140., alt: 15. }), Cause::Direct);
}

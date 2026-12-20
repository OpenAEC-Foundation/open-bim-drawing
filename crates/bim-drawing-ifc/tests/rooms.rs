mod semantic_support;
use bim_drawing_ifc::semantics::*;
use semantic_support::*;
#[test]
fn repeated_office() {
    let idx = index(ROOMS);
    let rows = idx.spaces(StoreyScope::All).unwrap();
    let ids = |i: usize| {
        idx.spaces(StoreyScope::One(idx.storeys()[i].identity.key.clone()))
            .unwrap()
            .iter()
            .map(|r| r.identity.key.step_id())
            .collect::<Vec<_>>()
    };
    assert_eq!(ids(0), [15, 16]);
    assert_eq!(ids(1), [25]);
    assert!(rows
        .iter()
        .all(|r| r.long_name.as_deref() == Some("Office")));
    assert_eq!(rows[0].name.as_deref(), Some("0.01"));
    assert_eq!(rows[0].placement, Placement::Missing);
    let Placement::WorldMetres(m) = rows[2].placement else {
        panic!()
    };
    assert_eq!([m[0][3], m[1][3], m[2][3]], [1., 2., 3.]);
    assert_eq!(m[1][0], 1.);
    assert!(idx
        .spaces(StoreyScope::One(rows[0].identity.key.clone()))
        .is_err());
    assert!(index(&ROOMS.replace("Office", "Studio"))
        .spaces(StoreyScope::One(idx.storeys()[0].identity.key.clone()))
        .is_err());
}
#[test]
fn damaged_membership_and_placement() {
    for (target, count) in [("#16", 2), ("#999", 2), ("#12", 0)] {
        let i = index(&ROOMS.replace("#12,(#15)", &format!("{target},(#15)")));
        assert_eq!(i.spaces(StoreyScope::Unresolved).unwrap().len(), count);
    }
    let conflict = index(&ROOMS.replace("#19,(#25)", "#19,(#25,#15)"));
    assert_eq!(conflict.spaces(StoreyScope::Unresolved).unwrap().len(), 2);
    let unassigned = index(&ROOMS.replace("#12,(#15)", "#11,(#15)"));
    assert_eq!(unassigned.spaces(StoreyScope::Unresolved).unwrap().len(), 2);
    let fallback = index(
        &ROOMS
            .replace("#11,(#12)", "#11,(#12,#19)")
            .replace("#19,(#25)", "#11,(#19)")
            .replace("(#20,#21,#47),#12", "(#20,#21,#47,#25),#12"),
    );
    assert_eq!(
        fallback
            .spaces(StoreyScope::One(fallback.storeys()[0].identity.key.clone()))
            .unwrap()
            .len(),
        3
    );
    let cyclic = index(&ROOMS.replace("IFCLOCALPLACEMENT($,#53)", "IFCLOCALPLACEMENT(#57,#53)"));
    assert_eq!(
        cyclic.spaces(StoreyScope::All).unwrap()[2].placement,
        Placement::Invalid
    );
}

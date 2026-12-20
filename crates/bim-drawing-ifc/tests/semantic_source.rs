mod semantic_support;
#[allow(dead_code)]
mod support;
use bim_drawing_ifc::{ifc_source_revision, semantics::*};
use semantic_support::*;
#[test]
fn source_scope() {
    let bytes = include_bytes!("fixtures/two-walls.ifc");
    let model = support::load(bytes);
    let read = |b: &[u8], s: &_| read_semantics(b, s, &SemanticRequest::default());
    let idx = read(bytes, &source()).unwrap();
    assert_eq!(idx.source_revision(), ifc_source_revision(bytes));
    assert!(idx.matches(&model));
    let mut other = source();
    other.identity.value.push('a');
    assert!(!read(bytes, &other).unwrap().matches(&model));
    other = source();
    other.coordinate_system.value.push('b');
    assert!(!read(bytes, &other).unwrap().matches(&model));
    let bom = [b"\xef\xbb\xbf".as_slice(), bytes].concat();
    assert!(!read(&bom, &source()).unwrap().matches(&model));
    assert!(read(&bytes[..100], &source()).is_err());
    assert!(read(ROOMS.replace("#16=", "#15=").as_bytes(), &source()).is_err());
}
#[test]
fn non_drawable_duplicate() {
    for id in ["0000000000000000000015", "invalid"] {
        let idx = index(&ROOMS.replace("0000000000000000000012", id));
        let row = &idx.storeys()[0];
        assert_eq!(row.identity.raw_global_id.as_deref(), Some(id));
        assert!(row.identity.unique_global_id().is_none());
        assert!(idx
            .diagnostics()
            .iter()
            .any(|d| d.object_step_id == Some(12)));
    }
}
#[test]
fn combined_read() {
    let req = SemanticRequest::default();
    let all = req.clone().with_relationships();
    let read = |s: &str, r: &_| read_semantics(s.as_bytes(), &source(), r);
    let first = read(ROOMS, &req).unwrap();
    let good = read(ROOMS, &all).unwrap();
    let room = &first.spaces(StoreyScope::All).unwrap()[0].identity.key;
    assert!(matches!(
        first.boundaries(room),
        Err(QueryError::NotRequested)
    ));
    assert_eq!(good.boundaries(room).unwrap()[0].relation.step_id(), 23);
    assert_eq!(good.relationship_counts().unwrap().boundaries, 2);
    for s in first.spaces(StoreyScope::All).unwrap() {
        let query = |i: &SemanticIndex| {
            i.room_values(&s.identity.key, &RoomMapping::default())
                .unwrap()
        };
        let (a, b) = (query(&first), query(&good));
        assert_eq!(
            (a.display_name, a.net, a.gross),
            (b.display_name, b.net, b.gross)
        );
    }
    let mut other = source();
    other.coordinate_system.value.push('b');
    let second = read_semantics(ROOMS.as_bytes(), &other, &all).unwrap();
    assert!(matches!(
        second.boundaries(room),
        Err(QueryError::ForeignSource)
    ));
    assert!(read(&ROOMS.replace("#23=", "#20="), &all).is_err());
    assert_eq!(good.boundaries(room).unwrap().len(), 1);
}

#[test]
fn repeated_openings_have_linear_evidence_and_an_explicit_budget() {
    use std::fmt::Write;
    const N: usize = 512;
    let base = include_str!("fixtures/semantics/openings.ifc");
    let mut s = base.split("#50=").next().unwrap().to_string();
    for i in 0..N {
        let v = 1000 + i;
        let f = 2000 + i;
        writeln!(s,"#{v}=IFCRELVOIDSELEMENT('{v:022}',$,$,$,#20,#30);\n#{f}=IFCRELFILLSELEMENT('{f:022}',$,$,$,#30,#40);").unwrap();
    }
    s.push_str("ENDSEC;\nEND-ISO-10303-21;");
    let read = |limit| {
        read_semantics(
            s.as_bytes(),
            &source(),
            &SemanticRequest::default().with_relationship_limit(limit),
        )
    };
    assert_eq!(read(2 * N - 1).unwrap_err().code, "ifc.relationship_limit");
    let i = read(2 * N).unwrap();
    let c = i.relationship_counts().unwrap();
    assert_eq!((c.boundaries, c.voids, c.fills), (0, N, N));
    let host = &i.elements(StoreyScope::All).unwrap()[0].identity.key;
    let rows = i.openings(host).unwrap();
    assert_eq!(rows.len(), N);
    assert_eq!(rows[0].fillings.len(), N);
    assert!(rows
        .iter()
        .all(|r| std::sync::Arc::ptr_eq(&r.fillings, &rows[0].fillings)));
}
#[test]
fn damaged_links_retain_source_evidence() {
    let s = include_str!("fixtures/semantics/openings.ifc").replace("#30,#40", "#30,#999");
    let i = read_semantics(
        s.as_bytes(),
        &source(),
        &SemanticRequest::default().with_relationships(),
    )
    .unwrap();
    let bad = i.incomplete_links().unwrap();
    assert_eq!(bad.len(), 1);
    assert_eq!(bad[0].relation.step_id(), 60);
    assert_eq!(bad[0].relating_id, Some(30));
    assert_eq!(bad[0].related_id, Some(999));
    assert_eq!(bad[0].ifc_type, "IFCRELFILLSELEMENT");
    assert_eq!(i.relationship_counts().unwrap().fills, 2);
    let i = read_semantics(
        ROOMS.as_bytes(),
        &source(),
        &SemanticRequest::default().with_relationship_limit(1),
    )
    .unwrap_err();
    assert_eq!(i.code, "ifc.relationship_limit");
}

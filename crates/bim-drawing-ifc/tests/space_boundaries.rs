mod semantic_support;
use bim_drawing_ifc::semantics::*;
use semantic_support::*;
const B: &str = include_str!("fixtures/semantics/boundaries.ifc");
fn read(s: &str) -> SemanticIndex {
    read_semantics(
        s.as_bytes(),
        &source(),
        &SemanticRequest::default().with_relationships(),
    )
    .unwrap()
}
fn room(idx: &SemanticIndex) -> &RecordKey {
    &idx.spaces(StoreyScope::All).unwrap()[0].identity.key
}
fn wall(idx: &SemanticIndex) -> &RecordKey {
    &idx.elements(StoreyScope::All).unwrap()[0].identity.key
}
#[test]
fn two_sides_one_wall() {
    let idx = read(B);
    let edges = idx.boundaries_for_element(wall(&idx)).unwrap();
    let wall_boundary_ids: Vec<_> = edges.iter().map(|r| r.relation.step_id()).collect();
    assert_eq!(wall_boundary_ids, [23, 24]);
    assert!(edges.iter().all(|r| r.connection_geometry.is_none()));
    assert_eq!(edges[1].space.step_id(), 16);
    let forward = idx.boundaries(room(&idx)).unwrap();
    assert_eq!(forward[0], edges[0]);
    assert_eq!(forward[1].level, BoundaryLevel::First);
    assert_eq!(forward[1].physical, BoundaryPhysical::Virtual);
    assert_eq!(forward[2].level, BoundaryLevel::Second);
    assert_eq!(forward[2].side, BoundarySide::External);
    assert_eq!(
        forward[2].connection_geometry.as_ref().unwrap().step_id(),
        27
    );
    assert_eq!(forward[2].parent.as_ref().unwrap().step_id(), 31);
    assert_eq!(forward[2].corresponding.as_ref().unwrap().step_id(), 33);
    let ext = &idx
        .boundaries_for_element(forward[2].element.as_ref().unwrap())
        .unwrap()[1];
    assert!(ext.external_space);
    assert_eq!(idx.boundaries(&ext.space).unwrap(), [ext.clone()]);
    assert!(matches!(
        idx.boundaries(wall(&idx)),
        Err(QueryError::WrongRecord)
    ));
    assert!(matches!(
        read(ROOMS).boundaries(room(&idx)),
        Err(QueryError::ForeignSource)
    ));
}
#[test]
fn request_empty_and_incomplete() {
    let skip = index(B);
    assert!(matches!(
        skip.boundaries(room(&skip)),
        Err(QueryError::NotRequested)
    ));
    let bare = read(&format!(
        "{}ENDSEC;\nEND-ISO-10303-21;",
        B.split("#23=").next().unwrap()
    ));
    assert!(bare.boundaries(room(&bare)).unwrap().is_empty());
    for bad in [
        B.replace("#15,#20,$", "#15,#999,$"),
        B.replace("#15,#20,$", "#15,#12,$"),
        B.replace("#15,#20,$", "#15,#20,#20"),
        B.replace("#15,#20,$", "#15,$,$"),
        B.replace("#15,#20,$", "#15,#20,*"),
        B.replace(".VIRTUAL.,.INTERNAL.,$", ".VIRTUAL.,.INTERNAL.,#32"),
        B.replace("#31,#33", "#31,#24"),
    ] {
        let idx = read(&bad);
        assert!(
            matches!(idx.boundaries(room(&idx)), Err(QueryError::Incomplete)),
            "{bad}"
        );
        assert!(idx
            .diagnostics()
            .iter()
            .any(|d| d.code == "ifc.incomplete_boundary"));
    }
    let reverse = read(&B.replace("#15,#20,$", "#999,#20,$"));
    assert!(matches!(
        reverse.boundaries_for_element(wall(&reverse)),
        Err(QueryError::Incomplete)
    ));
}
#[test]
fn schema_optional_reference() {
    let old = format!(
        "{}ENDSEC;\nEND-ISO-10303-21;",
        B.split("#25=").next().unwrap()
    )
    .replace("'IFC4'", "'IFC2X3'")
    .replace("#15,#20,$,.PHYSICAL.", "#15,$,$,.VIRTUAL.");
    let idx = read(&old);
    assert_eq!(idx.boundaries(room(&idx)).unwrap()[0].element, None);
    let unsupported = read(&B.replace("'IFC4'", "'IFC2X3'"));
    assert!(matches!(
        unsupported.boundaries(room(&unsupported)),
        Err(QueryError::Incomplete)
    ));
}

mod semantic_support;
use bim_drawing_ifc::semantics::*;
use semantic_support::*;
const O: &str = include_str!("fixtures/semantics/openings.ifc");
fn read(s: &str) -> SemanticIndex {
    read_semantics(
        s.as_bytes(),
        &source(),
        &SemanticRequest::default().with_relationships(),
    )
    .unwrap()
}
fn host(idx: &SemanticIndex, n: usize) -> &RecordKey {
    &idx.elements(StoreyScope::One(idx.storeys()[0].identity.key.clone()))
        .unwrap()[n]
        .identity
        .key
}
#[test]
fn opening_chains() {
    let i = read(O);
    let openings = i.openings(host(&i, 0)).unwrap();
    let filling_counts = openings
        .iter()
        .map(|o| o.fillings.len())
        .collect::<Vec<_>>();
    assert_eq!(filling_counts, [1, 1, 0]);
    assert_eq!(openings[0].relation.step_id(), 50);
    assert_eq!(openings[0].opening.step_id(), 30);
    assert_eq!(openings[0].fillings[0].relation.step_id(), 60);
    assert_eq!(openings[0].fillings[0].element.step_id(), 40);
    assert_eq!(openings[0].fillings[0].ifc_type, "IFCDOOR");
    assert_eq!(openings[1].fillings[0].ifc_type, "IFCWINDOW");
    assert!(!openings[0].ambiguous_host);
    assert!(i.openings(host(&i, 1)).unwrap().is_empty());
    assert!(matches!(
        index(O).openings(host(&i, 0)),
        Err(QueryError::NotRequested)
    ));
    assert!(matches!(
        read(ROOMS).openings(host(&i, 0)),
        Err(QueryError::ForeignSource)
    ));
    assert!(matches!(
        i.openings(&i.storeys()[0].identity.key),
        Err(QueryError::WrongRecord)
    ));
}
#[test]
fn repeated_and_conflicting_links() {
    let i = read(&O.replace(
        "#61=",
        "#70=IFCRELVOIDSELEMENT('0000000000000000000070',$,$,$,#21,#30);
#71=IFCRELFILLSELEMENT('0000000000000000000071',$,$,$,#30,#42);
#72=IFCRELFILLSELEMENT('0000000000000000000072',$,$,$,#30,#40);
#61=",
    ));
    let a = &i.openings(host(&i, 0)).unwrap()[0];
    let b = &i.openings(host(&i, 1)).unwrap()[0];
    assert!(a.ambiguous_host && b.ambiguous_host);
    assert_eq!(b.relation.step_id(), 70);
    assert_eq!(
        a.fillings
            .iter()
            .map(|r| r.relation.step_id())
            .collect::<Vec<_>>(),
        [60, 71, 72]
    );
    assert_eq!(a.fillings[1].ifc_type, "IFCBUILDINGELEMENTPROXY");
    assert!(std::sync::Arc::ptr_eq(&a.fillings, &b.fillings));
    for code in ["ifc.multiple_voids", "ifc.multiple_fillings"] {
        assert!(i.diagnostics().iter().any(|d| d.code == code));
    }
}
#[test]
fn missing_and_invalid() {
    for bad in [
        O.replace("#20,#30", "#20,#999"),
        O.replace("#20,#30", "#20,#40"),
        O.replace("#30,#40", "#30,#999"),
        O.replace("#30,#40", "#30,#15"),
        O.replace("#30,#40", "#30,$"),
    ] {
        let i = read(&bad);
        assert!(matches!(
            i.openings(host(&i, 0)),
            Err(QueryError::Incomplete)
        ));
        assert!(i.openings(host(&i, 1)).unwrap().is_empty());
        assert!(i
            .diagnostics()
            .iter()
            .any(|d| d.code == "ifc.incomplete_opening"));
    }
    let orphan = read(&O.replace("#20,#30", "#999,#30"));
    assert!(orphan
        .diagnostics()
        .iter()
        .any(|d| d.code == "ifc.orphan_filling" && d.object_step_id == Some(60)));
}

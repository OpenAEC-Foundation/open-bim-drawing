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

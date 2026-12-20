mod semantic_support;
use bim_drawing_ifc::semantics::*;
use semantic_support::*;
const WALL: &str = "Pset_WallCommon";
const FLAG: &str = "IsExternal";
fn read(text: &str) -> SemanticIndex {
    read_semantics(
        text.as_bytes(),
        &source(),
        &SemanticRequest::default()
            .with_property(WALL, FLAG)
            .with_property("Identity Data", "Number"),
    )
    .unwrap()
}
fn flag(idx: &SemanticIndex, i: usize) -> Resolution<PropertyValue> {
    let walls = idx.elements(StoreyScope::All).unwrap();
    idx.property(&walls[i].identity.key, WALL, FLAG).unwrap()
}
#[test]
fn wall_override() {
    let idx = read(ROOMS);
    let flags: Vec<_> = (0..3)
        .map(|i| flag(&idx, i).value().and_then(|v| v.boolean()))
        .collect();
    assert_eq!(flags, [Some(false), Some(true), None]);
    let Resolution::Resolved { overridden, .. } = flag(&idx, 0) else {
        panic!()
    };
    assert_eq!(overridden.len(), 1);
    assert_eq!(overridden[0].boolean(), Some(true));
    assert_eq!(overridden[0].evidence.type_id, Some(42));
    assert_eq!(flag(&idx, 0).value().unwrap().evidence.leaf_id, 44);
    assert_eq!(flag(&idx, 1).value().unwrap().evidence.type_id, Some(42));
    let walls = idx
        .elements(StoreyScope::One(idx.storeys()[0].identity.key.clone()))
        .unwrap();
    assert_eq!(walls.len(), 3);
    assert_eq!(walls[0].ifc_type, "IFCWALL");
    assert!(matches!(
        idx.property(&walls[0].identity.key, WALL, "Other"),
        Err(QueryError::NotRequested)
    ));
    let raw = index(ROOMS);
    assert!(matches!(
        raw.property(&walls[0].identity.key, WALL, FLAG),
        Err(QueryError::NotRequested)
    ));
    let key = &idx.spaces(StoreyScope::All).unwrap()[0].identity.key;
    assert_eq!(
        idx.property(key, "Identity Data", "Number")
            .unwrap()
            .value()
            .unwrap()
            .text(),
        Some("1 - Living room")
    );
}
#[test]
fn typed_properties() {
    for value in ["IFCTEXT('false')", "IFCLOGICAL(.U.)"] {
        let idx = read(&ROOMS.replace("IFCBOOLEAN(.F.)", value));
        assert_eq!(flag(&idx, 0).value().and_then(|v| v.boolean()), None);
    }
    let complex = read(&ROOMS.replace(
        "IFCPROPERTYSINGLEVALUE('IsExternal',$,IFCBOOLEAN(.F.),$)",
        "IFCCOMPLEXPROPERTY('IsExternal',$,'example',(#40))",
    ));
    assert!(matches!(flag(&complex, 0), Resolution::Unsupported(_)));
    let grouped = read(&ROOMS.replace("(#20),#45", "(#20),IFCPROPERTYSETDEFINITIONSET((#45,#41))"));
    assert!(matches!(flag(&grouped, 0), Resolution::Ambiguous(_)));
    let types=read(&ROOMS.replace("#46=","#61=IFCWALLTYPE('0000000000000000000061',$,'Second',$,$,(#45),$,$,$,.STANDARD.);\n#62=IFCRELDEFINESBYTYPE('0000000000000000000062',$,$,$,(#21),#61);\n#46="));
    assert!(matches!(flag(&types, 1), Resolution::Ambiguous(_)));
}
#[test]
fn broken_override() {
    let idx = read(&ROOMS.replace("(#20),#45", "(#20),#44"));
    assert!(matches!(flag(&idx, 0), Resolution::Invalid(_)));
}
#[test]
fn measured_properties() {
    let s = ROOMS.replace("IFCBOOLEAN(.F.),$", "IFCLENGTHMEASURE(42.),$");
    let v = flag(&read(&s), 0);
    assert_eq!(v.value().unwrap().unit.as_ref().unwrap().si_scale, 0.001);
    for bad in [s.replace("42.),$", "42.),'bad'"), s.replace("#4,#5", "#5")] {
        assert!(matches!(flag(&read(&bad), 0), Resolution::Invalid(_)));
    }
    let money = s
        .replace("IFCLENGTHMEASURE", "IFCMONETARYMEASURE")
        .replace("#4,#5", "#4,#5,#99")
        .replace("#5=", "#99=IFCMONETARYUNIT('EUR');\n#5=");
    assert!(flag(&read(&money), 0).value().unwrap().unit.is_some());
}

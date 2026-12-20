mod semantic_support;
use bim_drawing_ifc::semantics::*;
use semantic_support::*;
fn values(idx: &SemanticIndex, n: usize) -> RoomValues {
    let space = idx.spaces(StoreyScope::All).unwrap()[n];
    idx.room_values(&space.identity.key, &RoomMapping::default())
        .unwrap()
}
#[test]
fn area_units() {
    let i = index(ROOMS);
    let v = values(&i, 0);
    let net = v.net.value().unwrap();
    assert!((net.square_metres.unwrap() - 12.5).abs() < 1e-9);
    assert_eq!(net.unit.as_ref().unwrap().explicit_id, Some(7));
    assert_eq!(net.raw, 12500000.);
    assert_eq!(net.evidence.leaf_id, 30);
    assert_eq!(net.evidence.set_id, 32);
    assert_eq!(v.gross.value().unwrap().square_metres, Some(15.));
    assert_eq!(v.preferred().value(), v.net.value());
    let only_gross = values(&i, 1);
    assert!(matches!(only_gross.net, Resolution::Missing));
    assert_eq!(only_gross.gross.value().unwrap().square_metres, Some(15.));
    assert!(only_gross.preferred().value().is_none());
    assert!(matches!(values(&i, 2).net, Resolution::Missing));
    assert!(matches!(values(&i, 2).gross, Resolution::Missing));
}
#[test]
fn invalid_units_and_conflicts() {
    for bad in ["#4", "#999", "'bad'"] {
        let i = index(&ROOMS.replace("#7,12500000", &format!("{bad},12500000")));
        assert!(matches!(values(&i, 0).net, Resolution::Invalid(_)));
    }
    let i = index(&ROOMS.replace("#4,#5", "#4"));
    assert!(matches!(values(&i, 0).gross, Resolution::Invalid(_)));
    assert_eq!(values(&i, 0).net.value().unwrap().square_metres, Some(12.5));
    let duplicate = index(&ROOMS.replace("#30,#31", "#30,#31,#98").replace(
        "#31=",
        "#98=IFCQUANTITYAREA('NetFloorArea',$,$,10.,$);\n#31=",
    ));
    assert!(matches!(values(&duplicate,0).net,Resolution::Ambiguous(v) if v.len()==2));
    let i = index(&ROOMS.replace(
        "#10=IFCPROJECT",
        "#99=IFCPROJECT('0000000000000000000099',$,'Other',$,$,$,$,(#3),#6);\n#10=IFCPROJECT",
    ));
    assert!(matches!(values(&i, 0).gross, Resolution::Invalid(_)));
}
#[test]
fn mapping_and_reload() {
    let idx = read_semantics(
        ROOMS.as_bytes(),
        &source(),
        &SemanticRequest::default().with_property("Identity Data", "Number"),
    )
    .unwrap();
    let default = values(&idx, 0);
    assert_eq!(default.display_name.as_deref(), Some("Office"));
    assert_eq!(default.number, None);
    let key = &default.identity.key;
    let mut mapping = RoomMapping {
        number: NumberMapping::Name,
        preferred: AreaField::Gross,
    };
    let by_name = idx.room_values(key, &mapping).unwrap();
    assert_eq!(by_name.number.as_deref(), Some("0.01"));
    assert_eq!(by_name.preferred().value(), by_name.gross.value());
    mapping.number = NumberMapping::Property {
        set: "Identity Data".into(),
        name: "Number".into(),
    };
    let mapped = idx.room_values(key, &mapping).unwrap();
    assert_eq!(mapped.number.as_deref(), Some("1 - Living room"));
    assert_eq!(
        mapped
            .number_property
            .unwrap()
            .value()
            .unwrap()
            .evidence
            .leaf_id,
        48
    );
    let revised = index(include_str!("fixtures/semantics/rooms-revised.ifc"));
    assert!(matches!(
        revised.room_values(key, &mapping),
        Err(QueryError::ForeignSource)
    ));
    let updated = values(&revised, 2);
    assert_eq!(
        updated.identity.unique_global_id(),
        default.identity.unique_global_id()
    );
    assert_ne!(&updated.identity.key, key);
    assert_eq!(updated.display_name.as_deref(), Some("Study"));
    assert_eq!(updated.net.value().unwrap().square_metres, Some(14.0));
    let bad = index(&ROOMS.replace("0000000000000000000016", "0000000000000000000015"));
    assert_eq!(values(&bad, 0).identity.unique_global_id(), None);
}

#[test]
fn conflicting_area_units_and_unrelated_properties() {
    for bad in [
        ROOMS.replace("#4,#5", "#4,#5,#7"),
        ROOMS.replace("AREAUNIT.,$,.SQUARE_METRE.", "AREAUNIT.,$,.METRE."),
    ] {
        let i = index(&bad);
        let room = values(&i, 0);
        assert!(matches!(room.gross, Resolution::Invalid(_)));
        assert_eq!(room.net.value().unwrap().square_metres, Some(12.5));
    }
    let bad = ROOMS.replace(
        "AREAUNIT.,.MILLI.,.SQUARE_METRE.",
        "AREAUNIT.,.MILLI.,.METRE.",
    );
    assert!(matches!(
        values(&index(&bad), 0).net,
        Resolution::Invalid(_)
    ));
    let bad = ROOMS.replace("#30,#31", "#30,#999");
    let idx = read_semantics(
        bad.as_bytes(),
        &source(),
        &SemanticRequest::default().with_property("Identity Data", "Number"),
    )
    .unwrap();
    let key = &idx.spaces(StoreyScope::All).unwrap()[0].identity.key;
    assert_eq!(
        idx.property(key, "Identity Data", "Number")
            .unwrap()
            .value()
            .unwrap()
            .text(),
        Some("1 - Living room")
    );
    assert!(matches!(values(&idx, 0).gross, Resolution::Invalid(_)));
}
#[test]
fn verify_unit_components() {
    for prefix in [".BOGUS.", "'MILLI'", "*"] {
        let i = index(&ROOMS.replace(".MILLI.", prefix));
        assert!(matches!(values(&i, 0).net, Resolution::Invalid(_)));
        assert_eq!(
            i.spaces(StoreyScope::All).unwrap()[2].placement,
            Placement::Invalid
        );
    }
    let converted=ROOMS.replace("#7=IFCSIUNIT(*,.AREAUNIT.,.MILLI.,.SQUARE_METRE.);",
 "#7=IFCCONVERSIONBASEDUNIT(#81,.AREAUNIT.,'sq ft',#80);\n#80=IFCMEASUREWITHUNIT(IFCAREAMEASURE(0.09290304),#5);\n#81=IFCDIMENSIONALEXPONENTS(2,0,0,0,0,0,0);").replace("12500000.","10.");
    let v = values(&index(&converted), 0);
    assert!((v.net.value().unwrap().square_metres.unwrap() - 0.9290304).abs() < 1e-8);
    for text in [
        converted.replace("IFCAREAMEASURE", "IFCLENGTHMEASURE"),
        converted.replace("),#5);", "),#4);"),
        converted.replace("),#5);", "),#7);"),
    ] {
        assert!(matches!(
            values(&index(&text), 0).net,
            Resolution::Invalid(_)
        ));
    }
}
#[test]
fn unrelated_complex_quantity() {
    let s=ROOMS.replace("#30,#31","#30,#31,#98").replace("#31=","#98=IFCPHYSICALCOMPLEXQUANTITY('Other',$,(#97),'part',$,$);\n#97=IFCQUANTITYLENGTH('Height',$,$,10.,$);\n#31=");
    assert_eq!(
        values(&index(&s), 0).net.value().unwrap().square_metres,
        Some(12.5)
    );
}

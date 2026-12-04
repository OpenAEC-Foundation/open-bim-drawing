use super::*;

/// Once per process, not once per comparison/plot. Only committed redistributable fixtures.
pub(super) fn cases() -> &'static [ProbeCase] {
    static CASES: std::sync::OnceLock<Vec<ProbeCase>> = std::sync::OnceLock::new();
    CASES.get_or_init(|| {
        let mut cases=vec![];
        for (name,bytes,placed) in [
            ("placed-walls",include_bytes!("../../tests/fixtures/placed-walls.ifc").as_slice(),true),
            ("millimetre-walls",include_bytes!("../../tests/fixtures/millimetre-walls.ifc").as_slice(),false),
            ("wall-with-opening",include_bytes!("../../tests/fixtures/wall-with-opening.ifc").as_slice(),false),
        ] {
            let source=PersistentId {scheme:"fixture".into(),value:name.into()};
            let model=crate::load_ifc(bytes,&crate::IfcLoadOptions {
                source:crate::IfcSourceDescriptor {identity:source.clone(),coordinate_system:PersistentId {scheme:"fixture-survey-frame".into(),value:format!("{name}-frame")}},
                profile:crate::IfcPreparationProfile::OcsCompatibleV1,
            }).unwrap().model;
            for (object,meta) in model.objects.iter().enumerate() {
                assert!(matches!(meta.step_id,40|41),"unexpected fixture geometry");
                let mut case=fixtures::l_shape();
                case.id=format!("ifc-{name}-{}",meta.step_id);
                case.source=model.source.identity.clone(); case.coordinate_system=model.source.coordinate_system.clone(); case.revision=model.revision.clone();
                case.objects=vec![Identity::Persistent(PersistentId {scheme:"ifc.globalid".into(),value:meta.global_id.clone().unwrap()})];
                case.external_origin=model.anchor;
                case.placement.translation_metres=model.anchor;
                case.positions.clear(); case.indices.clear();
                for mesh in model.meshes.iter().filter(|m|m.object==object) {
                    let offset=case.positions.len() as u32/3;
                    case.positions.extend(&mesh.positions);
                    case.indices.extend(mesh.indices.iter().map(|i|i+offset));
                }
                let (x,y)=if meta.step_id==40 {(0.,0.)} else if placed {(1000006.,2000000.)} else {(6.,0.)};
                case.expected=vec![vec![[x-0.1,y-2.],[x+0.1,y-2.],[x+0.1,y+2.],[x-0.1,y+2.]]
                    .into_iter().map(|p|[p[0]-model.anchor[0],p[1]-model.anchor[1]]).collect()];
                case.note=if name=="wall-with-opening" && meta.step_id==41 {
                    "Whole-object footprint covers the door via the lintel above it; this is not the cut region."
                } else {"Independent 0.2 x 4 m IFC rectangle; preparation precision is measured, not hidden by tolerance."};
                cases.push(case);
            }
        }
        cases
    })
}

#[test]
fn committed_ifc_cases_retain_source_revision_identity_and_prepared_frame() {
    assert_eq!(cases().len(), 6);
    for case in cases() {
        assert!(!case.revision.is_empty());
        assert_eq!(case.external_origin, case.placement.translation_metres);
        let result = probe(case);
        assert_eq!(result.status, ProbeStatus::Contours, "{}", case.id);
        assert_eq!(result.groups[0].0, case.objects[0]);
        if case.source.value != "placed-walls" {
            assert_footprint(case, &result);
        }
        // The large, spatially separated prepared model may already have f32
        // loss. The report measures it against IFC dimensions independently.
    }
}

#![allow(dead_code)]
use bim_drawing::{compare::*, input::*, output::*};

pub fn id(scheme: &str, value: &str) -> PersistentId {
    PersistentId {
        scheme: scheme.into(),
        value: value.into(),
    }
}
pub fn stamp(value: &str) -> PolicyStamp {
    PolicyStamp {
        identity: id("test.policy", value),
        revision: "1".into(),
        configuration: "default".into(),
    }
}
pub fn object() -> ObjectKey {
    ObjectKey {
        source: id("test.source", "S"),
        identity: Identity::Persistent(id("ifc.global-id", "A")),
    }
}
pub fn view() -> ComparisonView {
    ComparisonView {
        snapshot_contract_version: 1,
        result_id: id("test.result", "old"),
        context: ComparisonContext {
            coordinate_system: id("test.frame", "world"),
            view: OrthographicView {
                frame: ViewFrame {
                    origin_metres: [0., 0., 1.2],
                    right: [1., 0., 0.],
                    up: [0., 1., 0.],
                    forward: [0., 0., -1.],
                },
                depth_metres: 1.5,
                crop: None,
            },
            preparation: stamp("preparation"),
            selection: stamp("selection"),
            materialization: stamp("materialization"),
            recipe: stamp("generation-recipe"),
            projection_configuration: "snap=0.0001;crease=20;visibility=default".into(),
            generation: GeneratorStamp {
                implementation: RevisionedId {
                    identity: id("crate", "bim-drawing"),
                    revision: "test-build".into(),
                },
                semantics: RevisionedId {
                    identity: id("bim-drawing", "downward-plan"),
                    revision: "2".into(),
                },
                output_contract_version: 1,
            },
            scene_revision: "scene-old".into(),
            preparation_revision: "prepared-old".into(),
        },
        sources: vec![SourceSnapshot {
            identity: object().source,
            revision: "ifc-old".into(),
        }],
        objects: vec![ComparisonObject {
            key: object(),
            eligibility: LineEligibility::Eligible,
            cut: WorkStatus::Complete,
            projection: WorkStatus::Complete,
            occlusion: WorkStatus::Complete,
        }],
        lines: vec![line([[0., 0.], [5., 0.]])],
        completion: Completion::Complete,
        preparation: PreparationQualification::Qualified,
    }
}
pub fn line(ends_metres: [[f64; 2]; 2]) -> ComparisonLine {
    ComparisonLine {
        ends_metres,
        role: ProjectionRole::Projected,
        contributors: vec![ComparisonContributor {
            object: object(),
            part: None,
            material: None,
            kind: DerivationKind::BoundaryEdge,
            presentation: Presentation {
                tone: Tone::Normal,
                style: None,
            },
        }],
        presentation: Presentation {
            tone: Tone::Normal,
            style: Some("IFC-PROJECTION".into()),
        },
        eligibility: LineEligibility::Eligible,
    }
}
pub fn revised() -> ComparisonView {
    let mut v = view();
    v.result_id.value = "new".into();
    v.sources[0].revision = "ifc-new".into();
    v.context.scene_revision = "scene-new".into();
    v.context.preparation_revision = "prepared-new".into();
    v.context.generation.implementation.revision = "new-build".into();
    v
}

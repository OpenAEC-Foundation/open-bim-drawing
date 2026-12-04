use crate::{input::*, output::*};
impl From<PersistentIdRef<'_>> for PersistentId {
    fn from(p: PersistentIdRef<'_>) -> Self {
        Self {
            scheme: p.scheme.into(),
            value: p.value.into(),
        }
    }
}
impl From<IdentityRef<'_>> for Identity {
    fn from(p: IdentityRef<'_>) -> Self {
        match p {
            IdentityRef::Persistent(p) => Self::Persistent(p.into()),
            IdentityRef::SnapshotLocal(p) => Self::SnapshotLocal(p.into()),
        }
    }
}
impl From<&RevisionedIdRef<'_>> for RevisionedId {
    fn from(p: &RevisionedIdRef<'_>) -> Self {
        Self {
            identity: p.identity.into(),
            revision: p.revision.into(),
        }
    }
}
pub(crate) struct SourceTables {
    pub sources: Vec<SourceSnapshot>,
    pub objects: Vec<SourceObject>,
    pub materials: Vec<SourceMaterial>,
    pub attributions: Vec<Attribution>,
    interned: std::collections::HashMap<Attribution, AttributionIndex>,
}
impl SourceTables {
    pub fn attribution(&mut self, b: &BatchRef<'_>, kind: DerivationKind) -> AttributionIndex {
        let a = Attribution {
            kind,
            origin: Origin {
                object: ObjectIndex(b.object.0),
                part: b.part.map(Into::into),
                material: b.material.map(|m| MaterialIndex(m.0)),
            },
            presentation: Presentation {
                tone: b.presentation.tone,
                style: match kind {
                    DerivationKind::CutIntersection => b.presentation.cut_style,
                    _ => b.presentation.projected_style,
                }
                .map(str::to_owned),
            },
        };
        if let Some(i) = self.interned.get(&a) {
            *i
        } else {
            let i = self.attributions.len();
            self.interned.insert(a.clone(), AttributionIndex(i));
            self.attributions.push(a);
            AttributionIndex(i)
        }
    }
}
pub(crate) fn build_tables(s: &dyn ProjectionScene) -> SourceTables {
    SourceTables {
        sources: (0..s.source_count())
            .map(|i| {
                let p = s.source(SourceHandle(i)).unwrap();
                SourceSnapshot {
                    identity: p.identity.into(),
                    revision: p.revision.into(),
                }
            })
            .collect(),
        objects: (0..s.object_count())
            .map(|i| {
                let p = s.object(ObjectHandle(i)).unwrap();
                SourceObject {
                    source: SourceIndex(p.source.0),
                    identity: p.identity.into(),
                }
            })
            .collect(),
        materials: (0..s.material_count())
            .map(|i| {
                let p = s.material(MaterialHandle(i)).unwrap();
                SourceMaterial {
                    source: SourceIndex(p.source.0),
                    identity: p.identity.into(),
                }
            })
            .collect(),
        attributions: vec![],
        interned: std::collections::HashMap::new(),
    }
}

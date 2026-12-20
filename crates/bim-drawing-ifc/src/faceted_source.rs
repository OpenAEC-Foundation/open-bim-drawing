use ifc_lite_core::{DecodedEntity, EntityDecoder, IfcType};
use sha2::{Digest, Sha256};

#[derive(Clone, Copy, Debug)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub(super) struct FacetedBody {
    pub digest: [u8; 32],
    pub bounds_metres: [[f64; 3]; 2],
}

fn children(entity: &DecodedEntity, index: usize) -> Option<Vec<u32>> {
    let ids = entity.get_refs(index)?;
    (!ids.is_empty() && entity.get_list(index)?.len() == ids.len()).then_some(ids)
}

/// Fingerprint closed faceted solids in body-local coordinates, including
/// inner face loops. Polygon order and bound orientation remain in the proof.
pub(super) fn inspect(
    representation: &DecodedEntity,
    decoder: &EntityDecoder<'_>,
    index: &ifc_lite_core::decoder::EntityIndex,
    scale: f64,
    to_world: impl Fn([f64; 3]) -> [f64; 3],
) -> Option<FacetedBody> {
    // Faces, bounds and vertices can dwarf the product table. Reuse the
    // decoder's index but keep only the current records alive. The same
    // validated decoder and byte spans preserve the certificate format.
    let read = |id: u32| {
        let &(start, end) = index.get(&id)?;
        decoder.decode_at_uncached(start, end).ok()
    };
    let solids = children(representation, 3)?;
    let mut hash = Sha256::new();
    hash.update(b"bim-drawing-ifc/faceted-body/2\0");
    hash.update(scale.to_bits().to_le_bytes());
    hash.update((solids.len() as u64).to_le_bytes());
    let mut bounds_metres = [[f64::INFINITY; 3], [f64::NEG_INFINITY; 3]];
    for solid in solids {
        let solid = read(solid)?;
        if solid.ifc_type != IfcType::IfcFacetedBrep {
            return None;
        }
        let shell = read(solid.get_ref(0)?)?;
        if shell.ifc_type != IfcType::IfcClosedShell {
            return None;
        }
        let faces = children(&shell, 0)?;
        hash.update((faces.len() as u64).to_le_bytes());
        for face in faces {
            let face = read(face)?;
            if face.ifc_type != IfcType::IfcFace {
                return None;
            }
            let bounds = children(&face, 0)?;
            hash.update((bounds.len() as u64).to_le_bytes());
            let mut outer_count = 0;
            for bound in bounds {
                let bound = read(bound)?;
                let outer = match bound.ifc_type {
                    IfcType::IfcFaceOuterBound => true,
                    IfcType::IfcFaceBound => false,
                    _ => return None,
                };
                outer_count += usize::from(outer);
                let orientation = bound.get_bool(1)?;
                let polygon = read(bound.get_ref(0)?)?;
                if polygon.ifc_type != IfcType::IfcPolyLoop {
                    return None;
                }
                let points = children(&polygon, 0)?;
                if points.len() < 3 {
                    return None;
                }
                hash.update([u8::from(outer), u8::from(orientation)]);
                hash.update((points.len() as u64).to_le_bytes());
                for point in points {
                    let point = read(point)?;
                    let coordinates = point.get_list(0)?;
                    if point.ifc_type != IfcType::IfcCartesianPoint || coordinates.len() != 3 {
                        return None;
                    }
                    let tuple = [
                        coordinates[0].as_float()?,
                        coordinates[1].as_float()?,
                        coordinates[2].as_float()?,
                    ];
                    let world = to_world(tuple).map(|p| p * scale);
                    for (axis, coordinate) in world.into_iter().enumerate() {
                        if !coordinate.is_finite() {
                            return None;
                        }
                        bounds_metres[0][axis] = bounds_metres[0][axis].min(coordinate);
                        bounds_metres[1][axis] = bounds_metres[1][axis].max(coordinate);
                    }
                    for coordinate in tuple {
                        let bits = if coordinate == 0. {
                            0
                        } else {
                            coordinate.to_bits()
                        };
                        hash.update(bits.to_le_bytes());
                    }
                }
            }
            if outer_count != 1 {
                return None;
            }
        }
    }
    Some(FacetedBody {
        digest: hash.finalize().into(),
        bounds_metres,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn body(source: &[u8]) -> [u8; 32] {
        let mut decoder = EntityDecoder::new(source);
        let representation = decoder.decode_by_id(9).unwrap();
        inspect(
            &representation,
            &decoder,
            &ifc_lite_core::decoder::build_entity_index(source),
            0.001,
            |p| p,
        )
        .unwrap()
        .digest
    }

    #[test]
    fn faceted_fingerprint_detects_local_edits_without_step_ids() {
        let shape = "ISO-10303-21;\nHEADER;\nFILE_SCHEMA(('IFC4'));\nENDSEC;\nDATA;\n\
                     #1=IFCCARTESIANPOINT((0.,0.,0.));\n\
                     #2=IFCCARTESIANPOINT((1.,0.,0.));\n\
                     #3=IFCCARTESIANPOINT((0.,1.,0.));\n\
                     #4=IFCPOLYLOOP((#1,#2,#3));\n\
                     #5=IFCFACEOUTERBOUND(#4,.T.);\n\
                     #6=IFCFACE((#5));\n\
                     #7=IFCCLOSEDSHELL((#6));\n\
                     #8=IFCFACETEDBREP(#7);\n\
                     #9=IFCSHAPEREPRESENTATION($,'Body','Brep',(#8));\n\
                     ENDSEC;\nEND-ISO-10303-21;\n";
        let original = body(shape.as_bytes());
        assert_eq!(original, body(shape.replace("#2", "#42").as_bytes()));
        assert_ne!(
            original,
            body(shape.replace("(1.,0.,0.)", "(1.001,0.,0.)").as_bytes())
        );
        assert_ne!(original, body(shape.replace(".T.", ".F.").as_bytes()));
    }

    #[test]
    fn a_changed_inner_loop_changes_the_fingerprint_with_fixed_outer_bounds() {
        let shape = "ISO-10303-21;\nHEADER;\nFILE_SCHEMA(('IFC4'));\nENDSEC;\nDATA;\n\
                     #1=IFCCARTESIANPOINT((0.,0.,0.));\n\
                     #2=IFCCARTESIANPOINT((4.,0.,0.));\n\
                     #3=IFCCARTESIANPOINT((0.,4.,0.));\n\
                     #4=IFCPOLYLOOP((#1,#2,#3));\n\
                     #5=IFCFACEOUTERBOUND(#4,.T.);\n\
                     #6=IFCFACE((#5,#14));\n\
                     #7=IFCCLOSEDSHELL((#6));\n\
                     #8=IFCFACETEDBREP(#7);\n\
                     #9=IFCSHAPEREPRESENTATION($,'Body','Brep',(#8));\n\
                     #10=IFCCARTESIANPOINT((1.,1.,0.));\n\
                     #11=IFCCARTESIANPOINT((1.,2.,0.));\n\
                     #12=IFCCARTESIANPOINT((2.,1.,0.));\n\
                     #13=IFCPOLYLOOP((#10,#11,#12));\n\
                     #14=IFCFACEBOUND(#13,.T.);\n\
                     ENDSEC;\nEND-ISO-10303-21;\n";
        assert_eq!(
            body(shape.as_bytes()),
            body(shape.replace("#10", "#40").as_bytes())
        );
        assert_ne!(
            body(shape.as_bytes()),
            body(shape.replace("(2.,1.,0.)", "(2.1,1.,0.)").as_bytes())
        );
        let two_outer_bounds = shape.replace("IFCFACEBOUND(#13", "IFCFACEOUTERBOUND(#13");
        let mut decoder = EntityDecoder::new(two_outer_bounds.as_bytes());
        let representation = decoder.decode_by_id(9).unwrap();
        assert!(inspect(
            &representation,
            &decoder,
            &ifc_lite_core::decoder::build_entity_index(two_outer_bounds.as_bytes()),
            0.001,
            |p| p
        )
        .is_none());
    }
}

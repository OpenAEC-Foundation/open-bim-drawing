//! A deliberately narrow source-frame certificate, independent of tessellation.
//! An unsupported representation still projects; it supplies no optional proof.
use ifc_lite_core::{DecodedEntity, EntityDecoder, IfcType};
use ifc_lite_geometry::placement::{self, Axis2Placement, ChainPolicy};

const IDENTITY: [[f64; 3]; 3] = [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]];
fn compose(a: [[f64; 3]; 3], b: [[f64; 3]; 3]) -> [[f64; 3]; 3] {
    std::array::from_fn(|r| std::array::from_fn(|c| (0..3).map(|k| a[r][k] * b[k][c]).sum()))
}
fn frame(
    entity: &DecodedEntity,
    decoder: &mut EntityDecoder<'_>,
    planar: bool,
) -> Option<[[f64; 3]; 3]> {
    let frame = if planar {
        for slot in 0..2 {
            if let Some(record) = decoder.resolve_optional(entity, slot).ok()? {
                if record.get_list(0)?.len() != 2 {
                    return None;
                }
            }
        }
        let frame = Axis2Placement::read_2d(entity, decoder).ok()?;
        let direction = frame.ref_direction.unwrap_or([1., 0., 0.]);
        if direction[0].hypot(direction[1]) <= 1e-12 {
            return None;
        }
        frame
    } else {
        placement::validate_spatial_frame(entity, decoder).ok()?;
        Axis2Placement::read_3d(entity, decoder).ok()?
    };
    let m = frame.matrix();
    Some(std::array::from_fn(|r| std::array::from_fn(|c| m[(r, c)])))
}
fn single_ref(entity: &DecodedEntity, slot: usize) -> Option<u32> {
    if entity.get_list(slot)?.len() != 1 {
        return None;
    }
    let refs = entity.get_refs(slot)?;
    (refs.len() == 1).then_some(refs[0])
}

/// Product placement · solid Position · profile Position for one rectangular
/// extrusion along its local +Z. This includes explicit representation-local
/// 90/180 degree rotations that a world AABB and product placement cannot see.
/// Multi-item/mapped/unknown representations are intentionally not certified.
pub(crate) fn certified(
    product: &DecodedEntity,
    decoder: &mut EntityDecoder<'_>,
) -> Option<[[f64; 3]; 3]> {
    if let Some(placement) = decoder.resolve_optional(product, 5).ok()? {
        placement::validate_chain(
            &placement,
            decoder,
            &ChainPolicy {
                strict_spatial: true,
                ..Default::default()
            },
        )
        .ok()?;
    }
    let world = placement::resolve_object_placement(product, decoder).ok()?;
    let world = world.map_or(IDENTITY, |m| {
        std::array::from_fn(|r| std::array::from_fn(|c| m[(r, c)]))
    });
    let definition = decoder.decode_by_id(product.get_ref(6)?).ok()?;
    if definition.ifc_type != IfcType::IfcProductDefinitionShape {
        return None;
    }
    let representation = decoder.decode_by_id(single_ref(&definition, 2)?).ok()?;
    if representation.ifc_type != IfcType::IfcShapeRepresentation {
        return None;
    }
    let solid = decoder.decode_by_id(single_ref(&representation, 3)?).ok()?;
    if solid.ifc_type != IfcType::IfcExtrudedAreaSolid {
        return None;
    }
    let direction = decoder.direction3_at(&solid, 2).ok()??;
    if direction[0].abs() > 1e-12 || direction[1].abs() > 1e-12 || direction[2] <= 0. {
        return None;
    }
    let solid_frame = match decoder.resolve_optional(&solid, 1).ok()? {
        Some(position) => frame(&position, decoder, false)?,
        None => IDENTITY,
    };
    let profile = decoder.decode_by_id(solid.get_ref(0)?).ok()?;
    if profile.ifc_type != IfcType::IfcRectangleProfileDef {
        return None;
    }
    let profile_frame = match decoder.resolve_optional(&profile, 2).ok()? {
        Some(position) => frame(&position, decoder, true)?,
        None => IDENTITY,
    };
    Some(compose(compose(world, solid_frame), profile_frame))
}

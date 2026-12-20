//! A deliberately narrow source-frame certificate, independent of tessellation.
//! An unsupported representation still projects; it supplies no optional proof.
use ifc_lite_core::{
    slot::{
        IfcCartesianTransformationOperator as Transform,
        IfcCartesianTransformationOperator3D as Transform3D, IfcMappedItem, IfcRepresentationMap,
    },
    AttributeValue, DecodedEntity, EntityDecoder, IfcType,
};
use ifc_lite_geometry::placement::{self, Axis2Placement, ChainPolicy};
use sha2::{Digest, Sha256};

type Orientation = [[f64; 3]; 3];

#[derive(Clone, Copy, Debug)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub(crate) struct SourceGeometry {
    pub orientation: Orientation,
    pub assembly_digest: Option<[u8; 32]>,
    pub faceted: Option<crate::faceted_source::FacetedBody>,
    pub swept: Option<AuthoredSweep>,
}

#[derive(Clone, Copy, Debug)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub(crate) struct AuthoredSweep {
    pub bounds_metres: [[f64; 3]; 2],
    pub digest: [u8; 32],
    orientation: Orientation,
}

impl SourceGeometry {
    fn single(orientation: Orientation) -> Self {
        Self {
            orientation,
            assembly_digest: None,
            faceted: None,
            swept: None,
        }
    }
}

#[derive(Clone, Copy)]
struct LocalFrame {
    origin: [f64; 3],
    orientation: Orientation,
}

impl LocalFrame {
    const IDENTITY: Self = Self {
        origin: [0.; 3],
        orientation: IDENTITY,
    };

    fn values(self) -> impl Iterator<Item = f64> {
        self.origin
            .into_iter()
            .chain(self.orientation.into_iter().flatten())
    }

    fn transform(self, p: [f64; 3]) -> [f64; 3] {
        std::array::from_fn(|i| {
            self.origin[i] + (0..3).map(|j| self.orientation[i][j] * p[j]).sum::<f64>()
        })
    }
}

const IDENTITY: [[f64; 3]; 3] = [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]];
fn compose(a: [[f64; 3]; 3], b: [[f64; 3]; 3]) -> [[f64; 3]; 3] {
    std::array::from_fn(|r| std::array::from_fn(|c| (0..3).map(|k| a[r][k] * b[k][c]).sum()))
}
fn frame(
    entity: &DecodedEntity,
    decoder: &mut EntityDecoder<'_>,
    planar: bool,
) -> Option<LocalFrame> {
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
    let local = LocalFrame {
        origin: std::array::from_fn(|r| m[(r, 3)]),
        orientation: std::array::from_fn(|r| std::array::from_fn(|c| m[(r, c)])),
    };
    local.values().all(f64::is_finite).then_some(local)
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
/// Also supports one identity-mapped BRep body and a single body of multiple
/// rectangular extrusions, optionally reached through one identity mapping.
pub(crate) fn certified(
    product: &DecodedEntity,
    decoder: &mut EntityDecoder<'_>,
    audited_scale: Option<f64>,
    index: &ifc_lite_core::decoder::EntityIndex,
) -> Option<SourceGeometry> {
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
    let world = world.map_or(LocalFrame::IDENTITY, |m| LocalFrame {
        origin: std::array::from_fn(|r| m[(r, 3)]),
        orientation: std::array::from_fn(|r| std::array::from_fn(|c| m[(r, c)])),
    });
    let definition = decoder.decode_by_id(product.get_ref(6)?).ok()?;
    if definition.ifc_type != IfcType::IfcProductDefinitionShape {
        return None;
    }
    if let Some(scale) = audited_scale {
        if let Some(body) = audited_body(&definition, decoder) {
            match (body.get_string(1), body.get_string(2)) {
                (Some("Body"), Some("Brep")) => {
                    if let Some(faceted) =
                        crate::faceted_source::inspect(&body, decoder, index, scale, |p| {
                            world.transform(p)
                        })
                    {
                        return Some(SourceGeometry {
                            faceted: Some(faceted),
                            ..SourceGeometry::single(world.orientation)
                        });
                    }
                }
                (Some("Body"), Some("SweptSolid")) => {
                    if let Some(swept) = authored_sweep(&body, decoder, world, scale) {
                        return Some(SourceGeometry {
                            swept: Some(swept),
                            ..SourceGeometry::single(swept.orientation)
                        });
                    }
                    if let Some(geometry) = rectangular_body(&body, decoder, world.orientation) {
                        return Some(geometry);
                    }
                }
                _ => {}
            }
        }
    }
    let representation = decoder.decode_by_id(single_ref(&definition, 2)?).ok()?;
    if representation.ifc_type != IfcType::IfcShapeRepresentation {
        return None;
    }
    if let Some(id) = single_ref(&representation, 3) {
        let solid = decoder.decode_by_id(id).ok()?;
        if solid.ifc_type == IfcType::IfcMappedItem {
            return mapped_orientation(&solid, decoder, world.orientation);
        }
    }
    rectangular_body(&representation, decoder, world.orientation)
}

/// Find the sole evaluated body. IFClite's meshing selection excludes the
/// axis and bounding representation types. A second body remains ambiguous.
fn audited_body(
    definition: &DecodedEntity,
    decoder: &mut EntityDecoder<'_>,
) -> Option<DecodedEntity> {
    let ids = definition.get_refs(2)?;
    if ids.len() != definition.get_list(2)?.len() {
        return None;
    }
    let mut body = None;
    for id in ids {
        let representation = decoder.decode_by_id(id).ok()?;
        if representation.ifc_type != IfcType::IfcShapeRepresentation {
            return None;
        }
        match (representation.get_string(1)?, representation.get_string(2)?) {
            ("Axis", "Curve2D" | "Curve3D") => {}
            ("Box", "BoundingBox") => {}
            ("Body", "SweptSolid" | "Brep" | "MappedRepresentation") if body.is_none() => {
                body = Some(representation);
            }
            _ => return None,
        }
    }
    let representation = body?;
    if representation.get_string(2) == Some("MappedRepresentation") {
        let item = decoder.decode_by_id(single_ref(&representation, 3)?).ok()?;
        identity_mapped_representation(&item, decoder)
    } else {
        Some(representation)
    }
}

/// Exact profile and placement evidence for one audited linear extrusion.
/// Coordinates stay in the IFC's precision until the final metre conversion.
fn authored_sweep(
    representation: &DecodedEntity,
    decoder: &mut EntityDecoder<'_>,
    world: LocalFrame,
    scale: f64,
) -> Option<AuthoredSweep> {
    let solid = decoder.decode_by_id(single_ref(representation, 3)?).ok()?;
    if solid.ifc_type != IfcType::IfcExtrudedAreaSolid {
        return None;
    }
    let direction = decoder.direction3_at(&solid, 2).ok()??;
    let depth = solid.get_float(3)?;
    if direction[0] != 0.
        || direction[1] != 0.
        || direction[2] <= 0.
        || !depth.is_finite()
        || depth <= 0.
    {
        return None;
    }
    let solid_frame = match decoder.resolve_optional(&solid, 1).ok()? {
        Some(position) => frame(&position, decoder, false)?,
        None => LocalFrame::IDENTITY,
    };
    let profile = decoder.decode_by_id(solid.get_ref(0)?).ok()?;
    let (rim, profile_orientation) = profile_rim(&profile, decoder)?;
    let mut hash = Sha256::new();
    hash.update(b"bim-drawing-ifc/authored-linear-sweep/1\0");
    hash.update((rim.len() as u64).to_le_bytes());
    // The origin of a single solid moves the whole body. Keep it in the
    // world bounds, but exclude it from the translation-normalized shape.
    for value in [scale, depth]
        .into_iter()
        .chain(solid_frame.orientation.into_iter().flatten())
        .chain(rim.iter().flatten().copied())
    {
        hash.update(if value == 0. { 0 } else { value.to_bits() }.to_le_bytes());
    }
    let mut bounds = [[f64::INFINITY; 3], [f64::NEG_INFINITY; 3]];
    for [x, y] in rim {
        for z in [0., depth] {
            let p = world.transform(solid_frame.transform([x, y, z]));
            for axis in 0..3 {
                let metres = p[axis] * scale;
                if !metres.is_finite() {
                    return None;
                }
                bounds[0][axis] = bounds[0][axis].min(metres);
                bounds[1][axis] = bounds[1][axis].max(metres);
            }
        }
    }
    Some(AuthoredSweep {
        bounds_metres: bounds,
        digest: hash.finalize().into(),
        orientation: compose(
            compose(world.orientation, solid_frame.orientation),
            profile_orientation,
        ),
    })
}

fn profile_rim(
    profile: &DecodedEntity,
    decoder: &mut EntityDecoder<'_>,
) -> Option<(Vec<[f64; 2]>, Orientation)> {
    if profile.ifc_type == IfcType::IfcRectangleProfileDef {
        let [x, y] = [profile.get_float(3)? / 2., profile.get_float(4)? / 2.];
        if ![x, y].iter().all(|n| n.is_finite() && *n > 0.) {
            return None;
        }
        let placement = match decoder.resolve_optional(profile, 2).ok()? {
            Some(position) => frame(&position, decoder, true)?,
            None => LocalFrame::IDENTITY,
        };
        let rim = [[-x, -y], [x, -y], [x, y], [-x, y]]
            .into_iter()
            .map(|[x, y]| {
                let [x, y, _] = placement.transform([x, y, 0.]);
                [x, y]
            })
            .collect();
        return Some((rim, placement.orientation));
    }
    if profile.ifc_type != IfcType::IfcArbitraryClosedProfileDef {
        return None;
    }
    let curve = decoder.decode_by_id(profile.get_ref(2)?).ok()?;
    let ids = curve.get_refs(0)?;
    if curve.ifc_type != IfcType::IfcPolyline
        || ids.len() != curve.get_list(0)?.len()
        || !(4..=4097).contains(&ids.len())
    {
        return None;
    }
    let mut points = Vec::with_capacity(ids.len());
    for id in ids {
        let point = decoder.decode_by_id(id).ok()?;
        let coordinates = point.get_list(0)?;
        if point.ifc_type != IfcType::IfcCartesianPoint || coordinates.len() != 2 {
            return None;
        }
        let p = [coordinates[0].as_float()?, coordinates[1].as_float()?];
        if !p.iter().all(|n| n.is_finite()) || points.last() == Some(&p) {
            return None;
        }
        points.push(p);
    }
    if points.pop()? != points[0] {
        return None;
    }
    Some((points, IDENTITY))
}

struct RectangularExtrusion {
    solid: LocalFrame,
    profile: LocalFrame,
    dimensions: DecodedEntity,
    direction: [f64; 3],
}

fn rectangular_extrusion(
    solid: &DecodedEntity,
    decoder: &mut EntityDecoder<'_>,
) -> Option<RectangularExtrusion> {
    if solid.ifc_type != IfcType::IfcExtrudedAreaSolid {
        return None;
    }
    let direction = decoder.direction3_at(solid, 2).ok()??;
    if direction[0].abs() > 1e-12 || direction[1].abs() > 1e-12 || direction[2] <= 0. {
        return None;
    }
    let solid_frame = match decoder.resolve_optional(solid, 1).ok()? {
        Some(position) => frame(&position, decoder, false)?,
        None => LocalFrame::IDENTITY,
    };
    let profile = decoder.decode_by_id(solid.get_ref(0)?).ok()?;
    if profile.ifc_type != IfcType::IfcRectangleProfileDef {
        return None;
    }
    let profile_frame = match decoder.resolve_optional(&profile, 2).ok()? {
        Some(position) => frame(&position, decoder, true)?,
        None => LocalFrame::IDENTITY,
    };
    Some(RectangularExtrusion {
        solid: solid_frame,
        profile: profile_frame,
        dimensions: profile,
        direction,
    })
}

fn rectangular_body(
    representation: &DecodedEntity,
    decoder: &mut EntityDecoder<'_>,
    world: Orientation,
) -> Option<SourceGeometry> {
    let ids = representation.get_refs(3)?;
    if ids.is_empty() || ids.len() != representation.get_list(3)?.len() {
        return None;
    }
    if let [id] = ids.as_slice() {
        let solid = decoder.decode_by_id(*id).ok()?;
        let extrusion = rectangular_extrusion(&solid, decoder)?;
        // Keep the historical single-extrusion frame and rounding order.
        return Some(SourceGeometry::single(compose(
            compose(world, extrusion.solid.orientation),
            extrusion.profile.orientation,
        )));
    }
    if representation.get_string(2) != Some("SweptSolid") {
        return None;
    }

    // A body's IFC items are unordered. Compare their complete local records
    // without depending on STEP record numbers or the product's world position.
    let mut parts = Vec::with_capacity(ids.len());
    for id in ids {
        let solid = decoder.decode_by_id(id).ok()?;
        let extrusion = rectangular_extrusion(&solid, decoder)?;
        let sizes = [
            extrusion.dimensions.get_float(3)?,
            extrusion.dimensions.get_float(4)?,
            solid.get_float(3)?,
        ];
        if !sizes.iter().all(|n| n.is_finite() && *n > 0.) {
            return None;
        }
        let part: Vec<u64> = extrusion
            .solid
            .values()
            .chain(extrusion.profile.values())
            .chain(extrusion.direction)
            .chain(sizes)
            .map(|n| if n == 0. { 0 } else { n.to_bits() })
            .collect();
        parts.push(part);
    }
    parts.sort_unstable();
    if parts.windows(2).any(|p| p[0] == p[1]) {
        return None;
    }
    let mut hash = Sha256::new();
    hash.update(b"bim-drawing-ifc/rectangular-assembly-local-frames/1\0");
    hash.update((parts.len() as u64).to_le_bytes());
    for part in parts {
        for value in part {
            hash.update(value.to_le_bytes());
        }
    }
    Some(SourceGeometry {
        orientation: world,
        assembly_digest: Some(hash.finalize().into()),
        faceted: None,
        swept: None,
    })
}

fn zero_point(decoder: &mut EntityDecoder<'_>, id: u32) -> bool {
    decoder.get_cartesian_point_fast(id) == Some((0., 0., 0.))
}

fn mapped_orientation(
    item: &DecodedEntity,
    decoder: &mut EntityDecoder<'_>,
    world: Orientation,
) -> Option<SourceGeometry> {
    let representation = identity_mapped_representation(item, decoder)?;
    let items = representation.get_refs(3)?;
    if items.is_empty() || items.len() != representation.get_list(3)?.len() {
        return None;
    }
    if representation.get_string(2) == Some("Brep") {
        for id in items {
            let item = decoder.decode_by_id(id).ok()?;
            if item.ifc_type != IfcType::IfcFacetedBrep {
                return None;
            }
        }
        Some(SourceGeometry::single(world))
    } else {
        rectangular_body(&representation, decoder, world)
    }
}

fn identity_mapped_representation(
    item: &DecodedEntity,
    decoder: &mut EntityDecoder<'_>,
) -> Option<DecodedEntity> {
    if item.ifc_type != IfcType::IfcMappedItem {
        return None;
    }
    let source = decoder
        .decode_by_id(item.get_ref(IfcMappedItem::MAPPING_SOURCE.index())?)
        .ok()?;
    let target = decoder
        .decode_by_id(item.get_ref(IfcMappedItem::MAPPING_TARGET.index())?)
        .ok()?;
    let scale = target.get(Transform::SCALE.index());
    if source.ifc_type != IfcType::IfcRepresentationMap
        || target.ifc_type != IfcType::IfcCartesianTransformationOperator3D
        || ![
            Transform::AXIS1.index(),
            Transform::AXIS2.index(),
            Transform3D::AXIS3.index(),
        ]
        .into_iter()
        .all(|i| matches!(target.get(i), Some(AttributeValue::Null)))
        || !(matches!(scale, Some(AttributeValue::Null))
            || target.get_float(Transform::SCALE.index()) == Some(1.))
        || !zero_point(decoder, target.get_ref(Transform::LOCAL_ORIGIN.index())?)
    {
        return None;
    }
    let origin = decoder
        .decode_by_id(source.get_ref(IfcRepresentationMap::MAPPING_ORIGIN.index())?)
        .ok()?;
    if origin.ifc_type != IfcType::IfcAxis2Placement3D
        || !zero_point(decoder, origin.get_ref(0)?)
        || frame(&origin, decoder, false)?.orientation != IDENTITY
    {
        return None;
    }
    let representation = decoder
        .decode_by_id(source.get_ref(IfcRepresentationMap::MAPPED_REPRESENTATION.index())?)
        .ok()?;
    if representation.ifc_type != IfcType::IfcShapeRepresentation {
        return None;
    }
    Some(representation)
}

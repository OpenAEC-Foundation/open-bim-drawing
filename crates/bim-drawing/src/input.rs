use std::ops::Range;

/// Geometry generation selection; Current reports its actual semantics stamp. Legacy is frozen for already persisted OCS
/// references. SharedV2 remains the API default; object-isolated generation is
/// available through explicit Current selection. Unsupported inputs fail.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ProjectionProfile {
    #[default]
    SharedV2,
    OcsLegacyV1,
    /// Qualified current object-scoped projection, including mesh silhouettes.
    Current,
}

// Dense, zero-based indices into one frozen scene. Never persistent identities.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Copy)]
pub struct SourceHandle(pub usize);
#[derive(Clone, Debug, PartialEq, Eq, Hash, Copy)]
pub struct ObjectHandle(pub usize);
#[derive(Clone, Debug, PartialEq, Eq, Hash, Copy)]
pub struct MeshHandle(pub usize);
#[derive(Clone, Debug, PartialEq, Eq, Hash, Copy)]
pub struct MaterialHandle(pub usize);
#[derive(Clone, Debug, PartialEq, Eq, Hash, Copy)]
pub struct BatchHandle(pub usize);

// Scene-local group label; not an index into a separate table.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Copy)]
pub struct SeamGroup(pub usize);

/// Scene-local adjacency partition inside one object occurrence. Equal labels
/// connect ranges; different labels (including None) separate them. This is not
/// a closed-shell proof, a persistent feature ID, or cross-object join intent.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Copy)]
pub struct AdjacencyGroup(pub usize);

#[derive(Clone, Debug, PartialEq, Eq, Hash, Copy)]
pub struct PersistentIdRef<'a> {
    pub scheme: &'a str,
    pub value: &'a str,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Copy)]
pub enum IdentityRef<'a> {
    Persistent(PersistentIdRef<'a>),
    SnapshotLocal(&'a str),
}

#[derive(Clone, Debug)]
pub struct SourceRef<'a> {
    pub identity: PersistentIdRef<'a>,
    pub revision: &'a str,
}

#[derive(Clone, Debug)]
pub struct ObjectRef<'a> {
    pub source: SourceHandle,
    pub identity: IdentityRef<'a>,
}

#[derive(Clone, Debug)]
pub struct MaterialRef<'a> {
    pub source: SourceHandle,
    pub identity: IdentityRef<'a>,
}

#[derive(Clone, Debug)]
pub struct SceneFrameRef<'a> {
    pub coordinate_system: PersistentIdRef<'a>,
    pub origin_metres: [f64; 3],
}

#[derive(Clone, Copy, Debug)]
/// Tightly packed XYZ scalars; indices address vertices, not scalar offsets.
pub enum PositionBuffer<'a> {
    F32(&'a [f32]),
    F64(&'a [f64]),
}

#[derive(Clone, Debug)]
pub struct MeshRef<'a> {
    pub positions: PositionBuffer<'a>,
    pub indices: &'a [u32],
}

#[derive(Clone, Debug)]
/// Row-major affine placement in scene metres:
/// `p[i] = translation_metres[i] + sum(linear[i][j] * v[j] * metres_per_unit)`.
pub struct Placement {
    pub metres_per_unit: f64,
    pub linear: [[f64; 3]; 3],
    pub translation_metres: [f64; 3],
}

#[derive(Clone, Debug)]
pub struct Participation {
    pub cut: bool,
    pub project: bool,
    pub occlude: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Copy)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub enum Tone {
    Normal,
    Faint,
}

#[derive(Clone, Debug)]
pub struct PresentationRef<'a> {
    pub tone: Tone,
    pub cut_style: Option<&'a str>,
    pub projected_style: Option<&'a str>,
}

#[derive(Clone, Debug)]
/// One homogeneous attribution/rule range. `triangles` uses half-open triangle
/// ordinals: `a..b` reads `indices[3*a..3*b]` from the borrowed mesh.
pub struct BatchRef<'a> {
    pub mesh: MeshHandle,
    pub triangles: Range<usize>,
    pub object: ObjectHandle,
    pub part: Option<IdentityRef<'a>>,
    pub material: Option<MaterialHandle>,
    pub placement: Placement,
    pub participation: Participation,
    pub presentation: PresentationRef<'a>,
    pub seam_group: Option<SeamGroup>,
}

/// A frozen, evaluated scene: dense tables and every borrowed view must remain
/// unchanged for the complete `project` call. Lookups do no loading or geometry
/// evaluation. `Sync` permits shared access; the adapter still owns immutability.
///
/// Source identity is persistent; object keys are scoped to that source. Dense
/// handles and snapshot-local identities are never cross-result matching keys.
pub trait ProjectionScene: Sync {
    /// Optional explicit topology partition. Render buffers/materials/parts do
    /// not imply partitions. Only Current currently supports this input.
    fn adjacency_group(&self, _batch: BatchHandle) -> Option<AdjacencyGroup> {
        None
    }
    fn revision(&self) -> &str;
    fn frame(&self) -> SceneFrameRef<'_>;

    fn source_count(&self) -> usize;
    fn source(&self, id: SourceHandle) -> Option<SourceRef<'_>>;

    fn object_count(&self) -> usize;
    fn object(&self, id: ObjectHandle) -> Option<ObjectRef<'_>>;

    fn material_count(&self) -> usize;
    fn material(&self, id: MaterialHandle) -> Option<MaterialRef<'_>>;

    fn mesh_count(&self) -> usize;
    fn mesh(&self, id: MeshHandle) -> Option<MeshRef<'_>>;

    fn batch_count(&self) -> usize;
    fn batch(&self, id: BatchHandle) -> Option<BatchRef<'_>>;
}

#[derive(Clone, Debug)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub struct ViewFrame {
    pub origin_metres: [f64; 3],
    pub right: [f64; 3],
    pub up: [f64; 3],
    pub forward: [f64; 3],
}
impl ViewFrame {
    /// Local coordinates in metres. Looking along +Y puts +X on the right.
    /// Reverse both horizontal axes together to look from the other side.
    pub fn vertical(origin_metres: [f64; 3], right: [f64; 2]) -> Option<Self> {
        let n = right[0].hypot(right[1]);
        if !n.is_finite() || n == 0. || !origin_metres.iter().all(|v| v.is_finite()) {
            return None;
        }
        let [x, y] = right.map(|a| a / n);
        Some(Self {
            origin_metres,
            right: [x, y, 0.],
            up: [0., 0., 1.],
            forward: [-y, x, 0.],
        })
    }

    pub fn is_vertical(&self) -> bool {
        let [x, y, z] = self.right;
        z == 0.
            && self.up == [0., 0., 1.]
            && self.forward == [-y, x, 0.]
            && (x.hypot(y) - 1.).abs() <= 1e-12
    }

    /// Horizontal paper coordinate, vertical paper coordinate, positive depth.
    #[inline]
    pub(crate) fn coordinates(&self, p: [f64; 3]) -> [f64; 3] {
        let [ox, oy, oz] = self.origin_metres;
        let (x, y) = (p[0] - ox, p[1] - oy);
        if self.up[2] == 0. {
            return [x, y, oz - p[2]];
        }
        [
            x * self.right[0] + y * self.right[1],
            p[2] - oz,
            x * self.forward[0] + y * self.forward[1],
        ]
    }
}

#[derive(Clone, Debug)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub struct Rect2 {
    pub min_metres: [f64; 2],
    pub max_metres: [f64; 2],
}

#[derive(Clone, Debug)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub struct OrthographicView {
    pub frame: ViewFrame,
    pub depth_metres: f64,
    pub crop: Option<Rect2>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Copy)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub enum IdentityPolicy {
    RequirePersistentObjects,
    AllowSnapshotLocalObjects,
}

#[derive(Clone, Debug)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub struct GeometryTolerances {
    pub edge_snap_metres: f64,
    pub min_segment_metres: f64,
    pub crease_angle_radians: f64,
}

#[derive(Clone, Debug)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub struct DepthRasterOptions {
    /// Resolution along the longest UV extent. Current uses this as its line
    /// sampling scale; its triangle index uses tiles of 16 such pixels.
    pub long_side_pixels: u32,
    /// Lower bound on the pixel/sampling scale in view-plane metres.
    pub min_pixel_metres: f64,
    /// Absolute depth slack in metres for both raster and Current queries.
    pub absolute_bias_metres: f64,
    /// Additional depth slack multiplied by the effective pixel size.
    pub pixel_bias: f64,
}

#[derive(Clone, Debug)]
#[cfg_attr(feature = "worker", derive(serde::Serialize, serde::Deserialize))]
pub struct ProjectionOptions {
    pub identity_policy: IdentityPolicy,
    pub tolerances: GeometryTolerances,
    pub visibility: DepthRasterOptions,
}

#[derive(Clone)]
pub struct ProjectionInput<'a> {
    pub scene: &'a dyn ProjectionScene,
    pub view: &'a OrthographicView,
    pub options: &'a ProjectionOptions,
}

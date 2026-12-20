use bim_drawing::output::PersistentId;
use bim_drawing_ifc::{semantics::*, IfcSourceDescriptor};
pub const ROOMS: &str = include_str!("../fixtures/semantics/rooms.ifc");
pub fn source() -> IfcSourceDescriptor {
    let id = || PersistentId {
        scheme: "test".into(),
        value: "source".into(),
    };
    IfcSourceDescriptor {
        identity: id(),
        coordinate_system: id(),
    }
}
pub fn index(text: &str) -> SemanticIndex {
    read_semantics(text.as_bytes(), &source(), &SemanticRequest::default()).unwrap()
}

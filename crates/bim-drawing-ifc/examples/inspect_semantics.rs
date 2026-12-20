//! Read an IFC without preparing geometry. Only aggregates are printed.
use bim_drawing::output::PersistentId;
use bim_drawing_ifc::{semantics::*, IfcSourceDescriptor};
use std::collections::BTreeMap;
use std::time::Instant;

fn main() -> Result<(), String> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or("usage: inspect_semantics <file.ifc>")?;
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let id = PersistentId {
        scheme: "example".into(),
        value: "local".into(),
    };
    let source = IfcSourceDescriptor {
        identity: id.clone(),
        coordinate_system: id,
    };
    let request = SemanticRequest::default()
        .with_relationships()
        .with_property("Pset_WallCommon", "IsExternal")
        .with_property("Identity Data", "Number");
    let start = Instant::now();
    let index = read_semantics(&bytes, &source, &request)
        .map_err(|e| format!("{} {}", e.code, e.message))?;
    let read = start.elapsed();
    drop(bytes);
    let mut diagnostics = BTreeMap::new();
    for d in index.diagnostics() {
        *diagnostics.entry(d.code).or_insert(0usize) += 1;
    }
    println!(
        "revision={} read={read:?} diagnostics={diagnostics:?}",
        index.source_revision()
    );
    let rows = index.spaces(StoreyScope::All).unwrap();
    let mapping = RoomMapping {
        number: NumberMapping::Property {
            set: "Identity Data".into(),
            name: "Number".into(),
        },
        ..Default::default()
    };
    let mut net = vec![];
    let mut gross = 0;
    let mut numbered = 0;
    for space in &rows {
        let values = index.room_values(&space.identity.key, &mapping).unwrap();
        if let Some(area) = values.net.value() {
            net.push(area.square_metres.unwrap())
        }
        gross += usize::from(values.gross.value().is_some());
        numbered += usize::from(values.number.is_some());
    }
    let total = if net.is_empty() || net.len() != rows.len() {
        "unavailable".to_owned()
    } else {
        format!("{:.6}", net.iter().sum::<f64>())
    };
    println!(
        "spaces={} mapped_numbers={numbered} net={} gross={gross} total_net_m2={total}",
        rows.len(),
        net.len()
    );
    let mut walls = [0; 3];
    let mut doors = 0;
    let mut windows = 0;
    for e in index.elements(StoreyScope::All).unwrap() {
        match e.ifc_type.as_str() {
            "IFCWALL" | "IFCWALLSTANDARDCASE" | "IFCWALLELEMENTEDCASE" => {
                let field = index
                    .property(&e.identity.key, "Pset_WallCommon", "IsExternal")
                    .unwrap();
                walls[match field.value().and_then(PropertyValue::boolean) {
                    Some(true) => 0,
                    Some(false) => 1,
                    None => 2,
                }] += 1;
            }
            "IFCDOOR" | "IFCDOORSTANDARDCASE" => doors += 1,
            "IFCWINDOW" | "IFCWINDOWSTANDARDCASE" => windows += 1,
            _ => {}
        }
    }
    println!(
        "walls IsExternal=true:{} false:{} unknown:{} doors={doors} windows={windows}",
        walls[0], walls[1], walls[2]
    );
    inspect_links(&index)?;
    let counts = || {
        index
            .storeys()
            .iter()
            .map(|s| {
                index
                    .spaces(StoreyScope::One(s.identity.key.clone()))
                    .unwrap()
                    .len()
            })
            .collect::<Vec<_>>()
    };
    let expected = counts();
    let unresolved = index.spaces(StoreyScope::Unresolved).unwrap().len();
    assert_eq!(expected.iter().sum::<usize>() + unresolved, rows.len());
    let start = Instant::now();
    for _ in 0..1000 {
        assert_eq!(std::hint::black_box(counts()), expected);
    }
    println!(
        "spaces_per_storey={expected:?} unresolved={unresolved} 1000_storey_sweeps={:?}",
        start.elapsed()
    );
    Ok(())
}
fn inspect_links(index: &SemanticIndex) -> Result<(), String> {
    let counts = index.relationship_counts().map_err(|e| format!("{e:?}"))?;
    println!(
        "authored boundaries={} voids={} fills={}",
        counts.boundaries, counts.voids, counts.fills
    );
    let mut filling_ids = std::collections::BTreeSet::new();
    let mut hosts = 0;
    let mut openings = 0;
    let mut empty = 0;
    let mut incomplete = 0;
    let mut reverse = 0;
    let mut geometry = 0;
    let mut visited = std::collections::BTreeSet::new();
    for element in index.elements(StoreyScope::All).unwrap() {
        let key = &element.identity.key;
        match index.boundaries_for_element(key) {
            Ok(rows) => {
                reverse += rows.len();
                geometry += rows
                    .iter()
                    .filter(|r| r.connection_geometry.is_some())
                    .count();
            }
            Err(QueryError::Incomplete) => incomplete += 1,
            Err(e) => return Err(format!("boundary query {e:?}")),
        }
        match index.openings(key) {
            Ok(rows) => {
                hosts += usize::from(!rows.is_empty());
                for opening in rows {
                    if !visited.insert(opening.opening.step_id()) {
                        continue;
                    }
                    openings += 1;
                    empty += usize::from(opening.fillings.is_empty());
                    filling_ids.extend(opening.fillings.iter().map(|f| f.relation.step_id()));
                }
            }
            Err(QueryError::Incomplete) => incomplete += 1,
            Err(e) => return Err(format!("opening query {e:?}")),
        }
    }
    let mut forward = 0;
    for space in index.spaces(StoreyScope::All).unwrap() {
        match index.boundaries(&space.identity.key) {
            Ok(rows) => forward += rows.len(),
            Err(QueryError::Incomplete) => incomplete += 1,
            Err(e) => return Err(format!("space query {e:?}")),
        }
    }
    println!("room_boundaries={forward} element_boundaries={reverse} with_geometry={geometry} hosts={hosts} openings={openings} unfilled={empty} linked_fills={} incomplete_groups={incomplete}",filling_ids.len());
    Ok(())
}

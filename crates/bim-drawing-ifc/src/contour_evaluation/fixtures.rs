use super::*;

pub(super) fn l_shape() -> ProbeCase {
    ProbeCase {
        id: "asymmetric-l".into(),
        positions: vec![
            0., 0., 0., 4., 0., 0., 4., 1., 0., 1., 1., 0., 1., 3., 0., 0., 3., 0.,
        ],
        indices: vec![0, 1, 3, 1, 2, 3, 0, 3, 5, 3, 4, 5],
        expected: vec![vec![
            [0., 0.],
            [4., 0.],
            [4., 1.],
            [1., 1.],
            [1., 3.],
            [0., 3.],
        ]],
        placement: identity(),
        external_origin: [0.; 3],
        source: PersistentId {
            scheme: "test".into(),
            value: "synthetic".into(),
        },
        coordinate_system: PersistentId {
            scheme: "test-survey-frame".into(),
            value: "synthetic-zup".into(),
        },
        revision: "analytic-fixtures-v1".into(),
        objects: vec![Identity::Persistent(PersistentId {
            scheme: "test".into(),
            value: "object-a".into(),
        })],
        batches: vec![],
        clip: None,
        note: "Independent analytic footprint; raw outline is not a visible drawing.",
    }
}

pub(super) fn identity() -> Placement {
    Placement {
        metres_per_unit: 1.,
        linear: [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]],
        translation_metres: [0.; 3],
    }
}

pub(super) fn rectangle(id: &str, x: f32, width: f32, height: f32) -> ProbeCase {
    let mut c = l_shape();
    c.id = id.into();
    c.positions = vec![
        x,
        0.,
        0.,
        x + width,
        0.,
        0.,
        x + width,
        height,
        0.,
        x,
        height,
        0.,
    ];
    c.indices = vec![0, 1, 2, 0, 2, 3];
    c.expected = vec![vec![
        [x as f64, 0.],
        [(x + width) as f64, 0.],
        [(x + width) as f64, height as f64],
        [x as f64, height as f64],
    ]];
    c
}

pub(super) fn box_case() -> ProbeCase {
    let mut c = rectangle("box", 0., 4., 2.);
    c.positions = vec![
        0., 0., -1., 4., 0., -1., 4., 2., -1., 0., 2., -1., 0., 0., 3., 4., 0., 3., 4., 2., 3., 0.,
        2., 3.,
    ];
    c.indices = vec![
        0, 2, 1, 0, 3, 2, 4, 5, 6, 4, 6, 7, 0, 1, 5, 0, 5, 4, 1, 2, 6, 1, 6, 5, 2, 3, 7, 2, 7, 6,
        3, 0, 4, 3, 4, 7,
    ];
    c
}

pub(super) fn cylinder() -> ProbeCase {
    let mut c = rectangle("horizontal-cylinder-24", 0., 3., 2.);
    c.expected = vec![vec![[0., -1.], [3., -1.], [3., 1.], [0., 1.]]];
    c.positions.clear();
    c.indices.clear();
    for x in [0., 3.] {
        for i in 0..24 {
            let a = (i as f64) * std::f64::consts::TAU / 24.;
            c.positions.extend([x, a.cos() as f32, a.sin() as f32]);
        }
    }
    for i in 0..24u32 {
        let j = (i + 1) % 24;
        c.indices.extend([i, j, j + 24, i, j + 24, i + 24]);
        if i > 0 && i < 23 {
            c.indices.extend([0, j, i, 24, i + 24, j + 24]);
        }
    }
    c
}

pub(super) fn ring() -> ProbeCase {
    let mut c = rectangle("ring-hole", 0., 4., 4.);
    c.positions = vec![
        0., 0., 0., 4., 0., 0., 4., 4., 0., 0., 4., 0., 1., 1., 0., 3., 1., 0., 3., 3., 0., 1., 3.,
        0.,
    ];
    c.indices.clear();
    for i in 0..4u32 {
        let j = (i + 1) % 4;
        c.indices.extend([i, j, j + 4, i, j + 4, i + 4]);
    }
    c.expected
        .push(vec![[1., 1.], [3., 1.], [3., 3.], [1., 3.]]);
    c
}

pub(super) fn gap() -> ProbeCase {
    let mut c = rectangle("real-1mm-gap", 0., 1., 1.);
    let other = rectangle("second", 1.001, 1., 1.);
    c.positions.extend(other.positions);
    c.indices.extend(other.indices.iter().map(|i| i + 4));
    // Independent metric expectation: exact 1 mm clearance, not rounded mesh coordinates.
    c.expected
        .push(vec![[1.001, 0.], [2.001, 0.], [2.001, 1.], [1.001, 1.]]);
    c
}

pub(super) fn slender(width: f32) -> ProbeCase {
    let mut c = l_shape();
    c.id = format!("slender-{width}");
    c.positions = vec![0., 0., 0., 1000., 0., 0., 0., width, 0.];
    c.indices = vec![0, 1, 2];
    c.expected = vec![vec![[0., 0.], [1000., 0.], [0., width as f64]]];
    c
}

pub(super) fn roof() -> ProbeCase {
    let mut c = rectangle("roof-interior-ridge", 0., 4., 2.);
    c.positions = vec![
        0., 0., 0., 4., 0., 0., 4., 1., 1., 0., 1., 1., 4., 2., 0., 0., 2., 0.,
    ];
    c.indices = vec![0, 1, 2, 0, 2, 3, 3, 2, 4, 3, 4, 5];
    c
}

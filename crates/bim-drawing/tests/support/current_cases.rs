//! Independently authored controls for current projection qualification.
use super::FixtureScene;
use bim_drawing::input::Participation;
fn projected(mut s: FixtureScene) -> FixtureScene {
    s.view.depth_metres = 5.;
    for b in &mut s.batches {
        b.flags = Participation {
            cut: false,
            project: true,
            occlude: true,
        };
    }
    s
}
pub fn cylinder() -> FixtureScene {
    let mut s = FixtureScene::empty();
    let mut points = vec![];
    let mut indices = vec![];
    for x in [0., 2.] {
        for i in 0..24 {
            let a = i as f64 * std::f64::consts::TAU / 24.;
            points.extend([x, a.cos(), -2. + a.sin()]);
        }
    }
    for i in 0u32..24 {
        let j = (i + 1) % 24;
        indices.extend([i, j, i + 24, j, j + 24, i + 24]);
    }
    s.add(points, indices, 0);
    projected(s)
}
pub fn ring() -> FixtureScene {
    let mut s = FixtureScene::empty();
    let mut p = vec![];
    for [x, y] in [
        [-2., -2.],
        [2., -2.],
        [2., 2.],
        [-2., 2.],
        [-1., -1.],
        [1., -1.],
        [1., 1.],
        [-1., 1.],
    ] {
        p.extend([x, y, -1.]);
    }
    let mut i = vec![];
    for [a, b, c, d] in [[0, 1, 5, 4], [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7]] {
        i.extend([a, b, c, a, c, d]);
    }
    s.add(p, i, 0);
    projected(s)
}
pub fn roof() -> FixtureScene {
    let mut s = FixtureScene::empty();
    s.add(
        vec![
            -2., -2., -2., 2., -2., -2., 2., 0., -1., -2., 0., -1., 2., 2., -2., -2., 2., -2.,
        ],
        vec![0, 1, 2, 0, 2, 3, 3, 2, 4, 3, 4, 5],
        0,
    );
    projected(s)
}
pub fn stacked() -> FixtureScene {
    let mut s = FixtureScene::quad();
    s.ids.push("rear".into());
    let p = s.meshes[0]
        .0
        .iter()
        .enumerate()
        .map(|(i, v)| if i % 3 == 2 { -3. } else { *v })
        .collect();
    s.add(p, vec![0, 1, 2, 0, 2, 3], 1);
    projected(s)
}

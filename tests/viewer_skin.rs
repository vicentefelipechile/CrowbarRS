use std::path::PathBuf;

#[test]
fn skin_millie_frame_bounds() {
    let smd = PathBuf::from("/tmp/opencode/rusttest/milliefinal4/millie_pm_millie_0.smd");
    let anim = PathBuf::from("/tmp/opencode/rusttest/milliefinal4/millie_pm_anims/sit.smd");
    if !smd.exists() || !anim.exists() {
        return;
    }
    let mesh = crowbar_rs::viewer::load_reference_smd(&smd).unwrap();
    let clip = crowbar_rs::viewer::load_animation_smd(&anim).unwrap();
    for b in [0i32, 6, 13] {
        eprintln!("bind_world[{}]={:?}", b, mesh.bind_world.get(&b));
        eprintln!("bind_local[{}]={:?}", b, mesh.bind_local.get(&b));
    }
    eprintln!(
        "bones={} tris={} weights_sample={:?} bind_worlds={}",
        mesh.parents.len(),
        mesh.tris.len(),
        mesh.weights.first(),
        mesh.bind_world.len()
    );
    for fi in [0usize] {
        let skinned = crowbar_rs::viewer::skin_frame(&mesh, &clip, fi);
        let mut maxc = 0.0f32;
        for tri in &skinned {
            for p in tri {
                for c in p {
                    assert!(c.is_finite());
                    maxc = maxc.max(c.abs());
                }
            }
        }
        let near = skinned
            .iter()
            .flat_map(|t| t.iter())
            .filter(|p| p.iter().all(|c| c.abs() < 2.0))
            .count();
        eprintln!("frame {} maxcoord {} near_origin {}", fi, maxc, near);
        if fi == 0 {
            eprintln!("first tri frame30: {:?}", skinned[0]);
        }
        assert!(maxc < 200.0, "frame {} exploded: {}", fi, maxc);
    }
}

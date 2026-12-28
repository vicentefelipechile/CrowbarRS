use std::path::PathBuf;

#[test]
fn load_concha_reference_bounds() {
    let p = PathBuf::from("/tmp/opencode/rusttest/final-concha/concha_reference.smd");
    if !p.exists() {
        return;
    }
    let mesh = crowbar_rs::viewer::load_reference_smd(&p).unwrap();
    assert_eq!(mesh.tris.len(), 5553);
    let mut maxc = 0.0f32;
    for tri in &mesh.tris {
        for pt in tri {
            for c in pt {
                maxc = maxc.max(c.abs());
            }
        }
    }
    assert!(maxc < 20.0, "max coord {}", maxc);
    assert!(mesh.radius > 5.0 && mesh.radius < 10.0, "radius {}", mesh.radius);
}

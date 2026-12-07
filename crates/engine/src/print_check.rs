//! Print check: what a 3D printer building along +Z from its bed (the model's lowest point) would
//! struggle with, read off the display meshes. Overhangs are faces leaning down past an angle
//! from upright (not those lying on the bed); thin walls are where a ray going straight into the
//! body leaves it again sooner than the wall thickness asked.

use formply_geom::prelude::*;
use formply_geom::{Mesh, MeshIndex};
use plycore_record::Vec3;
use std::sync::{Arc, Mutex, PoisonError, Weak};

/// Faces closer to the bed than this (mm) lie on it: the bed carries them.
const ON_BED: f64 = 0.01;

/// Where the bed is: the lowest point of `meshes` (0 without any).
pub fn bed<'a>(meshes: impl IntoIterator<Item = &'a Mesh>) -> f64 {
    let low = meshes.into_iter().flat_map(|m| m.positions.iter()).map(|p| p.z).fold(f64::INFINITY, f64::min);
    if low.is_finite() { low } else { 0.0 }
}

/// How far a thickness ray starts inside the surface (mm), so it does not hit the triangle it
/// starts on.
const START_IN: f64 = 1e-4;

/// The wall thickness under each of `mesh`'s triangles (mm): the shortest way a ray, going
/// straight in from inside the triangle, travels before it leaves the body. `f32::MAX` where it
/// never does (an open sheet, say). Rays start at the middle and halfway to each corner, so a
/// long sliver over a thin spot finds it; never at a corner itself: a ray from a corner on an
/// edge runs along the face beside it and would find a wall there.
pub fn wall_thickness(mesh: &Mesh) -> Vec<f32> {
    let index = MeshIndex::triangles_only(mesh);
    mesh.triangles
        .iter()
        .map(|t| {
            let Some([a, b, c]) = mesh.tri(t) else { return f32::MAX };
            let Some(n) = (b - a).cross(c - a).normalized() else { return f32::MAX };
            let middle = (a + b + c) * (1.0 / 3.0);
            [middle, (middle + a) * 0.5, (middle + b) * 0.5, (middle + c) * 0.5]
                .into_iter()
                .filter_map(|p| index.raycast(mesh, p - n * START_IN, n * -1.0))
                .map(|(t, _)| (t + START_IN) as f32)
                .fold(f32::MAX, f32::min)
        })
        .collect()
}

/// [`wall_thickness`] of a display mesh, worked out once per mesh: the view asks again on each
/// rebuild, and the rays are the slow part. Kept while the mesh lives.
pub fn thickness(mesh: &Arc<Mesh>) -> Arc<Vec<f32>> {
    static KNOWN: Mutex<Vec<(Weak<Mesh>, Arc<Vec<f32>>)>> = Mutex::new(Vec::new());
    let mut known = KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
    // a Weak keeps its allocation, so a live entry's address is never another mesh's
    known.retain(|(m, _)| m.strong_count() > 0);
    if let Some((_, t)) = known.iter().find(|(m, _)| std::ptr::eq(m.as_ptr(), Arc::as_ptr(mesh))) {
        return Arc::clone(t);
    }
    let t = Arc::new(wall_thickness(mesh));
    known.push((Arc::downgrade(mesh), Arc::clone(&t)));
    t
}

/// [`wall_thickness`] at each of `mesh`'s positions, as the view shades it: the thinnest of the
/// triangles around it.
pub fn vertex_thickness(mesh: &Mesh, thickness: &[f32]) -> Vec<f32> {
    let mut v = vec![f32::MAX; mesh.positions.len()];
    for (t, &d) in mesh.triangles.iter().zip(thickness) {
        for &k in t {
            if let Some(x) = v.get_mut(k as usize) {
                *x = x.min(d);
            }
        }
    }
    v
}

/// What [`report`] found: the area of each problem and the middle of its largest triangle (where
/// to look), `None` without one.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PrintReport {
    pub overhang_mm2: f64,
    pub overhang_at: Option<Vec3>,
    pub thin_mm2: f64,
    pub thin_at: Option<Vec3>,
}

/// The overhangs (faces leaning down past `overhang` degrees from upright, off the [`bed`]) and
/// thin walls (under `wall` mm, by [`wall_thickness`], given with each mesh) of `meshes`.
pub fn report(meshes: &[(&Mesh, &[f32])], overhang: f64, wall: f64) -> PrintReport {
    let steep = overhang.to_radians().sin();
    let on_bed = bed(meshes.iter().map(|(m, _)| *m)) + ON_BED;
    let mut r = PrintReport::default();
    let (mut biggest_overhang, mut biggest_thin) = (0.0, 0.0);
    for (mesh, thickness) in meshes {
        for (t, &thin) in mesh.triangles.iter().zip(thickness.iter()) {
            let Some([a, b, c]) = mesh.tri(t) else { continue };
            let cross = (b - a).cross(c - a);
            let area = cross.len() / 2.0;
            let Some(n) = cross.normalized() else { continue };
            let middle = (a + b + c) * (1.0 / 3.0);
            if -n.z > steep && middle.z > on_bed {
                r.overhang_mm2 += area;
                if area > biggest_overhang {
                    (biggest_overhang, r.overhang_at) = (area, Some(middle));
                }
            }
            if f64::from(thin) < wall {
                r.thin_mm2 += area;
                if area > biggest_thin {
                    (biggest_thin, r.thin_at) = (area, Some(middle));
                }
            }
        }
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A box `w` × `w` × `h` standing on the ground, its triangles facing out.
    fn slab(w: f64, h: f64, z0: f64) -> Mesh {
        let p = |x: f64, y: f64, z: f64| Vec3::new(x * w, y * w, z0 + z * h);
        let quads = [
            ([p(0., 0., 0.), p(0., 1., 0.), p(1., 1., 0.), p(1., 0., 0.)], Vec3::new(0.0, 0.0, -1.0)),
            ([p(0., 0., 1.), p(1., 0., 1.), p(1., 1., 1.), p(0., 1., 1.)], Vec3::Z),
            ([p(0., 0., 0.), p(1., 0., 0.), p(1., 0., 1.), p(0., 0., 1.)], Vec3::new(0.0, -1.0, 0.0)),
            ([p(1., 1., 0.), p(0., 1., 0.), p(0., 1., 1.), p(1., 1., 1.)], Vec3::new(0.0, 1.0, 0.0)),
            ([p(0., 1., 0.), p(0., 0., 0.), p(0., 0., 1.), p(0., 1., 1.)], Vec3::new(-1.0, 0.0, 0.0)),
            ([p(1., 0., 0.), p(1., 1., 0.), p(1., 1., 1.), p(1., 0., 1.)], Vec3::new(1.0, 0.0, 0.0)),
        ];
        let mut m = Mesh::default();
        for (corners, n) in quads {
            let at = m.positions.len() as u32;
            m.positions.extend(corners);
            m.normals.extend([n; 4]);
            m.triangles.extend([[at, at + 1, at + 2], [at, at + 2, at + 3]]);
            m.tri_face.extend([0, 0]);
        }
        m
    }

    #[test]
    fn a_thin_plate_is_thin_and_a_block_is_not() {
        let plate = slab(20.0, 0.5, 0.0);
        let t = wall_thickness(&plate);
        assert!(t.iter().all(|&x| (x - 0.5).abs() < 1e-3 || x > 19.0), "{t:?}");
        // the bottom face's corners are thin, its sides' (20 mm across) are not
        let corners = vertex_thickness(&plate, &t);
        assert!(corners[..4].iter().all(|&x| (x - 0.5).abs() < 1e-3) && corners[8..].iter().all(|&x| x > 19.0), "{corners:?}");
        let r = report(&[(&plate, &t)], 45.0, 0.8);
        assert!(r.thin_mm2 > 0.0 && r.thin_at.is_some());
        let block = slab(20.0, 20.0, 0.0);
        let t = wall_thickness(&block);
        assert_eq!(report(&[(&block, &t)], 45.0, 0.8).thin_mm2, 0.0);
    }

    /// A block on the bed has no overhang, wherever the bed is; a second one above it has.
    #[test]
    fn the_underside_overhangs_only_off_the_bed() {
        for z0 in [0.0, -7.5, 12.0] {
            let on = slab(10.0, 10.0, z0);
            let r = report(&[(&on, &wall_thickness(&on))], 45.0, 0.8);
            assert_eq!((r.overhang_mm2, r.overhang_at), (0.0, None), "bed at {z0}");
        }
        let (on, lifted) = (slab(10.0, 10.0, 0.0), slab(10.0, 10.0, 15.0));
        let r = report(&[(&on, &wall_thickness(&on)), (&lifted, &wall_thickness(&lifted))], 45.0, 0.8);
        assert!((r.overhang_mm2 - 100.0).abs() < 1e-9, "{r:?}");
        assert!(r.overhang_at.is_some_and(|p| (p.z - 15.0).abs() < 1e-9));
    }

    /// The same mesh is measured once; another one gets its own.
    #[test]
    fn thickness_is_kept_per_mesh() {
        let (a, b) = (Arc::new(slab(20.0, 0.5, 0.0)), Arc::new(slab(20.0, 2.0, 0.0)));
        assert!(Arc::ptr_eq(&thickness(&a), &thickness(&a)));
        assert!(!Arc::ptr_eq(&thickness(&a), &thickness(&b)));
        assert_eq!(*thickness(&b), wall_thickness(&b));
    }
}

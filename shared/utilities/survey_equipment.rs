//! Standalone equipment for reviewed gaps in an exterior survey.
use super::shapes::{Ink::M, drum};
use crate::{
    city::{Batches, Mat, Scene},
    map,
};
use glam::{Vec2, Vec3, Vec3Swizzles};
use serde_json::Value;

fn height([a, b, c]: [Vec3; 3], at: Vec2) -> Option<f32> {
    let (p, u, v) = (at - a.xz(), b - a, c - a);
    let det = u.xz().perp_dot(v.xz());
    if det.abs() < 1e-7 {
        return None;
    }
    let i = p.perp_dot(v.xz()) / det;
    let j = u.xz().perp_dot(p) / det;
    (i >= -1e-5 && j >= -1e-5 && i + j <= 1.00001).then_some(a.y + i * u.y + j * v.y)
}

// Test the footprint against the current scene, including earlier placements.
// A changed roof or a newly authored object requires a fresh decision.
fn support(s: &Scene, exterior: &Batches, at: Vec2, half: Vec2, roof: bool, ground: f32) -> Option<f32> {
    let mut levels = [f32::NEG_INFINITY; 9];
    let mut highest = f32::NEG_INFINITY;
    for batch in exterior
        .values()
        .chain(s.batches.values())
        .chain(s.instances.iter().flat_map(|(_, _, b)| b.values()))
    {
        for (face, _) in batch.faces() {
            let [a, b, c] = face.map(|v| v.xz() - at);
            if a.min(b).min(c).cmpgt(half).any() || a.max(b).max(c).cmplt(-half).any() {
                continue;
            }
            for v in face {
                if (v.xz() - at).abs().cmple(half).all() {
                    highest = highest.max(v.y);
                }
            }
            for (i, y) in levels.iter_mut().enumerate() {
                let p = at + half * Vec2::new((i % 3) as f32 - 1., (i / 3) as f32 - 1.);
                if let Some(h) = height(face, p) {
                    *y = y.max(h);
                }
            }
        }
    }
    if roof {
        let y = levels[4];
        (y >= ground + 2. && highest <= y + 0.05 && levels.iter().all(|h| (h - y).abs() <= 0.05)).then_some(y)
    } else {
        let y = levels.into_iter().fold(highest, f32::max);
        (y <= ground + 0.25).then_some(ground.max(y))
    }
}

pub fn place(s: &mut Scene, exterior: &Batches, row: &Value) {
    let id = row["id"].as_str().unwrap();
    assert!(
        !s.instances.iter().any(|(name, _, _)| name == id),
        "duplicate placement {id}"
    );
    let at = Vec2::from_array(serde_json::from_value(row["xz"][0].clone()).unwrap());
    let kind = row["kind"].as_str().unwrap();
    let number = |k: &str, fallback: f32| row[k].as_f64().map_or(fallback, |n| n as f32);
    let (model, defaults, draw): (_, _, fn(&mut Scene, Vec3, Vec3)) = match kind {
        "hvac" => ("utilities/hvac/package", [1.2, 1., 1.], cooler),
        "vent" => ("utilities/hvac/vent", [0.6, 0.55, 0.6], hood),
        "cabinet" => ("utilities/boxes/field", [1., 1.35, 0.7], cabinet),
        "yard-light" => ("lighting/posts/site", [0.5, 6., 0.5], light),
        _ => panic!("unsupported equipment {id}"),
    };
    let [l, h, w] = defaults;
    let size = Vec3::new(number("long", l), number("high", number("tall", h)), number("wide", w));
    let roof = row["on"] == "roof";
    let y = support(
        s,
        exterior,
        at,
        size.xz() * 0.5 + Vec2::splat(0.06),
        roof,
        map::ground(at),
    )
    .unwrap_or_else(|| panic!("review occupied or unsupported placement {id}"));
    s.named_instance(id.to_owned(), |obj| {
        obj.shared_model(model);
        draw(obj, Vec3::new(at.x, y, at.y), size);
    });
}

fn cooler(s: &mut Scene, base: Vec3, size: Vec3) {
    let (l, h, w) = (size.x, size.y, size.z);
    let block = |s: &mut Scene, mat, y, dim| s.mat(mat).block(base + Vec3::Y * y, Vec3::X, dim);
    block(s, Mat::Concrete, 0.03, Vec3::new(l, 0.14, w));
    block(s, Mat::PaintGrey, 0.51 * h, Vec3::new(l * 0.94, 0.88 * h, w * 0.94));
    for i in 0..6 {
        block(
            s,
            Mat::Charcoal,
            (0.24 + 0.10 * i as f32) * h,
            Vec3::new(l * 0.96, h * 0.04, w * 0.96),
        );
    }
    block(s, Mat::Metal, 0.94 * h, Vec3::new(l, 0.04 * h, w));
    let radius = l.min(w) * 0.36;
    let p = base.xz().to_array();
    drum(
        s,
        M(Mat::Charcoal),
        p,
        (base.y + 0.96 * h, radius),
        (base.y + 0.98 * h, radius),
        16,
        0.,
    );
    for i in -3..=3 {
        let offset = radius * i as f32 / 4.;
        let length = 2. * (radius * radius - offset * offset).sqrt();
        s.mat(Mat::Steel).block(
            base + Vec3::new(0., 0.99 * h, offset),
            Vec3::X,
            Vec3::new(length, 0.02 * h, 0.025),
        );
    }
}

fn hood(s: &mut Scene, base: Vec3, size: Vec3) {
    for (mat, y, h, w) in [
        (Mat::Metal, 0.08, 0.24, 0.95),
        (Mat::Charcoal, 0.48, 0.6, 0.62),
        (Mat::Steel, 0.88, 0.24, 1.),
    ] {
        s.mat(mat)
            .block(base + Vec3::Y * size.y * y, Vec3::X, size * Vec3::new(w, h, w));
    }
}

fn cabinet(s: &mut Scene, base: Vec3, size: Vec3) {
    let (l, h, w) = (size.x, size.y, size.z);
    s.mat(Mat::Concrete).block(base, Vec3::X, Vec3::new(l, 0.28, w));
    s.mat(Mat::PaintGrey).block(
        base + Vec3::Y * (h + 0.14) * 0.5,
        Vec3::X,
        Vec3::new(l * 0.95, h - 0.14, w * 0.95),
    );
    for side in [-1., 1.] {
        let front = base + Vec3::new(0., (h + 0.14) * 0.5, 0.475 * w);
        s.mat(Mat::Steel).block(
            front + Vec3::X * side * l * 0.23,
            Vec3::X,
            Vec3::new(l * 0.44, h - 0.24, 0.04),
        );
        s.mat(Mat::Charcoal).block(
            front + Vec3::new(side * 0.055, 0., 0.035),
            Vec3::X,
            Vec3::new(0.026, 0.18, 0.035),
        );
    }
}

fn light(s: &mut Scene, base: Vec3, size: Vec3) {
    let p = base.xz().to_array();
    drum(
        s,
        M(Mat::Concrete),
        p,
        (base.y - 0.18, 0.25),
        (base.y + 0.65, 0.25),
        12,
        0.,
    );
    drum(
        s,
        M(Mat::Metal),
        p,
        (base.y + 0.65, 0.11),
        (base.y + size.y, 0.06),
        10,
        0.,
    );
    let top = base + Vec3::Y * size.y;
    s.mat(Mat::Metal)
        .block(top + Vec3::new(0.35, -0.1, 0.), Vec3::X, Vec3::new(0.7, 0.1, 0.1));
    s.mat(Mat::Charcoal)
        .block(top + Vec3::new(0.83, -0.08, 0.), Vec3::X, Vec3::new(0.6, 0.16, 0.32));
    s.mat(Mat::LampPale)
        .block(top + Vec3::new(0.83, -0.17, 0.), Vec3::X, Vec3::new(0.54, 0.035, 0.28));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roof_needs_clear_level_support_across_the_whole_base() {
        let mut s = Scene::default();
        let mut exterior = Scene::default();
        let check = |scene: &Scene, b: &Batches, x| support(scene, b, Vec2::new(x, 0.), Vec2::splat(0.6), true, 1.);
        assert_eq!(check(&s, &exterior.batches, 0.), None);
        exterior
            .mat(Mat::Concrete)
            .block(Vec3::Y * 4.5, Vec3::X, Vec3::new(6., 1., 6.));
        assert_eq!(check(&s, &exterior.batches, 0.), Some(5.));
        assert_eq!(check(&s, &exterior.batches, 2.6), None);
        // A narrow obstruction between the samples must still prevent placement.
        s.named_instance("previous".into(), |obj| {
            obj.shared_model("utilities/hvac/vent");
            hood(obj, Vec3::new(0.25, 5., 0.25), Vec3::splat(0.2));
        });
        assert_eq!(check(&s, &exterior.batches, 0.), None);
        assert_eq!(support(&s, &exterior.batches, Vec2::ZERO, Vec2::ONE, false, 1.), None);
    }

    #[test]
    fn survey_ids_do_not_renumber_other_equipment() {
        let mut s = Scene::default();
        let draw = |obj: &mut Scene| cooler(obj, Vec3::ZERO, Vec3::ONE);
        s.place("ac-unit", "utilities/hvac/package", draw);
        s.named_instance("mb-0123456789".into(), |obj| {
            obj.shared_model("utilities/hvac/package");
            draw(obj);
        });
        s.place("ac-unit", "utilities/hvac/package", draw);
        let ids: Vec<_> = s.instances.iter().map(|(name, _, _)| name.as_str()).collect();
        assert_eq!(ids, ["ac-unit-01", "mb-0123456789", "ac-unit-02"]);
        assert!(s.instances.iter().all(|(_, _, b)| b.values().any(|v| !v.is_empty())));
    }
}

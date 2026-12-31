// Adapted from mandatoryfuntime 4efa165, copyright 2026 Kerry Hatcher (MIT).
use super::*;
#[derive(Default)]
pub struct Batch {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub indices: Vec<u32>,
    /// One for each position, or none at all. See `tint`.
    pub colours: Vec<[f32; 4]>,
}

impl Batch {
    /// A triangle facing `normal`, whichever way round its corners are given.
    pub fn triangle(&mut self, [a, b, c]: [Vec3; 3], normal: Vec3) {
        let first = self.positions.len() as u32;
        let flip = (b - a).cross(c - a).dot(normal) < 0.0;
        for corner in if flip { [a, c, b] } else { [a, b, c] } {
            self.positions.push(corner.to_array());
            self.normals.push(normal.to_array());
        }
        self.indices.extend([first, first + 1, first + 2]);
    }

    /// A flat four-sided face, with its corners in order around the edge.
    pub fn quad(&mut self, [a, b, c, d]: [Vec3; 4], normal: Vec3) {
        let first = self.positions.len() as u32;
        self.positions
            .extend([a, b, c, d].map(|corner| corner.to_array()));
        self.normals.extend([normal.to_array(); 4]);
        // Two triangles that share two corners. Each is turned by itself, as `triangle` does.
        for ([p, q, r], [i, j, k]) in [([a, b, c], [0, 1, 2]), ([a, c, d], [0, 2, 3])] {
            let flip = (q - p).cross(r - p).dot(normal) < 0.0;
            self.indices
                .extend((if flip { [i, k, j] } else { [i, j, k] }).map(|corner| first + corner));
        }
    }

    /// A box centred on `at`. `size` runs along `along` (a level direction), up, and the
    /// level direction square to both.
    pub fn block(&mut self, at: Vec3, along: Vec3, size: Vec3) {
        self.box_on([along, Vec3::Y, along.cross(Vec3::Y)], at, size);
    }

    fn box_on(&mut self, axes: [Vec3; 3], at: Vec3, size: Vec3) {
        let size = size.abs();
        if size.x <= 1e-4 || size.y <= 1e-4 || size.z <= 1e-4 {
            return;
        }
        let half = [
            axes[0] * size.x / 2.0,
            axes[1] * size.y / 2.0,
            axes[2] * size.z / 2.0,
        ];
        let corner = |sx: f32, sy: f32, sz: f32| at + half[0] * sx + half[1] * sy + half[2] * sz;
        let c = [
            corner(-1.0, -1.0, -1.0),
            corner(1.0, -1.0, -1.0),
            corner(1.0, 1.0, -1.0),
            corner(-1.0, 1.0, -1.0),
            corner(-1.0, -1.0, 1.0),
            corner(1.0, -1.0, 1.0),
            corner(1.0, 1.0, 1.0),
            corner(-1.0, 1.0, 1.0),
        ];
        for (face, normal) in [
            ([c[1], c[5], c[6], c[2]], axes[0]),
            ([c[0], c[3], c[7], c[4]], -axes[0]),
            ([c[3], c[2], c[6], c[7]], axes[1]),
            ([c[0], c[4], c[5], c[1]], -axes[1]),
            ([c[4], c[7], c[6], c[5]], axes[2]),
            ([c[0], c[1], c[2], c[3]], -axes[2]),
        ] {
            self.quad(face, normal);
        }
    }

    /// A level sheet in the shape of `outline`, facing up, or down if `up` is false.
    pub fn sheet(&mut self, outline: &[[f32; 2]], y: f32, up: bool) {
        let normal = if up { Vec3::Y } else { Vec3::NEG_Y };
        for t in triangulate(outline) {
            self.triangle(
                t.map(|i| Vec3::new(outline[i][0], y, outline[i][1])),
                normal,
            );
        }
    }

    /// The upright walls around `outline`, facing outwards.
    pub fn walls(&mut self, outline: &[[f32; 2]], y0: f32, y1: f32) {
        for (a, b) in edges(outline) {
            let (low, high) = (Vec3::Y * y0, Vec3::Y * y1);
            self.quad([a + low, b + low, b + high, a + high], outward(a, b));
        }
    }

    /// As `block`, but tilted: `along` need not be level, and `up` is square to it.
    pub fn tilted_block(&mut self, at: Vec3, along: Vec3, up: Vec3, size: Vec3) {
        self.box_on([along, up, along.cross(up)], at, size);
    }

    /// A smooth ball with few faces, stretched to `radii`, for leaves.
    pub fn tuft(&mut self, at: Vec3, radii: Vec3) {
        let first = self.positions.len() as u32;
        for corner in &TUFT.0 {
            self.positions.push((at + *corner * radii).to_array());
            self.normals.push((*corner / radii).normalize().to_array());
        }
        self.indices.extend(TUFT.1.iter().map(|i| first + i));
    }

    /// A tree seen from far away: a four-sided cone with soft edges.
    pub fn cone(&mut self, base: Vec3, radius: f32, height: f32) {
        let first = self.positions.len() as u32;
        self.positions.push((base + Vec3::Y * height).to_array());
        self.normals.push([0.0, 1.0, 0.0]);
        for side in [Vec3::X, Vec3::NEG_Z, Vec3::NEG_X, Vec3::Z] {
            self.positions.push((base + side * radius).to_array());
            self.normals
                .push((side + Vec3::Y * 0.4).normalize().to_array());
        }
        for i in 0..4 {
            self.indices
                .extend([first, first + 1 + i, first + 1 + (i + 1) % 4]);
        }
    }

    /// Adds all of another batch, with its colours if it has any. Else the next `tint` colours it.
    pub fn append(&mut self, other: Batch) {
        if !other.colours.is_empty() {
            self.colours
                .resize(self.positions.len(), LinearRgba::WHITE.to_f32_array());
            self.colours.extend(&other.colours);
        }
        let first = self.positions.len() as u32;
        self.positions.extend(other.positions);
        self.normals.extend(other.normals);
        self.indices
            .extend(other.indices.into_iter().map(|i| first + i));
    }

    /// As `append`, with the other batch moved, turned and scaled the same in all directions.
    pub fn append_at(&mut self, mut other: Batch, place: Transform) {
        for at in &mut other.positions {
            *at = place.transform_point(Vec3::from(*at)).to_array();
        }
        for normal in &mut other.normals {
            *normal = (place.rotation * Vec3::from(*normal)).to_array();
        }
        self.append(other);
    }

    /// Colours everything added since the last call.
    pub fn tint(&mut self, colour: LinearRgba) {
        self.colours
            .resize(self.positions.len(), colour.to_f32_array());
    }

    /// As `tint`, with a colour for each corner by its place.
    pub fn tint_by(&mut self, colour: impl Fn(Vec3) -> LinearRgba) {
        for at in &self.positions[self.colours.len()..] {
            self.colours.push(colour(Vec3::from(*at)).to_f32_array());
        }
    }

    /// Faces that share their corners, each with its place and normal.
    pub fn net(
        &mut self,
        corners: impl IntoIterator<Item = (Vec3, Vec3)>,
        faces: impl IntoIterator<Item = u32>,
    ) {
        let first = self.positions.len() as u32;
        for (at, normal) in corners {
            self.positions.push(at.to_array());
            self.normals.push(normal.to_array());
        }
        self.indices.extend(faces.into_iter().map(|i| first + i));
    }
}

/// The corners and faces of a unit ball: an octahedron with each face split into four.
static TUFT: LazyLock<(Vec<Vec3>, Vec<u32>)> = LazyLock::new(|| {
    let mut corners: Vec<Vec3> = Vec::new();
    let mut index = |p: Vec3| {
        let known = corners.iter().position(|q| q.distance(p) < 1e-3);
        known.unwrap_or_else(|| {
            corners.push(p);
            corners.len() - 1
        }) as u32
    };
    let mut faces = Vec::new();
    for (x, y, z) in [Vec3::X, Vec3::NEG_X]
        .into_iter()
        .flat_map(|x| [Vec3::Y, Vec3::NEG_Y].map(|y| (x, y)))
        .flat_map(|(x, y)| [Vec3::Z, Vec3::NEG_Z].map(|z| (x, y, z)))
    {
        let [a, b, c] = if x.cross(y).dot(z) > 0.0 {
            [x, y, z]
        } else {
            [x, z, y]
        };
        let [ab, bc, ca] = [
            (a + b).normalize(),
            (b + c).normalize(),
            (c + a).normalize(),
        ];
        faces.extend([a, ab, ca, ab, b, bc, ca, bc, c, ab, bc, ca].map(&mut index));
    }
    (corners, faces)
});

/// The edges of an outline, as pairs of points at height 0.
pub fn edges(outline: &[[f32; 2]]) -> impl Iterator<Item = (Vec3, Vec3)> + '_ {
    let at = |[x, z]: [f32; 2]| Vec3::new(x, 0.0, z);
    (0..outline.len()).map(move |i| (at(outline[i]), at(outline[(i + 1) % outline.len()])))
}

/// The direction out of the building from its edge `a` to `b`.
pub fn outward(a: Vec3, b: Vec3) -> Vec3 {
    let d = (b - a).normalize();
    Vec3::new(d.z, 0.0, -d.x)
}

/// Whether `p` is inside an outline.
pub fn contains(outline: &[[f32; 2]], p: Vec2) -> bool {
    let mut inside = false;
    for (a, b) in edges(outline) {
        if (a.z > p.y) != (b.z > p.y) && p.x < a.x + (p.y - a.z) / (b.z - a.z) * (b.x - a.x) {
            inside = !inside;
        }
    }
    inside
}

/// Splits an outline with a positive shoelace area into triangles, by cutting off one
/// corner at a time.
pub fn triangulate(outline: &[[f32; 2]]) -> Vec<[usize; 3]> {
    let at = |i: usize| Vec2::from(outline[i]);
    let turn = |a: Vec2, b: Vec2, c: Vec2| (b - a).perp_dot(c - a);
    // A cut that goes through a corner lists it twice. Neither of the two would be an ear, and a real corner would be dropped for them.
    let twice_in_a_row =
        |i: usize| at(i).distance_squared(at((i + outline.len() - 1) % outline.len())) < 1.6e-5;
    let mut left: Vec<usize> = (0..outline.len()).filter(|&i| !twice_in_a_row(i)).collect();
    let mut triangles = Vec::new();
    while left.len() > 2 {
        let n = left.len();
        let ear = (0..n).find(|&i| {
            let [a, b, c] = [left[(i + n - 1) % n], left[i], left[(i + 1) % n]];
            turn(at(a), at(b), at(c)) > 0.0
                && left
                    .iter()
                    .filter(|&&j| j != a && j != b && j != c)
                    .all(|&j| {
                        let p = at(j);
                        turn(at(a), at(b), p) < 0.0
                            || turn(at(b), at(c), p) < 0.0
                            || turn(at(c), at(a), p) < 0.0
                    })
        });
        // Only corners on a straight line are left without an ear. Dropping one is safe.
        let i = ear.unwrap_or(0);
        if ear.is_some() {
            triangles.push([left[(i + n - 1) % n], left[i], left[(i + 1) % n]]);
        }
        left.remove(i);
    }
    triangles
}

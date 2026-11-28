use crate::structs::world::Vec3f;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MobBounds {
    pub min: Vec3f,
    pub max: Vec3f,
}

impl MobBounds {
    pub fn cube(centre: Vec3f, half: f32) -> MobBounds {
        MobBounds {
            min: Vec3f { x: centre.x - half, y: centre.y - half, z: centre.z - half },
            max: Vec3f { x: centre.x + half, y: centre.y + half, z: centre.z + half },
        }
    }

    pub fn centre(&self) -> Vec3f {
        Vec3f {
            x: (self.min.x + self.max.x) * 0.5,
            y: (self.min.y + self.max.y) * 0.5,
            z: (self.min.z + self.max.z) * 0.5,
        }
    }

    pub fn corners(&self) -> [Vec3f; 8] {
        let (a, b) = (self.min, self.max);
        [
            Vec3f { x: a.x, y: a.y, z: a.z },
            Vec3f { x: b.x, y: a.y, z: a.z },
            Vec3f { x: a.x, y: b.y, z: a.z },
            Vec3f { x: b.x, y: b.y, z: a.z },
            Vec3f { x: a.x, y: a.y, z: b.z },
            Vec3f { x: b.x, y: a.y, z: b.z },
            Vec3f { x: a.x, y: b.y, z: b.z },
            Vec3f { x: b.x, y: b.y, z: b.z },
        ]
    }

    // Splits the box into 8 equal octants, each with half the edge length.
    pub fn split8(&self) -> [MobBounds; 8] {
        let c = self.centre();
        let corners = self.corners();
        std::array::from_fn(|i| {
            let corner = corners[i];
            MobBounds {
                min: Vec3f { x: corner.x.min(c.x), y: corner.y.min(c.y), z: corner.z.min(c.z) },
                max: Vec3f { x: corner.x.max(c.x), y: corner.y.max(c.y), z: corner.z.max(c.z) },
            }
        })
    }
}

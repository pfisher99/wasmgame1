use std::collections::HashMap;

use crate::math::Vec2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Entity(u32);

impl Entity {
    pub fn id(self) -> u32 {
        self.0
    }
}

#[derive(Debug, Clone)]
pub struct Transform {
    pub position: Vec2,
    pub size: Vec2,
    pub rotation_radians: f32,
}

#[derive(Debug, Clone)]
pub struct Sprite {
    pub color: String,
}

#[derive(Default)]
pub struct World {
    next_entity: u32,
    transforms: HashMap<Entity, Transform>,
    sprites: HashMap<Entity, Sprite>,
    velocities: HashMap<Entity, Vec2>,
}

impl World {
    pub fn new() -> Self {
        Self {
            next_entity: 1,
            ..Self::default()
        }
    }

    pub fn spawn_sprite(
        &mut self,
        position: Vec2,
        size: Vec2,
        color: impl Into<String>,
        velocity: Vec2,
    ) -> Entity {
        let entity = Entity(self.next_entity);
        self.next_entity += 1;

        self.transforms.insert(
            entity,
            Transform {
                position,
                size,
                rotation_radians: 0.0,
            },
        );
        self.sprites.insert(
            entity,
            Sprite {
                color: color.into(),
            },
        );
        self.velocities.insert(entity, velocity);

        entity
    }

    pub fn transform(&self, entity: Entity) -> Option<&Transform> {
        self.transforms.get(&entity)
    }

    pub fn transform_mut(&mut self, entity: Entity) -> Option<&mut Transform> {
        self.transforms.get_mut(&entity)
    }

    pub fn sprite_mut(&mut self, entity: Entity) -> Option<&mut Sprite> {
        self.sprites.get_mut(&entity)
    }

    pub fn set_velocity(&mut self, entity: Entity, velocity: Vec2) {
        self.velocities.insert(entity, velocity);
    }

    pub fn update_motion(&mut self, dt_seconds: f32, world_size: Vec2) {
        let ids: Vec<Entity> = self.transforms.keys().copied().collect();

        for entity in ids {
            let Some(velocity) = self.velocities.get_mut(&entity) else {
                continue;
            };
            let Some(transform) = self.transforms.get_mut(&entity) else {
                continue;
            };

            transform.position += *velocity * dt_seconds;

            let max_x = (world_size.x - transform.size.x).max(0.0);
            let max_y = (world_size.y - transform.size.y).max(0.0);

            if transform.position.x <= 0.0 {
                transform.position.x = 0.0;
                velocity.x = velocity.x.abs();
            } else if transform.position.x >= max_x {
                transform.position.x = max_x;
                velocity.x = -velocity.x.abs();
            }

            if transform.position.y <= 0.0 {
                transform.position.y = 0.0;
                velocity.y = velocity.y.abs();
            } else if transform.position.y >= max_y {
                transform.position.y = max_y;
                velocity.y = -velocity.y.abs();
            }
        }
    }

    pub fn renderables(&self) -> impl Iterator<Item = (&Transform, &Sprite)> {
        self.sprites
            .iter()
            .filter_map(|(entity, sprite)| self.transforms.get(entity).map(|transform| (transform, sprite)))
    }
}

#[cfg(test)]
mod tests {
    use super::World;
    use crate::math::Vec2;

    #[test]
    fn motion_updates_position() {
        let mut world = World::new();
        let entity = world.spawn_sprite(
            Vec2::new(10.0, 10.0),
            Vec2::new(10.0, 10.0),
            "#fff",
            Vec2::new(20.0, 0.0),
        );

        world.update_motion(0.5, Vec2::new(500.0, 500.0));

        let x = world
            .transform(entity)
            .expect("entity should exist")
            .position
            .x;
        assert!(x > 10.0);
    }
}

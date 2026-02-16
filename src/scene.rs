use crate::{input::InputSnapshot, math::Vec2, renderer::Renderer, world::World};

pub trait Scene {
    fn name(&self) -> &str {
        "Unnamed"
    }

    fn on_enter(&mut self, _world: &mut World) {}

    fn update(&mut self, world: &mut World, input: &InputSnapshot, dt_seconds: f32, viewport: Vec2);

    fn render(&self, world: &World, renderer: &Renderer);
}

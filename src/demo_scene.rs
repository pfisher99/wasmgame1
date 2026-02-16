use crate::{
    input::InputSnapshot,
    math::Vec2,
    renderer::Renderer,
    scene::Scene,
    world::{Entity, World},
};

pub struct DemoScene {
    player: Option<Entity>,
    palette_index: usize,
}

const PALETTE: [&str; 6] = [
    "#f95738",
    "#f4d35e",
    "#ee964b",
    "#0d3b66",
    "#faf0ca",
    "#6ca6c1",
];

impl DemoScene {
    pub fn new() -> Self {
        Self {
            player: None,
            palette_index: 0,
        }
    }

    fn is_down_any(input: &InputSnapshot, keys: &[&str]) -> bool {
        keys.iter().any(|key| input.is_key_down(key))
    }

    fn next_color(&mut self) -> &'static str {
        self.palette_index = (self.palette_index + 1) % PALETTE.len();
        PALETTE[self.palette_index]
    }
}

impl Scene for DemoScene {
    fn name(&self) -> &str {
        "Demo"
    }

    fn on_enter(&mut self, world: &mut World) {
        let player = world.spawn_sprite(
            Vec2::new(200.0, 200.0),
            Vec2::new(48.0, 48.0),
            "#f95738",
            Vec2::ZERO,
        );
        self.player = Some(player);

        world.spawn_sprite(
            Vec2::new(420.0, 180.0),
            Vec2::new(36.0, 36.0),
            "#6ca6c1",
            Vec2::new(90.0, 120.0),
        );
        world.spawn_sprite(
            Vec2::new(650.0, 410.0),
            Vec2::new(42.0, 42.0),
            "#f4d35e",
            Vec2::new(-140.0, 95.0),
        );
        world.spawn_sprite(
            Vec2::new(800.0, 120.0),
            Vec2::new(28.0, 28.0),
            "#ee964b",
            Vec2::new(-110.0, -130.0),
        );
    }

    fn update(&mut self, world: &mut World, input: &InputSnapshot, dt_seconds: f32, viewport: Vec2) {
        if let Some(player) = self.player {
            let mut direction = Vec2::ZERO;

            if Self::is_down_any(input, &["w", "W", "ArrowUp"]) {
                direction.y -= 1.0;
            }
            if Self::is_down_any(input, &["s", "S", "ArrowDown"]) {
                direction.y += 1.0;
            }
            if Self::is_down_any(input, &["a", "A", "ArrowLeft"]) {
                direction.x -= 1.0;
            }
            if Self::is_down_any(input, &["d", "D", "ArrowRight"]) {
                direction.x += 1.0;
            }

            if let Some(transform) = world.transform_mut(player) {
                let speed = 320.0;
                transform.position += direction.normalized() * speed * dt_seconds;

                let max = Vec2::new(
                    (viewport.x - transform.size.x).max(0.0),
                    (viewport.y - transform.size.y).max(0.0),
                );
                transform.position = transform.position.clamp(Vec2::ZERO, max);
            }

            let space_pressed = input.was_key_just_pressed(" ")
                || input.was_key_just_pressed("Space")
                || input.was_key_just_pressed("Spacebar");
            if space_pressed {
                let color = self.next_color();
                if let Some(sprite) = world.sprite_mut(player) {
                    sprite.color = color.to_string();
                }
            }
        }

        world.update_motion(dt_seconds, viewport);
    }

    fn render(&self, world: &World, renderer: &Renderer) {
        renderer.clear();
        renderer.draw_grid(48.0, "rgba(250, 240, 202, 0.08)");
        renderer.draw_world(world);

        renderer.draw_text(
            "WASD / Arrow Keys: move",
            Vec2::new(18.0, 30.0),
            "#faf0ca",
            "600 16px 'Trebuchet MS', sans-serif",
        );
        renderer.draw_text(
            "Space: cycle player color",
            Vec2::new(18.0, 54.0),
            "#ee964b",
            "600 16px 'Trebuchet MS', sans-serif",
        );
    }
}

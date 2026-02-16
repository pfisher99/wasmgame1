use wasm_bindgen::{JsCast, JsValue};
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

use crate::{
    math::Vec2,
    world::{Sprite, Transform, World},
};

pub struct Renderer {
    canvas: HtmlCanvasElement,
    context: CanvasRenderingContext2d,
    clear_color: String,
}

impl Renderer {
    pub fn from_canvas(canvas: HtmlCanvasElement) -> Result<Self, JsValue> {
        let context = canvas
            .get_context("2d")?
            .ok_or_else(|| JsValue::from_str("2D context unavailable"))?
            .dyn_into::<CanvasRenderingContext2d>()?;

        Ok(Self {
            canvas,
            context,
            clear_color: "#0b1020".to_string(),
        })
    }

    pub fn sync_canvas_size(&self) {
        let width = self.canvas.client_width().max(1) as u32;
        let height = self.canvas.client_height().max(1) as u32;

        if self.canvas.width() != width {
            self.canvas.set_width(width);
        }
        if self.canvas.height() != height {
            self.canvas.set_height(height);
        }
    }

    pub fn set_clear_color(&mut self, color: impl Into<String>) {
        self.clear_color = color.into();
    }

    pub fn viewport(&self) -> Vec2 {
        Vec2::new(self.canvas.width() as f32, self.canvas.height() as f32)
    }

    pub fn clear(&self) {
        let viewport = self.viewport();
        self.context.set_fill_style_str(self.clear_color.as_str());
        self.context
            .fill_rect(0.0, 0.0, viewport.x as f64, viewport.y as f64);
    }

    pub fn draw_rect(&self, transform: &Transform, sprite: &Sprite) {
        self.context.set_fill_style_str(sprite.color.as_str());
        self.context.fill_rect(
            transform.position.x as f64,
            transform.position.y as f64,
            transform.size.x as f64,
            transform.size.y as f64,
        );
    }

    pub fn draw_outline_rect(&self, transform: &Transform, color: &str, width: f64) {
        self.context.set_stroke_style_str(color);
        self.context.set_line_width(width);
        self.context.stroke_rect(
            transform.position.x as f64,
            transform.position.y as f64,
            transform.size.x as f64,
            transform.size.y as f64,
        );
    }

    pub fn draw_world(&self, world: &World) {
        for (transform, sprite) in world.renderables() {
            self.draw_rect(transform, sprite);
            self.draw_outline_rect(transform, "rgba(255,255,255,0.10)", 1.0);
        }
    }

    pub fn draw_grid(&self, cell: f32, color: &str) {
        if cell <= 1.0 {
            return;
        }

        let viewport = self.viewport();
        self.context.set_stroke_style_str(color);
        self.context.set_line_width(1.0);

        let mut x = 0.0;
        while x <= viewport.x {
            self.context.begin_path();
            self.context.move_to(x as f64, 0.0);
            self.context.line_to(x as f64, viewport.y as f64);
            self.context.stroke();
            x += cell;
        }

        let mut y = 0.0;
        while y <= viewport.y {
            self.context.begin_path();
            self.context.move_to(0.0, y as f64);
            self.context.line_to(viewport.x as f64, y as f64);
            self.context.stroke();
            y += cell;
        }
    }

    pub fn draw_text(&self, text: &str, position: Vec2, color: &str, font: &str) {
        self.context.set_font(font);
        self.context.set_fill_style_str(color);
        let _ = self
            .context
            .fill_text(text, position.x as f64, position.y as f64);
    }
}

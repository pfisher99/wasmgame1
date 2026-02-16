use std::{cell::RefCell, rc::Rc};

use wasm_bindgen::{prelude::Closure, JsCast, JsValue};

use crate::{
    demo_scene::DemoScene,
    input::Input,
    math::Vec2,
    renderer::Renderer,
    scene::Scene,
    world::World,
};

thread_local! {
    static APP: RefCell<Option<AppHandle>> = const { RefCell::new(None) };
}

struct AppHandle {
    _runtime: Rc<RefCell<Runtime>>,
    _frame_callback: Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>>,
}

struct Runtime {
    renderer: Renderer,
    input: Input,
    scene: Box<dyn Scene>,
    world: World,
    last_timestamp_ms: Option<f64>,
    fps: f64,
}

impl Runtime {
    fn new(renderer: Renderer, input: Input) -> Self {
        let mut world = World::new();
        let mut scene: Box<dyn Scene> = Box::new(DemoScene::new());
        scene.on_enter(&mut world);

        Self {
            renderer,
            input,
            scene,
            world,
            last_timestamp_ms: None,
            fps: 0.0,
        }
    }

    fn tick(&mut self, timestamp_ms: f64) {
        self.renderer.sync_canvas_size();

        let dt_seconds = if let Some(last) = self.last_timestamp_ms {
            ((timestamp_ms - last) / 1000.0).clamp(0.0, 1.0 / 15.0) as f32
        } else {
            1.0 / 60.0
        };
        self.last_timestamp_ms = Some(timestamp_ms);

        self.fps = if dt_seconds > 0.0 {
            1.0 / dt_seconds as f64
        } else {
            0.0
        };

        let viewport = self.renderer.viewport();
        let snapshot = self.input.snapshot();
        self.scene
            .update(&mut self.world, &snapshot, dt_seconds, viewport);
        self.scene.render(&self.world, &self.renderer);

        self.renderer.draw_text(
            &format!("Scene: {}  FPS: {:.0}", self.scene.name(), self.fps),
            Vec2::new(18.0, viewport.y - 20.0),
            "#f4d35e",
            "600 14px 'Trebuchet MS', sans-serif",
        );

        self.input.end_frame();
    }
}

pub fn start(canvas_id: &str) -> Result<(), JsValue> {
    let window = web_sys::window().ok_or_else(|| JsValue::from_str("window not available"))?;
    let document = window
        .document()
        .ok_or_else(|| JsValue::from_str("document not available"))?;
    let canvas = document
        .get_element_by_id(canvas_id)
        .ok_or_else(|| JsValue::from_str("canvas not found by id"))?
        .dyn_into::<web_sys::HtmlCanvasElement>()?;

    let renderer = Renderer::from_canvas(canvas.clone())?;
    let input = Input::new(&window, &canvas)?;
    let runtime = Rc::new(RefCell::new(Runtime::new(renderer, input)));

    let frame_callback: Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>> = Rc::new(RefCell::new(None));
    let frame_callback_for_tick = frame_callback.clone();
    let runtime_for_tick = runtime.clone();

    *frame_callback.borrow_mut() = Some(Closure::wrap(Box::new(move |timestamp_ms: f64| {
        runtime_for_tick.borrow_mut().tick(timestamp_ms);

        if let Some(window) = web_sys::window() {
            let callback_ref = frame_callback_for_tick.borrow();
            if let Some(callback) = callback_ref.as_ref() {
                let _ = window.request_animation_frame(callback.as_ref().unchecked_ref());
            }
        }
    }) as Box<dyn FnMut(_)>));

    if let Some(callback) = frame_callback.borrow().as_ref() {
        window.request_animation_frame(callback.as_ref().unchecked_ref())?;
    }

    APP.with(|slot| {
        *slot.borrow_mut() = Some(AppHandle {
            _runtime: runtime,
            _frame_callback: frame_callback,
        });
    });

    Ok(())
}

use std::{cell::RefCell, collections::HashSet, rc::Rc};

use wasm_bindgen::{prelude::Closure, JsCast, JsValue};
use web_sys::{HtmlCanvasElement, KeyboardEvent, MouseEvent, Window};

use crate::math::Vec2;

#[derive(Default)]
struct InputState {
    keys_down: HashSet<String>,
    prev_keys_down: HashSet<String>,
    mouse_down: bool,
    prev_mouse_down: bool,
    mouse_position: Vec2,
}

impl InputState {
    fn snapshot(&self) -> InputSnapshot {
        InputSnapshot {
            keys_down: self.keys_down.clone(),
            prev_keys_down: self.prev_keys_down.clone(),
            mouse_down: self.mouse_down,
            prev_mouse_down: self.prev_mouse_down,
            mouse_position: self.mouse_position,
        }
    }
}

#[derive(Clone, Debug)]
pub struct InputSnapshot {
    keys_down: HashSet<String>,
    prev_keys_down: HashSet<String>,
    mouse_down: bool,
    prev_mouse_down: bool,
    pub mouse_position: Vec2,
}

impl InputSnapshot {
    pub fn is_key_down(&self, key: &str) -> bool {
        self.keys_down.contains(key)
    }

    pub fn was_key_just_pressed(&self, key: &str) -> bool {
        self.keys_down.contains(key) && !self.prev_keys_down.contains(key)
    }

    pub fn is_mouse_down(&self) -> bool {
        self.mouse_down
    }

    pub fn was_mouse_just_pressed(&self) -> bool {
        self.mouse_down && !self.prev_mouse_down
    }
}

pub struct Input {
    state: Rc<RefCell<InputState>>,
    _keydown: Closure<dyn FnMut(KeyboardEvent)>,
    _keyup: Closure<dyn FnMut(KeyboardEvent)>,
    _mousedown: Closure<dyn FnMut(MouseEvent)>,
    _mouseup: Closure<dyn FnMut(MouseEvent)>,
    _mousemove: Closure<dyn FnMut(MouseEvent)>,
}

impl Input {
    pub fn new(window: &Window, canvas: &HtmlCanvasElement) -> Result<Self, JsValue> {
        let state = Rc::new(RefCell::new(InputState::default()));

        let state_for_keydown = state.clone();
        let keydown = Closure::wrap(Box::new(move |event: KeyboardEvent| {
            if event.repeat() {
                return;
            }
            state_for_keydown.borrow_mut().keys_down.insert(event.key());
        }) as Box<dyn FnMut(_)>);
        window.add_event_listener_with_callback("keydown", keydown.as_ref().unchecked_ref())?;

        let state_for_keyup = state.clone();
        let keyup = Closure::wrap(Box::new(move |event: KeyboardEvent| {
            state_for_keyup.borrow_mut().keys_down.remove(&event.key());
        }) as Box<dyn FnMut(_)>);
        window.add_event_listener_with_callback("keyup", keyup.as_ref().unchecked_ref())?;

        let state_for_mousedown = state.clone();
        let mousedown = Closure::wrap(Box::new(move |_event: MouseEvent| {
            state_for_mousedown.borrow_mut().mouse_down = true;
        }) as Box<dyn FnMut(_)>);
        canvas.add_event_listener_with_callback("mousedown", mousedown.as_ref().unchecked_ref())?;

        let state_for_mouseup = state.clone();
        let mouseup = Closure::wrap(Box::new(move |_event: MouseEvent| {
            state_for_mouseup.borrow_mut().mouse_down = false;
        }) as Box<dyn FnMut(_)>);
        canvas.add_event_listener_with_callback("mouseup", mouseup.as_ref().unchecked_ref())?;

        let state_for_mousemove = state.clone();
        let canvas_for_mousemove = canvas.clone();
        let mousemove = Closure::wrap(Box::new(move |event: MouseEvent| {
            let rect = canvas_for_mousemove.get_bounding_client_rect();
            let x = event.client_x() as f32 - rect.left() as f32;
            let y = event.client_y() as f32 - rect.top() as f32;
            state_for_mousemove.borrow_mut().mouse_position = Vec2::new(x, y);
        }) as Box<dyn FnMut(_)>);
        canvas.add_event_listener_with_callback("mousemove", mousemove.as_ref().unchecked_ref())?;

        Ok(Self {
            state,
            _keydown: keydown,
            _keyup: keyup,
            _mousedown: mousedown,
            _mouseup: mouseup,
            _mousemove: mousemove,
        })
    }

    pub fn end_frame(&self) {
        let mut state = self.state.borrow_mut();
        let current_keys = state.keys_down.clone();
        state.prev_keys_down = current_keys;
        state.prev_mouse_down = state.mouse_down;
    }

    pub fn snapshot(&self) -> InputSnapshot {
        self.state.borrow().snapshot()
    }
}

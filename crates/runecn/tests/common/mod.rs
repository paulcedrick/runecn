//! Driving a component as a person would, with no window.
#![allow(dead_code)] // Each test file uses some of these.

use rune::rune_json::Value;
use rune::{Cx, El, ElementInfo, Env, Key, KeyEvent, Mods, Runtime};

pub const SHIFT: Mods = Mods {
    shift: true,
    ..Mods::NONE
};
pub const CTRL: Mods = Mods {
    ctrl: true,
    ..Mods::NONE
};

pub fn run<S: 'static>(
    app: S,
    view: fn(&S, &mut Cx<S>) -> El,
    size: (f32, f32),
    dark: bool,
) -> Runtime<S> {
    let env = Env {
        system_dark: dark,
        scale: 2.0,
    };
    let mut rt = Runtime::new(app, view, size, env);
    settle(&mut rt);
    rt
}

/// Long enough for every transition to finish.
pub fn settle<S: 'static>(rt: &mut Runtime<S>) {
    for _ in 0..30 {
        rt.frame(1.0 / 60.0);
    }
}

pub fn press<S: 'static>(rt: &mut Runtime<S>, key: Key) {
    press_with(rt, key, Mods::NONE);
}

pub fn press_with<S: 'static>(rt: &mut Runtime<S>, key: Key, mods: Mods) {
    rt.key(KeyEvent { key, mods });
    settle(rt);
}

pub fn type_text<S: 'static>(rt: &mut Runtime<S>, text: &str) {
    for c in text.chars() {
        press(rt, Key::Text(c.to_string()));
    }
}

pub fn click_at<S: 'static>(rt: &mut Runtime<S>, (x, y): (f32, f32)) {
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(rt);
}

/// Presses the middle of the element with this key.
pub fn click<S: 'static>(rt: &mut Runtime<S>, key: &str) {
    let at = rt
        .find(key)
        .unwrap_or_else(|| panic!("{key} is not on screen"));
    click_at(rt, at);
}

pub fn element<S: 'static>(rt: &Runtime<S>, key: &str) -> Option<ElementInfo> {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
}

/// The key of what has keyboard focus.
pub fn focused<S: 'static>(rt: &Runtime<S>) -> Option<String> {
    rt.elements()
        .into_iter()
        .find(|e| e.focused)
        .and_then(|e| e.key)
}

/// What a screen reader is told about the element with this key.
pub struct Spoken(Value);

impl Spoken {
    pub fn role(&self) -> &str {
        self.0["role"].as_str().unwrap_or_default()
    }

    pub fn name(&self) -> &str {
        self.0["name"].as_str().unwrap_or_default()
    }

    pub fn value(&self) -> &str {
        self.0["value"].as_str().unwrap_or_default()
    }

    /// The number, the lowest and highest it can be, and the size of a step if it has steps.
    pub fn range(&self) -> Vec<f64> {
        let parts = self.0["range"].as_array().into_iter().flatten();
        parts.filter_map(Value::as_f64).collect()
    }

    pub fn description(&self) -> &str {
        self.0["description"].as_str().unwrap_or_default()
    }

    /// What pressing it opens, such as `dialog` or `listbox`.
    pub fn opens(&self) -> &str {
        self.0["hasPopup"].as_str().unwrap_or_default()
    }

    pub fn is(&self, state: &str) -> bool {
        self.0["states"]
            .as_array()
            .is_some_and(|states| states.iter().any(|s| s == state))
    }
}

pub fn spoken<S: 'static>(rt: &mut Runtime<S>, key: &str) -> Option<Spoken> {
    fn find<'a>(node: &'a Value, key: &str) -> Option<&'a Value> {
        if node["key"] == key {
            return Some(node);
        }
        node["children"]
            .as_array()?
            .iter()
            .find_map(|c| find(c, key))
    }
    find(&rt.accessibility_json(), key).cloned().map(Spoken)
}

/// Every border and ring on screen: where it is, its width and its colour.
pub fn borders<S: 'static>(rt: &Runtime<S>) -> Vec<([f32; 4], f32, [f32; 4])> {
    rt.instances
        .iter()
        .filter(|i| i.params[1] == rune::render::KIND_RECT && i.border[3] > 0.0)
        .map(|i| (i.rect, i.params[0], i.border))
        .collect()
}

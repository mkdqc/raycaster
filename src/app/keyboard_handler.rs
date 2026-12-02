use speedy2d::window::VirtualKeyCode;
use std::collections::HashSet;

pub struct KeyboardHandler(HashSet<VirtualKeyCode>);

impl KeyboardHandler {
    pub fn new() -> Self {
        Self(HashSet::new())
    }
    pub fn is_key_down(&self, virtual_key: VirtualKeyCode) -> bool {
        self.0.contains(&virtual_key)
    }

    pub fn keydown(&mut self, virtual_key: VirtualKeyCode) {
        self.0.insert(virtual_key);
    }

    pub fn keyup(&mut self, virtual_key: VirtualKeyCode) {
        self.0.remove(&virtual_key);
    }
}

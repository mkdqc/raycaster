use speedy2d::dimen::Vec2;

pub struct Mouse {
    pos: Vec2,
}

impl Mouse {
    pub fn new() -> Self {
        let pos = Vec2::new(0.0, 0.0);
        Self { pos }
    }

    pub fn position(&self) -> Vec2 {
        self.pos
    }

    pub fn update(&mut self, new_pos: Vec2) {
        self.pos = new_pos
    }
}


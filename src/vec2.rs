use std::ops;

#[derive(Debug, Copy, Clone)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    pub fn copy_speedy2d(v: &speedy2d::dimen::Vec2) -> Self {
        Self { x: v.x, y: v.y }
    }
    pub fn into_speedy2d(self) -> speedy2d::dimen::Vec2 {
        speedy2d::dimen::Vec2 {
            x: self.x,
            y: self.y,
        }
    }

    pub fn into_u32(self) -> speedy2d::dimen::Vector2<u32> {
        speedy2d::dimen::Vector2::new(self.x as u32, self.y as u32)
    }

    pub fn mag_sq(&self) -> f32 {
        self.x * self.x + self.y * self.y
    }

    pub fn mag(&self) -> f32 {
        self.mag_sq().sqrt()
    }

    pub fn normalized(&self) -> Option<Self> {
        let mag = self.mag();
        if mag == 0.0 {
            None
        } else {
            Some(Self {
                x: self.x / mag,
                y: self.y / mag,
            })
        }
    }

    pub fn rotate(&mut self, radians: f32) {
        let (sin, cos) = radians.sin_cos();
        let old_x = self.x;
        self.x = self.x * cos - self.y * sin;
        self.y = old_x * sin + self.y * cos;
    }
    pub fn rotated(&self, radians: f32) -> Self {
        let (sin, cos) = radians.sin_cos();

        let new_direction_x = self.x * cos - self.y * sin;
        let new_direction_y = self.x * sin + self.y * cos;

        Self::new(new_direction_x, new_direction_y)
    }
    pub fn rotated_90_degrees_counterclockwise(&self) -> Self {
        Self {
            x: -self.y,
            y: self.x,
        }
    }
    pub fn rotated_90_degrees_clockwise(&self) -> Self {
        Self {
            x: self.y,
            y: -self.x,
        }
    }
}

impl ops::Add<Vec2> for Vec2 {
    type Output = Vec2;

    fn add(self, rhs: Vec2) -> Self::Output {
        Self::Output {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}
impl ops::Add<&Vec2> for Vec2 {
    type Output = Vec2;

    fn add(self, rhs: &Vec2) -> Self::Output {
        Self::Output {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}
impl ops::Add<Vec2> for &Vec2 {
    type Output = Vec2;

    fn add(self, rhs: Vec2) -> Self::Output {
        Self::Output {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl ops::AddAssign<Vec2> for Vec2 {
    fn add_assign(&mut self, rhs: Vec2) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

impl ops::AddAssign<&Vec2> for Vec2 {
    fn add_assign(&mut self, rhs: &Vec2) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

impl ops::Sub<Vec2> for Vec2 {
    type Output = Vec2;

    fn sub(self, rhs: Vec2) -> Self::Output {
        Self::Output {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl ops::SubAssign<Vec2> for Vec2 {
    fn sub_assign(&mut self, rhs: Vec2) {
        self.x -= rhs.x;
        self.y -= rhs.y;
    }
}

impl ops::Mul<f32> for Vec2 {
    type Output = Vec2;

    fn mul(self, rhs: f32) -> Self::Output {
        Self::Output {
            x: self.x * rhs,
            y: self.y * rhs,
        }
    }
}

impl ops::Div<f32> for Vec2 {
    type Output = Vec2;

    fn div(self, rhs: f32) -> Self::Output {
        assert_ne!(rhs, 0.0);
        Self::Output {
            x: self.x / rhs,
            y: self.y / rhs,
        }
    }
}
impl ops::Div<f32> for &Vec2 {
    type Output = Vec2;

    fn div(self, rhs: f32) -> Self::Output {
        assert_ne!(rhs, 0.0);
        Self::Output {
            x: self.x / rhs,
            y: self.y / rhs,
        }
    }
}

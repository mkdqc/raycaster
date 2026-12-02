use speedy2d::color::Color;
use speedy2d::dimen::Vec2;
use speedy2d::dimen::Vector2;

#[derive(Debug)]
pub struct PixelBuffer {
    size: Vector2<u32>,
    buffer: Vec<u8>,
}

impl PixelBuffer {
    pub fn new(size: Vector2<u32>) -> Self {
        let buffer = vec![0xFF; (size.x * size.y * 4) as usize]; // * 4 because RGBA
        Self { size, buffer }
    }

    pub fn iter(&self) -> impl Iterator<Item = &[u8; 4]> {
        self.buffer.as_chunks::<4>().0.iter()
    }
    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut [u8; 4]> {
        self.buffer.as_chunks_mut::<4>().0.iter_mut()
    }

    pub fn size(&self) -> Vector2<u32> {
        self.size
    }

    pub fn buffer(&self) -> &Vec<u8> {
        &self.buffer
    }

    // pub fn pixel(&self, position: Vector2<u32>) -> Color {
    //     let index = position.y * self.size().x + position.x;
    //     let [r, g, b, a] = self
    //         .iter()
    //         .nth(index as usize)
    //         .expect("PixelBuffer Size issue")
    //         .map(|byte| byte as f32);

    //     Color::from_rgba(r, g, b, a)
    // }

    pub fn set_pixel(&mut self, position: Vec2, color: Color) {
        let index = (position.y * self.size().x as f32 + position.x) as usize;
        let index = index * 4;
        self.buffer[index] = (color.r() * 255.0) as u8;
        self.buffer[index + 1] = (color.g() * 255.0) as u8;
        self.buffer[index + 2] = (color.b() * 255.0) as u8;
        self.buffer[index + 3] = (color.a() * 255.0) as u8;
    }

    // pub fn draw(&self, graphics: &mut Graphics2D) {
    //     // Render frame
    //     let img = graphics
    //         .create_image_from_raw_pixels(
    //             RGBA,
    //             speedy2d::image::ImageSmoothingMode::Linear,
    //             self.size(),
    //             self.buffer(),
    //         )
    //         .expect("Could not create image from PixelBuffer");
    //     graphics.draw_image((0.0, 0.0), &img);
    // }
}

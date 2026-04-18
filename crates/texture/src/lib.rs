use halogen_backend::texture::TextureBackend;
use halogen_color::Color;

#[derive(Clone)]
pub struct Texture {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<Color>,
}

impl Default for Texture {
    fn default() -> Self {
        Self::new(800, 600, Color::BLACK)
    }
}

impl TextureBackend for Texture {
    fn new(width: usize, height: usize, color: Color) -> Self {
        let pixels = vec![color; width * height];
        Self { width, height, pixels }
    }

    fn get_width(&self) -> usize {
        self.width
    }

    fn get_height(&self) -> usize {
        self.height
    }

    fn set_pixel(&mut self, x: usize, y: usize, color: Color) {
        if x < self.width && y < self.height {
            let index = y * self.width + x;
            self.pixels[index] = color;
        }
    }

    fn get_pixel(&self, x: usize, y: usize) -> Option<&Color> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let index = y * self.width + x;
        self.pixels.get(index)
    }
}


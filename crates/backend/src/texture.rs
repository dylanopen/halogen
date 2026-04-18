use halogen_color::Color;

pub trait TextureBackend : Default+Clone {
    fn new(width: usize, height: usize, color: Color) -> Self;
    fn get_width(&self) -> usize;
    fn get_height(&self) -> usize;
    fn set_pixel(&mut self, x: usize, y: usize, color: Color);
    fn get_pixel(&self, x: usize, y: usize) -> Option<&Color>;

    fn get_pixels(&self) -> Vec<&Color> {
        let mut pixels = Vec::new();
        for y in 0..self.get_height() {
            for x in 0..self.get_width() {
                let pixel = self.get_pixel(x, y).unwrap_or_else(|| {
                    panic!("Buggy texture implementation: get_pixel returned None for in-bounds ({}, {})", x, y)
                });
                pixels.push(pixel);
            }
        }
        pixels
    }
}

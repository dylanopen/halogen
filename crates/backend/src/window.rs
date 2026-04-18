use halogen_window_events::WindowEvent;

use crate::texture::TextureBackend;

pub trait WindowBackend : Default {
    fn new(title: &str, width: usize, height: usize) -> Self;
    fn display_texture(&mut self, texture: &impl TextureBackend);
    fn is_open(&self) -> bool;
    fn get_width(&self) -> usize;
    fn get_height(&self) -> usize;
    fn get_title(&self) -> &str;
    fn poll_events(&mut self) -> Vec<WindowEvent>;
    fn close(&mut self);
}

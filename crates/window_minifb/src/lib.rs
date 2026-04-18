use halogen_backend::{texture::TextureBackend, window::WindowBackend};
use halogen_window_events::WindowEvent;

pub struct Window {
    pub title: String,
    pub width: usize,
    pub height: usize,
    is_open: bool,
    mini_window: minifb::Window,
}

impl WindowBackend for Window {
    fn new(title: &str, width: usize, height: usize) -> Self {
        let mut mini_window = minifb::Window::new(
            title,
            width,
            height,
            minifb::WindowOptions::default(),
        ).unwrap();
        mini_window.set_target_fps(60);

        Self {
            title: title.to_string(),
            width,
            height,
            is_open: true,
            mini_window,
        }
    }

    fn display_texture(&mut self, texture: &impl TextureBackend) {
        let raw_pixels = texture.get_pixels().iter().map(|color| {
            (color.r as u32) << 16 | (color.g as u32) << 8 | color.b as u32
        }).collect::<Vec<u32>>();

        self.mini_window.update_with_buffer(&raw_pixels, texture.get_width(), texture.get_height()).unwrap();
    }

    fn is_open(&self) -> bool {
        self.is_open
    }

    fn get_width(&self) -> usize {
        self.width
    }

    fn get_height(&self) -> usize {
        self.height
    }

    fn get_title(&self) -> &str {
        &self.title
    }

    fn close(&mut self) {
        self.is_open = false;
    }

    fn poll_events(&mut self) -> Vec<WindowEvent> {
        let mut events = Vec::new();
        if !self.mini_window.is_open() {
            self.is_open = false;
            events.push(WindowEvent::Close);
        }
        events
    }
}

impl Default for Window {
    fn default() -> Self {
        Self::new("Halogen Window", 800, 600)
    }
}

impl Window {
    pub fn set_fps(&mut self, target_fps: usize) {
        self.mini_window.set_target_fps(target_fps);
    }
}


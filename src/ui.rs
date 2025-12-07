use winit::dpi::PhysicalPosition;
use winit::event::ElementState;
use softbuffer::Rect;

/// Messages that UI components can emit
#[derive(Debug, Clone)]
pub enum Message {
    ButtonClicked { id: String },
    // Easy to add new message types without modifying existing code
}

/// Generic events to pass to widgets
#[derive(Debug, Clone, Copy)]
pub enum UIEvent<'a> {
    CursorMoved { position: &'a PhysicalPosition<f64> },
    MouseInput { state: ElementState, position: &'a PhysicalPosition<f64> },
}

fn rgba_be(r: u8, g: u8, b: u8, _a: u8) -> u32 {
    u32::from_be_bytes([0, r, g, b])
}

pub trait BufWidget {
    fn update(&mut self, event: UIEvent);

    fn render(&self, buffer: &mut [u32], buffer_width: u32, buffer_height: u32);

    fn set_pos(&mut self, x: u32, y: u32);
}

pub struct Button {
    id: String,
    pos_loc: Rect,
    color: u32,
    hover_color: u32,
    is_hovered: bool,
    is_dragging: bool,
    drag_offset: PhysicalPosition<f64>,
}

impl Button {
    pub fn new (id: &str, pos_loc: Rect) -> Self {

        let default_color: u32 = rgba_be(100, 212, 120, 255);
        let default_hover_color: u32 = rgba_be(63, 162, 144, 255);

        Button {
            id: id.to_string(),
            pos_loc,
            color: default_color,
            hover_color: default_hover_color,
            is_hovered: false,
            is_dragging: false,
            drag_offset: PhysicalPosition::new(0.0, 0.0),
        }
    }

    fn pos_inside(&self, mouse_pos: &PhysicalPosition<f64>) -> bool {
        let mouse_x = mouse_pos.x as u32;
        let mouse_y = mouse_pos.y as u32;

        let x_start = self.pos_loc.x;
        let y_start = self.pos_loc.y;
        let x_end = x_start + self.pos_loc.width.get();
        let y_end = y_start + self.pos_loc.height.get();

        mouse_x >= x_start && mouse_x < x_end && mouse_y >= y_start && mouse_y < y_end
    }
}

impl BufWidget for Button {
    fn update(&mut self, event: UIEvent) {
        match event {
            UIEvent::CursorMoved { position } => {
                self.is_hovered = self.pos_inside(position);
                if self.is_dragging {
                    let new_x = position.x - self.drag_offset.x;
                    let new_y = position.y - self.drag_offset.y;
                    self.set_pos(new_x as u32, new_y as u32);
                }
            }
            UIEvent::MouseInput { state, position } => {
                match state {
                    ElementState::Pressed => {
                        if self.pos_inside(position) {
                            self.is_dragging = true;
                            self.drag_offset.x = position.x - self.pos_loc.x as f64;
                            self.drag_offset.y = position.y - self.pos_loc.y as f64;
                        }
                    }
                    ElementState::Released => {
                        self.is_dragging = false;
                    }
                }
            }
        }
    }

    fn render(&self, buffer: &mut [u32], buffer_width: u32, buffer_height: u32) {
        let color = if self.is_hovered { self.hover_color } else { self.color };

        // Find the intersection of the button and buffer rectangles.
        let x_start = self.pos_loc.x;
        let y_start = self.pos_loc.y;
        let x_end = (self.pos_loc.x + self.pos_loc.width.get()).min(buffer_width);
        let y_end = (self.pos_loc.y + self.pos_loc.height.get()).min(buffer_height);

        // Iterate over the visible part of the button.
        for y in y_start..y_end {
            for x in x_start..x_end {
                let index = (y * buffer_width + x) as usize;
                buffer[index] = color;
            }
        }
    }

    fn set_pos(&mut self, x: u32, y: u32) {
        self.pos_loc.x = x;
        self.pos_loc.y = y;
    }
}

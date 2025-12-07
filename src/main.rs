use log::info;
use softbuffer::{Context, Rect, Surface};
use std::error::Error;
use std::num::NonZeroU32;
use winit::{
    application::ApplicationHandler,
    dpi::PhysicalPosition,
    event::{ElementState, KeyEvent, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{Key, NamedKey},
    window::{Window, WindowAttributes, WindowId},
};
mod ui;
use ui::{BufWidget, Button, Message, UIEvent};

/// Main application state that handles window events and rendering
struct App {
    window: Option<Window>,
    mouse_pos: PhysicalPosition<f64>,
    ui_widgets: Vec<Box<dyn BufWidget>>,
}

impl Default for App {
    fn default() -> Self {
        let mut widgets: Vec<Box<dyn BufWidget>> = Vec::new();
        let button1 = Button::new(
            "my_button",
            Rect {
                x: 50,
                y: 50,
                width: NonZeroU32::new(100).unwrap(),
                height: NonZeroU32::new(40).unwrap(),
            },
        );
        widgets.push(Box::new(button1));

        Self {
            window: None,
            mouse_pos: PhysicalPosition::new(0.0, 0.0),
            ui_widgets: widgets,
        }
    }
}

impl App {
    fn render_ui(&self, window: &Window) -> Result<(), Box<dyn Error>> {
        let context = Context::new(window)?;
        let mut surface = Surface::new(&context, window)?;

        let size = window.inner_size();
        let (width, height) = (size.width, size.height);

        if width == 0 || height == 0 {
            return Ok(());
        }

        surface.resize(width.try_into()?, height.try_into()?)?;

        let mut buffer = surface.buffer_mut()?;
        // Clear buffer with a background color
        buffer.fill(0); // Black background

        // Render all widgets
        for widget in &self.ui_widgets {
            widget.render(&mut buffer, width, height);
        }

        buffer.present()?;
        Ok(())
    }

    /// Handles escape key and close button events
    fn handle_close_event(&self, event_loop: &ActiveEventLoop) {
        info!("The close button was pressed or escape was hit; stopping");
        event_loop.exit();
    }

    /// Updates the window title with current mouse position
    fn update_window_title(&self) {
        if let Some(window) = &self.window {
            window.set_title(&format!("Winit Demo - Mouse at: {:?}", self.mouse_pos));
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let window_attributes = WindowAttributes::default().with_title("Winit Demo");

        self.window = Some(
            event_loop
                .create_window(window_attributes)
                .expect("Failed to create window"),
        );
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            // Handle keyboard events
            WindowEvent::KeyboardInput {
                event:
                    KeyEvent {
                        logical_key: Key::Named(NamedKey::Escape),
                        ..
                    },
                ..
            }
            | WindowEvent::CloseRequested => {
                self.handle_close_event(event_loop);
            }

            // Track mouse movement
            WindowEvent::CursorMoved { position, .. } => {
                self.mouse_pos = position;
                let event = UIEvent::CursorMoved { position: &position };
                for widget in &mut self.ui_widgets {
                    widget.update(event);
                }
            }

            // Log mouse button presses
            WindowEvent::MouseInput { state, button, .. } => {
                info!("Mouse button event: {button:?}, state: {state:?}");
                let event = UIEvent::MouseInput { state, position: &self.mouse_pos };
                for widget in &mut self.ui_widgets {
                    widget.update(event);
                }
            }

            // Handle redraw requests
            WindowEvent::RedrawRequested => {
                if let Some(window) = &self.window {
                    if let Err(e) = self.render_ui(window) {
                        log::error!("Failed to render: {}", e);
                    }
                }
            }

            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        self.update_window_title();

        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    // Configure logging via RUST_LOG environment variable
    // Example: RUST_LOG=info cargo run
    env_logger::init();

    // Create and configure the event loop
    let event_loop = EventLoop::new()?;
    event_loop.set_control_flow(ControlFlow::Poll);

    info!("Starting event loop...");

    // Run the application
    let mut app = App::default();
    event_loop.run_app(&mut app)?;

    Ok(())
}

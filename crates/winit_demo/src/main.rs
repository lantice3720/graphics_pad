mod wgpu_context;

use std::sync::Arc;
use tracing::{error, Level};
use tracing_subscriber::FmtSubscriber;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Window, WindowId};
use crate::wgpu_context::WgpuContext;

#[derive(Default)]
struct App<'window> {
    window: Option<Arc<Window>>,
    context: Option<WgpuContext<'window>>,
}

impl<'window> ApplicationHandler for App<'window> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_none() {
            let win_attr = Window::default_attributes().with_title("wgpu winit example");
            let window = Arc::new(
                event_loop
                    .create_window(win_attr)
                    .expect("create window err."),
            );
            self.window = Some(window.clone());
            let context = WgpuContext::new(window.clone());
            self.context = Some(context);
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            },
            WindowEvent::Resized(new_size) => {
                if let (Some(context), Some(window)) =
                    (self.context.as_mut(), self.window.as_ref())
                {
                    context.resize((new_size.width, new_size.height));
                    window.request_redraw();
                }
            },
            WindowEvent::RedrawRequested => {
                if let Some(context) = self.context.as_mut() {
                    context.draw();
                }
            }
            _ => (),
        }
    }
}

fn main() {
    dotenv::dotenv().ok();
    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::TRACE)
        .finish();

    tracing::subscriber::set_global_default(subscriber).expect("setting default subscriber failed");

    let event_loop = EventLoop::new().unwrap();

    event_loop.set_control_flow(ControlFlow::Wait);

    let mut app = App::default();
    if let Err(err) = event_loop.run_app(&mut app) {
        error!("error running application: {err}");
    }
}
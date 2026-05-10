use std::sync::Arc;

use hail_render::Renderer;
use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::ActiveEventLoop,
    window::{Window, WindowAttributes},
};

pub struct Engine {
    renderer: Renderer,
    window: Arc<Window>,
}

pub struct App {
    engine: Option<Engine>,
    title: String,
}

impl Engine {
    pub async fn new(event_loop: &ActiveEventLoop, title: &str) -> Self {
        let window = Arc::new(
            event_loop
                .create_window(WindowAttributes::default().with_title(title))
                .unwrap(),
        );

        let renderer = Renderer::new(window.clone()).await;
        Self { renderer, window }
    }
}

impl App {
    pub fn new(title: String) -> Self {
        Self {
            engine: None,
            title,
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.engine.is_none() {
            let engine = pollster::block_on(Engine::new(event_loop, &self.title));
            self.engine = Some(engine);
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: winit::window::WindowId,
        event: winit::event::WindowEvent,
    ) {
        let engine = match self.engine.as_mut() {
            Some(engine) => engine,
            None => return,
        };

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(new_size) => engine.renderer.resize(new_size),
            WindowEvent::RedrawRequested => {
                engine.renderer.render();
                engine.window.request_redraw();
            }
            _ => (),
        }
    }
}

use hail_core::App;
use winit::event_loop::EventLoop;

fn main() {
    let event_loop = EventLoop::new().unwrap();
    let mut app = App::new("Hail Engine Test".to_string());
    event_loop
        .run_app(&mut app)
        .expect("Failed to run event loop");
}

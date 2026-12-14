use crate::error::EngineResult;

use super::Window;


pub trait WindowHandler {
    fn on_init(&mut self, _window: &mut Window) -> EngineResult<()> {
        Ok(())
    }

    
    fn on_render(&mut self, window: &mut Window, delta_time: f32) -> EngineResult<()>;


    fn on_destroy(&mut self, _window: &mut Window) {}
}


impl<F> WindowHandler for F where F: FnMut(&mut Window, f32) {
    fn on_render(&mut self, window: &mut Window, delta_time: f32) -> EngineResult<()> {
        self(window, delta_time);

        Ok(())
    }
}
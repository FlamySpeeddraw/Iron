use engine::{
    CursorMode, Engine, EngineResult, Key, MouseButton, Window, WindowConfig, WindowHandler,
};

#[derive(Default)]
struct InputWindow;

impl WindowHandler for InputWindow {
    fn on_render(&mut self, window: &mut Window, _delta_time: f32) -> EngineResult<()> {
        let input = window.input();

        if input.is_key_pressed(Key::Space) {
            println!("Space pressed");
        }

        if input.is_key_released(Key::Space) {
            println!("Space released");
        }

        if input.is_mouse_button_pressed(MouseButton::Left) {
            println!("Left mouse button pressed");
        }

        if input.is_mouse_button_released(MouseButton::Left) {
            println!("Left mouse button released");
        }

        if input.is_mouse_button_pressed(MouseButton::Right) {
            println!("Mouse position: {}", input.mouse_position(),);
        }

        let mouse_delta = input.mouse_delta();

        if mouse_delta.length_squared() > 0.0 {
            println!("Mouse delta: {}", mouse_delta);
        }

        let scroll_delta = input.scroll_delta();

        if scroll_delta.length_squared() > 0.0 {
            println!("Scroll delta: {}", scroll_delta);
        }

        let escape = input.is_key_pressed(Key::Escape);
        let capture = input.is_key_pressed(Key::F1);
        let hide = input.is_key_pressed(Key::F2);
        let normal = input.is_key_pressed(Key::F3);
        let space_down = input.is_key_down(Key::Space);

        if escape {
            window.close();
            return Ok(());
        }

        if capture {
            window.set_cursor_mode(CursorMode::Disabled);
        }

        if hide {
            window.set_cursor_mode(CursorMode::Hidden);
        }

        if normal {
            window.set_cursor_mode(CursorMode::Normal);
        }

        let color = if space_down {
            [0.1, 0.5, 0.2, 1.0]
        } else {
            [0.08, 0.08, 0.1, 1.0]
        };

        window.set_clear_color(color[0], color[1], color[2], color[3]);

        Ok(())
    }
}

fn main() -> EngineResult<()> {
    let mut engine = Engine::new()?;

    engine.create_window(
        WindowConfig {
            title: "Iron Engine - Input".into(),
            clear_color: [0.08, 0.08, 0.1, 1.0],
            ..Default::default()
        },
        InputWindow::default(),
    )?;
    engine.run(|_dt| {})?;

    Ok(())
}

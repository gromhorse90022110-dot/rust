use macroquad::prelude::*;

#[macroquad::main("My Rust App")]
async fn main() {
    let font_result = load_ttf_font_from_bytes(include_bytes!("../assets/font.ttf"));
    let mut x = screen_width() / 2.0;
    let mut y = screen_height() / 2.0;

    loop {
        clear_background(Color::from_rgba(25, 28, 36, 255));

        if is_mouse_button_down(MouseButton::Left) {
            let (mx, my) = mouse_position();
            x = mx;
            y = my;
        }

        draw_circle(x, y, 90.0, GOLD);

        match &font_result {
            Ok(font) => {
                draw_text_ex(
                    "Привет с Honor Pad 10!",
                    60.0,
                    110.0,
                    TextParams {
                        font: Some(font),
                        font_size: 64,
                        color: WHITE,
                        ..Default::default()
                    },
                );
                draw_text_ex(
                    "Нажми в любое место экрана",
                    60.0,
                    180.0,
                    TextParams {
                        font: Some(font),
                        font_size: 42,
                        color: LIGHTGRAY,
                        ..Default::default()
                    },
                );
            }
            Err(_) => {
                draw_text("Shrift ne podoshel (nuzhen drugoi .ttf)", 40.0, 100.0, 36.0, RED);
            }
        }

        next_frame().await
    }
}

use macroquad::prelude::*;

#[macroquad::main("My Rust App")]
async fn main() {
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
        draw_text("Honor Pad 10: Rust Rabotaet!", 60.0, 110.0, 52.0, WHITE);
        draw_text("Nazhmi v lyuboe mesto ekrana", 60.0, 175.0, 36.0, LIGHTGRAY);

        next_frame().await
    }
}

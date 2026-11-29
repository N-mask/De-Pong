use macroquad::prelude::*;

const paddle_speed: f32 = 2.;
const ball_speed: f32 = 3.;
#[macroquad::main("Pong")]
async fn main() {
    let mut up = false;
    let mut down = false;
    let mut pause = false;
    let mut recent: bool = false;
    // pos.1 is constant
    let mut paddle: (f32, f32) = (2., 10.);
    let mut ball: (f32, f32) = (0., 0.);
    hide_mouse();
    loop {
        //Check key stats
        if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
            up = true;
            recent = true;
        }
        if is_key_released(KeyCode::W) || is_key_released(KeyCode::Up) {
            up = false;
        }
        if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
            down = true;
            recent = false;
        }
        if is_key_released(KeyCode::S) || is_key_released(KeyCode::Down) {
            down = false;
        }

        //Drawing paddle and ball
        draw_paddle(paddle.0, paddle.1);
        draw_ball(ball.0, ball.1);

        //Movements
        //Move paddle
        if up {
            paddle.0 += paddle_speed;
        }
        if down {
            paddle.0 -= paddle_speed;
        }
        //Move ball
        /*
        Ball speeds *= -1 for every bounce
        The y speed is added from the paddle absolutely (mod)
        for direction, we capture the most recently set flag by the paddle, hence the recent flag
        Recent default = 0(down) , 1 (up)
        */
        ball.0 -= ball_speed;
        ball.1 += ball_speed / 2.;

        //Collision - bounds check
        
    }
}

//Hide the cursor and grab it

fn hide_mouse() {
    show_mouse(false);
    set_cursor_grab(true);
}

// Draw the Paddle at given co-ords
//Using f32 as f16 is unstable
fn draw_paddle(x: f32, y: f32) {
    draw_rectangle(x, y, 100., 10., GREEN);
}
//Draw the ball at given co-ords

fn draw_ball(x: f32, y: f32) {
    draw_circle(x, y, 3., WHITE);
}

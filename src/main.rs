
use std::{thread::park_timeout, time::Duration};

use macroquad::prelude::*;

const PADDLE_SPEED: f32 = 5.;
const BALL_SPEED: f32 = 7.;
const PADDLE_WIDTH: f32 = 140.;
const PADDLE_HEIGHT: f32 = 20.;
const BALL_RADIUS: f32 = 10.;
const SPEED_INCREMENT_FACTOR:i8 = 3;
#[macroquad::main("Pong")]
async fn main() {
    let mut left = false;
    let mut right = false;
    let mut direction_x: i8 = 1;
    let mut direction_y: i8 = 1;
    // This boolean is used in modified movement of the ball, true = left and false = right
    let mut recent: bool = false;
    let mut points: i16 = 0;
    let mut speed_inc:i16 = 0;
    // pos.1 is constant
    let mut paddle: (f32, f32) = (PADDLE_WIDTH, PADDLE_HEIGHT);
    let mut ball: (f32, f32) = (screen_width() / 2., screen_height() / 2.);
    hide_mouse();
    set_fullscreen(true);
    loop {
        //Check key stats
        if is_key_pressed(KeyCode::Q) || is_key_pressed(KeyCode::Escape) {
            break;
        }

        if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
            left = true;
            recent = true;
        }
        if is_key_released(KeyCode::A) || is_key_released(KeyCode::Left) {
            left = false;
        }
        if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
            right = true;
            recent = false;
        }
        if is_key_released(KeyCode::D) || is_key_released(KeyCode::Right) {
            right = false;
        }
        if mouse_delta_position().x > 0.{
            recent = true;
        }
        if mouse_delta_position().x < 0.{
            recent = false;
        }
        //reset camera
        set_default_camera();
        //Drawing paddle and ball
        draw_paddle(paddle.0, paddle.1);
        draw_ball(ball.0, ball.1,points+1);

        //Movements

        //Move with mouse
        if mouse_delta_position().x != 0. {
            paddle.0 = mouse_position().0;
        }
        //Move with keys
        if left {
            move_paddle_left(&mut paddle);
        }
        if right {
            move_paddle_right(&mut paddle);
        }

        //Collision - bounds check first before moving
        if ball.0 <= 0. || ball.0 >= screen_width() - 3. * BALL_RADIUS {
            direction_x *= -1;
        }
        if ball.1 >= screen_height() - 6. {
            direction_y = -1;
        }
        //Check for paddle here
        if ball.1 <= 3. * PADDLE_HEIGHT {
            //Bounce back if within bounds
            if !check_bounds(ball.0, paddle.0) {
                ball.0 += if recent { -1. } else { 1. } * PADDLE_SPEED;
                direction_y = 1;
                points += 1;
                speed_inc += SPEED_INCREMENT_FACTOR as i16;
            } else {
                println!("Game over ! ");
                points = 0;
                ball.0 += if recent { -1. } else { 1. } * PADDLE_SPEED;
                direction_y = 1;
                speed_inc = 0;
            }
            // Game over
        }
        if is_key_pressed(KeyCode::Space) {
            park_timeout(Duration::from_secs(3));
        }
        if is_key_pressed(KeyCode::C){
        }
        //Wait for next frame - fetch
            next_frame().await;
        
        //Move ball
        /*
        Ball speeds *= -1 for every bounce
        The y speed is added from the paddle absolutely (mod)
        for direction, we capture the most recently set flag by the paddle, hence the recent flag
        Recent default = 0(down) , 1 (up)
        */

        ball.0 -= direction_x as f32 * (BALL_SPEED + speed_inc as f32);
        ball.1 += direction_y as f32 * (BALL_SPEED + speed_inc as f32) / 3.;
        draw_text(
            format!("Points: {points:3} "),
            screen_width() / 2. - 20.,
            18.,
            20.,
            BLUE,
        );

        // draw_fps();
    }
}

//Hide the cursor and grab it

fn hide_mouse() {
    show_mouse(false);
    // set_cursor_grab(true);
}

// Draw the Paddle at given co-ords
//Using f32 as f16 is unstable
fn draw_paddle(x: f32, y: f32) {
    draw_rectangle(x, y, PADDLE_WIDTH, PADDLE_HEIGHT, GREEN);
}
//Draw the ball at given co-ords

fn draw_ball(x: f32, y: f32,points : i16) {
    draw_circle(x, y, BALL_RADIUS, WHITE);
    draw_poly(x, y, points as u8, BALL_RADIUS, 0., RED);
}

fn check_bounds(ball_x: f32, paddle_x: f32) -> bool {
    ball_x < paddle_x || ball_x >= paddle_x + PADDLE_WIDTH
}
fn move_paddle_left(pos: &mut (f32, f32)) {
    pos.0 = (pos.0 - PADDLE_SPEED).clamp(0., screen_height() - PADDLE_WIDTH);
}

fn move_paddle_right(pos: &mut (f32, f32)) {
    pos.0 = (pos.0 + PADDLE_SPEED).clamp(0., screen_height() - PADDLE_WIDTH);
}

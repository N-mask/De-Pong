use macroquad::{
    input::KeyCode::{P, Q},
    prelude::*,
};
use std::{thread::sleep, time::Duration};

use crate::subtitle::Subtitle;
mod subtitle;
//Constants - source only editable
const BALL_SPEED: f32 = 7.;
const PADDLE_WIDTH: f32 = 140.;
const PADDLE_HEIGHT: f32 = 20.;
const BALL_RADIUS: f32 = 10.;
const SPEED_INCREMENT_FACTOR: f32 = 2.;

// The game_state struct: The holy grail of all settings and features and data
struct GameState {
    pause: bool,
    set: GameSettings,
    data: GameData,
    var: GameCritData,
}

//game settings sub-struct
struct GameSettings {
    //TODO : Add settings
    font_size: f32,
    _window_scale: u8,
}

// game data
struct GameData {
    points: i32,
    speed_increment: f32,
    lost_count: i8,
}
//Critical low-level data
struct GameCritData {
    //x modifier for ball : true = 1 (right)
    dir_x: bool,
    // y modifier for ball : true = 1 (down)
    dir_y: bool,
    paddle_position: (f32, f32),
    ball_position: (f32, f32),
    speak: Subtitle,
}
//Implementations of all structs one-by-one in reverse order

impl GameCritData {
    fn new() -> Self {
        //Random ball position
        let r = rand::rand().clamp(0, screen_height() as u32 / 10);
        println!("{r}");
        Self {
            dir_x: (false),
            dir_y: (false),
            paddle_position: (PADDLE_WIDTH, PADDLE_HEIGHT * 1.5),
            ball_position: (screen_width() / 2., screen_height() / 2.),
            speak: Subtitle::new((screen_width() / 2., screen_height() - 30.), YELLOW, 30.),
        }
    }
}

impl GameData {
    fn new() -> Self {
        Self {
            points: 0,
            speed_increment: 0.,
            lost_count: 0,
        }
    }
}
impl GameSettings {
    fn new() -> Self {
        Self {
            font_size: 0.,
            _window_scale: 1,
        }
    }
}

impl GameState {
    fn new() -> Self {
        Self {
            pause: false,
            set: GameSettings::new(),
            data: GameData::new(),
            var: GameCritData::new(),
        }
    }
}

#[macroquad::main("Pong")]
async fn main() {
    //Define the game state here

    // This boolean is used in modified movement of the game_state.var.ball_position, true = left and false = right
    // let mut recent: bool = false;
    // let mut points: i16 = 0;
    // let mut speed_inc: i16 = 0;

    // Declare game_state
    let mut game_state: GameState = GameState::new();
    game_state.set.font_size = game_state.var.paddle_position.1;
    hide_mouse();
    set_fullscreen(true);

    loop {
        clear_background(BLACK);
        //Drawing paddle and ball
        draw_paddle(
            game_state.var.paddle_position.0,
            game_state.var.paddle_position.1,
        );
        draw_ball(&game_state);
        //Keyboard shortcuts to quit: ESC or Q
        if is_key_pressed(Q) || is_key_pressed(KeyCode::Escape) {
            break;
        }

        // Don't do movements if paused

        if !game_state.pause {
            //Move with mouse
            if mouse_delta_position().x != 0. {
                game_state.var.paddle_position.0 = mouse_position().0;
            }

            //Collision - bounds check first before moving

            ball_collision_check(&mut game_state);

            //Check for paddle collision here

            if game_state.var.ball_position.1
                <= BALL_RADIUS + game_state.var.paddle_position.1 + PADDLE_HEIGHT
            {
                //Bounce back if within bounds

                if !check_bounds(
                    game_state.var.ball_position.0,
                    game_state.var.paddle_position.0,
                ) {
                    bounce_from_paddle(&mut game_state);
                } else {
                    // Game over
                    game_state.data.lost_count += 1;
                    println!("Game over ! ");
                    game_over(&mut game_state);
                    continue;
                }
            }

            //

            // The subtitles render here

            match game_state.data.lost_count {
                1 => {
                    if game_state.var.speak._completed {
                        game_state.var.speak.text = "".to_string();
                    } else {
                        game_state
                            .var
                            .speak
                            .draw(&format!("Lost at {} points ... ", game_state.data.points));
                    }
                }
                _ => (),
            }

            //clear the message if its done

            //Move ball - bounce/collider logic

            move_ball(&mut game_state);
            draw_info_text(
                &format!("Points: {}", game_state.data.points),
                &mut game_state,
            );

            // check for pause key - space or p
            if is_key_pressed(KeyCode::Space) || is_key_pressed(P) {
                game_state.pause = true;
                show_mouse(true);
            }
            sleep(Duration::from_secs_f64(1. / 60.));

            next_frame().await;
            continue;
        } else {
            if is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::P) {
                game_state.pause = false;
                show_mouse(false);
            }
            sleep(Duration::from_millis(100));
            draw_info_text("Paused", &mut game_state);
        }
        next_frame().await;
    }
}

fn move_ball(state: &mut GameState) {
    state.var.ball_position.0 -= { if state.var.dir_x { 1 } else { -1 } } as f32
        * (BALL_SPEED + state.data.speed_increment as f32);
    state.var.ball_position.1 += { if state.var.dir_y { 1 } else { -1 } } as f32
        * (BALL_SPEED + state.data.speed_increment as f32)
        / 3.;
}

fn ball_collision_check(state: &mut GameState) {
    if state.var.ball_position.0 <= BALL_RADIUS
        || state.var.ball_position.0 >= screen_width() - BALL_RADIUS
    {
        state.var.dir_x = !state.var.dir_x;
    }
    if state.var.ball_position.1 >= screen_height() - BALL_RADIUS {
        state.var.dir_y = !state.var.dir_y;
    }
}

//Hide the cursor and grab it

fn hide_mouse() {
    show_mouse(false);
    // set_cursor_grab(true);
}

// Draw the Paddle at given co-ords

fn draw_paddle(x: f32, y: f32) {
    draw_rectangle(x, y, PADDLE_WIDTH, PADDLE_HEIGHT, GREEN);
}

//Draw the ball at given co-ords

fn draw_ball(data: &GameState) {
    draw_circle(
        data.var.ball_position.0,
        data.var.ball_position.1,
        BALL_RADIUS,
        YELLOW,
    );
    draw_poly(
        data.var.ball_position.0,
        data.var.ball_position.1,
        data.data.points as u8,
        BALL_RADIUS,
        0.,
        BLACK,
    );
}

fn check_bounds(ball_x: f32, paddle_x: f32) -> bool {
    ball_x < paddle_x - BALL_RADIUS || ball_x >= paddle_x + PADDLE_WIDTH + BALL_RADIUS
}

fn bounce_from_paddle(data: &mut GameState) {
    data.var.dir_y = true;
    data.data.points += 1;
    data.data.speed_increment += SPEED_INCREMENT_FACTOR;
}

fn game_over(data: &mut GameState) {
    //reset ball
    data.data.points = 0;
    data.data.speed_increment = 0.;
    data.var.ball_position = (screen_width() / 2., screen_height() / 2.);
}

fn draw_info_text(text: &str, game_state: &mut GameState) {
    draw_text(
        text,
        screen_width() / 2. + game_state.set.font_size - PADDLE_HEIGHT,
        game_state.set.font_size,
        game_state.set.font_size,
        BLUE,
    );
}

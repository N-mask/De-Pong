use macroquad::{color::Color, text::draw_text, time::get_frame_time};
const ANIMATION_SPEED: f32 = 0.04;
pub struct Subtitle {
    pub text: String,     // original text to be drawn
    pub timer: f32,       //frame time comparator for speed
    pub _completed: bool, //Use for GC later
    pub counter: usize,   // slice size
    pub pos: (f32, f32),  // position
    pub color: Color,     // Color of text
    pub font_size: f32,   // font size
}

impl Subtitle {
    pub fn new(pos: (f32, f32), color: Color, font_size: f32) -> Self {
        Subtitle {
            text: "".to_string(),
            timer: 0.0,
            counter: 0,
            _completed: false,
            pos: pos,
            color: color,
            font_size: font_size,
        }
    }
    pub fn draw(&mut self, text: &str) {
        self.text = text.to_string() + "       "; //added spaces for delay in cutting off
        self.timer += get_frame_time();
        if self.counter < self.text.chars().count() {
            if self.timer >= ANIMATION_SPEED {
                self.timer = 0.;
                self.counter += 1;
            }
        } else {
            self._completed = true;
        }
        let slice: &str = &self.text[0..self.counter];
        draw_text(slice, self.pos.0, self.pos.1, self.font_size, self.color);
    }
}

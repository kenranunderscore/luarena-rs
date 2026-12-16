use std::collections::HashMap;

use raylib::prelude::*;

use crate::game::{AttackId, GameEvent};
use crate::math_utils::Point;
use crate::{character, math_utils, settings::*};

const VISION_COLOR: Color = Color {
    r: 150,
    g: 150,
    b: 250,
    a: 50,
};

const TEXT_COLOR: Color = Color {
    r: 200,
    g: 200,
    b: 200,
    a: 255,
};

struct CharacterData {
    color: Color,
    display_name: String,
    x: f32,
    y: f32,
    heading: f32,
    head_heading: f32,
    arms_heading: f32,
}

impl CharacterData {
    fn new(meta: &character::Meta, p: &Point) -> Self {
        Self {
            color: to_raylib_color(&meta.color),
            display_name: format!("{}", meta.display_name()),
            x: p.x,
            y: p.y,
            heading: 0.0,
            head_heading: 0.0,
            arms_heading: 0.0,
        }
    }
}

#[derive(Default)]
struct GameData {
    characters: HashMap<character::Meta, CharacterData>,
    attacks: HashMap<AttackId, Point>,
}

impl GameData {
    fn new() -> Self {
        Self::default()
    }

    fn character(&mut self, meta: &character::Meta) -> &mut CharacterData {
        self.characters.get_mut(meta).unwrap()
    }
}

fn draw_line_in_direction(
    d: &mut RaylibDrawHandle,
    x: i32,
    y: i32,
    angle: f32,
    length: f32,
    color: &raylib::color::Color,
) {
    let dx = angle.sin() * length;
    let dy = angle.cos() * length;
    d.draw_line(x, y, x + dx.round() as i32, y - dy.round() as i32, color);
}

fn draw_character_vision(d: &mut RaylibDrawHandle, x: i32, y: i32, heading: f32) {
    let vision_delta = ANGLE_OF_VISION / 2.0;
    let side_len = (WIDTH + HEIGHT) as f32; // don't know whether this is smart or dumb...
    let origin = Vector2::new(x as f32, y as f32);
    let left_angle = math_utils::normalize_absolute_angle(heading - vision_delta);
    let left = math_utils::line_endpoint(origin.x, origin.y, side_len, left_angle);
    let right_angle = math_utils::normalize_absolute_angle(heading + vision_delta);
    let right = math_utils::line_endpoint(origin.x, origin.y, side_len, right_angle);
    d.draw_triangle(
        Vector2::new(left.x, left.y),
        origin,
        Vector2::new(right.x, right.y),
        VISION_COLOR,
    );
}

fn draw_character_arms(d: &mut RaylibDrawHandle, x: i32, y: i32, heading: f32) {
    draw_line_in_direction(
        d,
        x,
        y,
        heading,
        1.5 * CHARACTER_RADIUS as f32,
        &Color::YELLOW,
    );
}

fn draw_heading(d: &mut RaylibDrawHandle, x: i32, y: i32, heading: f32, color: &Color) {
    draw_line_in_direction(d, x, y, heading, 1.6 * CHARACTER_RADIUS as f32, color);
    draw_line_in_direction(
        d,
        x,
        y,
        heading + PI as f32,
        1.2 * CHARACTER_RADIUS as f32,
        color,
    );
    draw_line_in_direction(
        d,
        x,
        y,
        heading + PI as f32 / 2.0,
        1.2 * CHARACTER_RADIUS as f32,
        color,
    );
    draw_line_in_direction(
        d,
        x,
        y,
        heading - PI as f32 / 2.0,
        1.2 * CHARACTER_RADIUS as f32,
        color,
    );
}

fn to_raylib_color(color: &crate::color::Color) -> Color {
    Color {
        r: color.red,
        g: color.green,
        b: color.blue,
        a: 255,
    }
}

fn draw_character_name<'a>(d: &mut RaylibDrawHandle, name: &str, x: i32, y: i32, font_size: i32) {
    let w = d.measure_text(name, font_size);
    d.draw_text(
        name,
        x - w / 2,
        y + CHARACTER_RADIUS as i32 + font_size,
        font_size,
        TEXT_COLOR,
    );
}

fn draw_character_body<'a>(d: &mut RaylibDrawHandle, x: i32, y: i32, color: &Color) {
    d.draw_circle(x, y, CHARACTER_RADIUS as f32, color);
}

fn draw_character(d: &mut RaylibDrawHandle, character: &CharacterData) {
    let x = character.x.round() as i32;
    let y = character.y.round() as i32;
    draw_character_vision(d, x, y, character.heading + character.head_heading);
    draw_character_arms(d, x, y, character.heading + character.arms_heading);
    draw_heading(d, x, y, character.heading, &character.color);
    draw_character_body(d, x, y, &character.color);
    draw_character_name(d, &character.display_name, x, y, 18);
}

fn draw_attack(d: &mut RaylibDrawHandle, attack: &Point) {
    let attack_color = Color::GOLDENROD;
    d.draw_circle(
        attack.x.round() as i32,
        attack.y.round() as i32,
        ATTACK_RADIUS,
        attack_color,
    );
}

pub struct GameRenderer {
    state: GameData,
}

impl GameRenderer {
    pub fn new() -> Self {
        Self {
            state: GameData::new(),
        }
    }

    pub fn process_event(&mut self, event: GameEvent) {
        match event {
            GameEvent::Tick(_) => {}
            GameEvent::RoundStarted(_, characters) => {
                self.state = GameData::default();
                for (meta, pos) in characters.iter() {
                    self.state
                        .characters
                        .insert(meta.clone(), CharacterData::new(&meta, &pos));
                }
            }
            GameEvent::RoundEnded(_) => {}
            GameEvent::CharacterPositionUpdated(meta, delta) => {
                let character = self.state.character(&meta);
                character.x = character.x + delta.value.x;
                character.y = character.y + delta.value.y;
            }
            GameEvent::CharacterTurned(meta, delta) => {
                let character = self.state.character(&meta);
                character.heading = character.heading + delta;
            }
            GameEvent::CharacterHeadTurned(meta, delta) => {
                let character = self.state.character(&meta);
                character.head_heading = character.head_heading + delta;
            }
            GameEvent::CharacterArmsTurned(meta, delta) => {
                let character = self.state.character(&meta);
                character.arms_heading = character.arms_heading + delta;
            }
            GameEvent::Hit(id, _, _, _) => {
                self.state.attacks.remove(&id);
            }
            GameEvent::AttackAdvanced(id, pos) => {
                let attack_pos = self.state.attacks.get_mut(&id).unwrap();
                *attack_pos = pos;
            }
            GameEvent::AttackMissed(id) => {
                self.state.attacks.remove(&id);
            }
            GameEvent::AttackCreated(_, a) => {
                self.state.attacks.insert(a.id, a.pos);
            }
            GameEvent::CharacterDied(meta) => {
                self.state.characters.remove(&meta);
            }
        }
    }

    fn draw_characters(&self, d: &mut RaylibDrawHandle) {
        for character in self.state.characters.values() {
            draw_character(d, character);
        }
    }

    pub fn draw(&self, d: &mut RaylibDrawHandle) {
        d.clear_background(raylib::prelude::Color::BLACK);
        self.draw_characters(d);
        for pos in self.state.attacks.values() {
            draw_attack(d, pos);
        }
        d.draw_fps(5, 5);
    }
}

/// Sprite sheet: `FRAME_COUNT` frames of `FRAME_SIZE`x`FRAME_SIZE` side by
/// side. Row 0 is drawn as-is, row 1 (the cloak) is drawn underneath,
/// multiplied with the character's color. Generated by
/// `tools/gen_archer_sprite.py`.
const ARCHER_PNG: &[u8] = include_bytes!("../assets/sprites/archer.png");

const FRAME_SIZE: f32 = 16.0;
pub const FRAME_COUNT: usize = 10;
/// Pixel in a frame the sprite rotates around: the center of the body.
const PIVOT_X: f32 = 7.5;
const PIVOT_Y: f32 = 10.5;
const SCALE: f32 = 3.0;

pub const FRAME_IDLE: usize = 0;
const FRAME_NOCK: usize = 1;
const FRAME_FULL_DRAW: usize = 6;
const FRAME_RELEASE: usize = 7;

/// Ticks each release/recovery frame (7, 8, 9) is shown.
const RECOVERY_TICKS_PER_FRAME: u32 = 4;
/// Ticks each nock/draw frame (1..=6) is shown.
const DRAW_TICKS_PER_FRAME: u32 = 4;

/// Animation frame for an archer that shot `ticks_since_shot` ticks ago
/// (`None`: hasn't shot yet). Releases, recovers, draws again and then
/// holds at full draw until the next shot. With the default timings the
/// full draw is reached right around when the attack cooldown is over.
pub fn archer_frame(ticks_since_shot: Option<u32>) -> usize {
    let Some(t) = ticks_since_shot else {
        return FRAME_IDLE;
    };
    let recovery_frames = (FRAME_COUNT - FRAME_RELEASE) as u32;
    let recovery_ticks = recovery_frames * RECOVERY_TICKS_PER_FRAME;
    if t < recovery_ticks {
        return FRAME_RELEASE + (t / RECOVERY_TICKS_PER_FRAME) as usize;
    }
    let draw_frame = FRAME_NOCK + ((t - recovery_ticks) / DRAW_TICKS_PER_FRAME) as usize;
    draw_frame.min(FRAME_FULL_DRAW)
}

pub struct ArcherSprite {
    sheet: Texture2D,
}

impl ArcherSprite {
    pub fn load(rl: &mut RaylibHandle, thread: &RaylibThread) -> Result<Self, String> {
        let image = Image::load_image_from_mem(".png", ARCHER_PNG).map_err(|e| e.to_string())?;
        let sheet = rl
            .load_texture_from_image(thread, &image)
            .map_err(|e| e.to_string())?;
        // nearest-neighbor scaling, for crisp pixels
        sheet.set_texture_filter(thread, TextureFilter::TEXTURE_FILTER_POINT);
        Ok(Self { sheet })
    }

    /// Draws `frame` with its body centered on (`x`, `y`), facing
    /// `heading` (radians, clockwise, 0 = up).
    pub fn draw(
        &self,
        d: &mut RaylibDrawHandle,
        frame: usize,
        x: f32,
        y: f32,
        heading: f32,
        color: Color,
    ) {
        let src_x = (frame % FRAME_COUNT) as f32 * FRAME_SIZE;
        let dest = Rectangle::new(x, y, FRAME_SIZE * SCALE, FRAME_SIZE * SCALE);
        let origin = Vector2::new(PIVOT_X * SCALE, PIVOT_Y * SCALE);
        let rotation = heading.to_degrees();
        let tint_src = Rectangle::new(src_x, FRAME_SIZE, FRAME_SIZE, FRAME_SIZE);
        d.draw_texture_pro(&self.sheet, tint_src, dest, origin, rotation, color);
        let base_src = Rectangle::new(src_x, 0.0, FRAME_SIZE, FRAME_SIZE);
        d.draw_texture_pro(&self.sheet, base_src, dest, origin, rotation, Color::WHITE);
    }
}

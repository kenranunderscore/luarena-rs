use std::collections::HashMap;

use raylib::prelude::*;

use crate::game::{AttackId, GameEvent};
use crate::math_utils::Point;
use crate::{character, math_utils, settings::*};

const FRAME_COUNT: u8 = 3;
const FRAME_DURATION: u8 = 7;
const SPRITE_SIZE: f32 = 16.0;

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
    frame: u8,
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
            frame: 0,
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
    let left = math_utils::line_endpoint(origin.x, origin.y, side_len, heading - vision_delta);
    let right = math_utils::line_endpoint(origin.x, origin.y, side_len, heading + vision_delta);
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
    t: Texture2D,
}

impl GameRenderer {
    pub fn new(t: Texture2D) -> Self {
        Self {
            state: GameData::new(),
            t: t,
        }
    }

    pub fn process_event(&mut self, event: GameEvent) {
        match event {
            GameEvent::Tick(_) => {
                for (_, character) in self.state.characters.iter_mut() {
                    if character.frame > 0 {
                        // NOTE: depending on the kind of attack, we need to
                        // read/know its values here, so we don't animate for
                        // longer than there's time until the next attack starts
                        character.frame = (character.frame + 1) % (FRAME_DURATION * FRAME_COUNT);
                    }
                }
            }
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
            GameEvent::AttackCreated(owner, a) => {
                self.state.attacks.insert(a.id, a.pos);
                self.state.character(&owner).frame = 1;
            }
            GameEvent::CharacterDied(meta) => {
                self.state.characters.remove(&meta);
            }
        }
    }

    fn draw_character(&self, d: &mut RaylibDrawHandle, character: &CharacterData) {
        let x = character.x.round() as i32;
        let y = character.y.round() as i32;
        draw_character_vision(d, x, y, character.heading + character.head_heading);
        draw_character_arms(d, x, y, character.heading + character.arms_heading);
        draw_heading(d, x, y, character.heading, &character.color);
        draw_character_sprite(
            d,
            &self.t,
            character.frame,
            character.x,
            character.y,
            character.heading,
            character.color,
        );
        draw_character_name(d, &character.display_name, x, y, 18);
    }

    fn draw_characters(&self, d: &mut RaylibDrawHandle) {
        for character in self.state.characters.values() {
            self.draw_character(d, character);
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

pub fn load_sprite(rl: &mut RaylibHandle, rl_thread: &RaylibThread) -> Result<Texture2D, String> {
    let sheet = rl
        .load_texture(rl_thread, "assets/sprites/archer_sheet.png")
        .map_err(|e| e.to_string())?;
    sheet.set_texture_filter(rl_thread, TextureFilter::TEXTURE_FILTER_POINT);
    Ok(sheet)
}

fn draw_character_sprite(
    d: &mut RaylibDrawHandle,
    t: &Texture2D,
    frame: u8,
    x: f32,
    y: f32,
    heading: f32,
    _: Color,
) {
    let scale = CHARACTER_RADIUS / 8.0;
    let frame_index = frame / FRAME_DURATION;
    let src_x = frame_index as f32 * SPRITE_SIZE;
    let dest_rec = Rectangle::new(x, y, scale * SPRITE_SIZE, scale * SPRITE_SIZE);
    let origin = Vector2::new(scale * 7.5, scale * 10.5);
    let source_rec = Rectangle::new(src_x, 0.0, SPRITE_SIZE, SPRITE_SIZE);
    d.draw_texture_pro(
        t,
        source_rec,
        dest_rec,
        origin,
        heading.to_degrees(),
        Color::WHITE,
    );
}

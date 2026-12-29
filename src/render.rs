use std::collections::HashMap;

use raylib::prelude::*;

use crate::game::{AttackId, GameEvent};
use crate::math_utils::Point;
use crate::{character, math_utils, settings::*};

const FRAME_COUNT: u8 = 3;
const ARROW_FRAME_COUNT: u8 = 7;
const FRAME_DURATION: u8 = 7;
const SPRITE_SIZE: f32 = 16.0;
const SPRITE_SCALE: f32 = CHARACTER_RADIUS / 8.0;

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
    hp: f32,
    frame: u8,
}

struct AttackData {
    x: f32,
    y: f32,
    heading: f32,
    frame: u8,
}

impl CharacterData {
    fn new(meta: &character::Meta, p: &Point, heading: f32) -> Self {
        Self {
            color: to_raylib_color(&meta.color),
            display_name: format!("{}", meta.display_name()),
            x: p.x,
            y: p.y,
            heading: heading,
            head_heading: 0.0,
            arms_heading: 0.0,
            frame: 0,
            hp: INITIAL_HP,
        }
    }
}

#[derive(Default)]
struct GameData {
    characters: HashMap<character::Meta, CharacterData>,
    attacks: HashMap<AttackId, AttackData>,
}

impl GameData {
    fn new() -> Self {
        Self::default()
    }

    fn character(&mut self, meta: &character::Meta) -> &mut CharacterData {
        self.characters.get_mut(meta).unwrap()
    }

    fn attack(&mut self, id: &AttackId) -> &mut AttackData {
        self.attacks.get_mut(id).unwrap()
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

fn draw_character_name(d: &mut RaylibDrawHandle, name: &str, x: i32, y: i32, font_size: i32) {
    let w = d.measure_text(name, font_size);
    d.draw_text(
        name,
        x - w / 2,
        y + CHARACTER_RADIUS as i32 + font_size,
        font_size,
        TEXT_COLOR,
    );
}

fn draw_health_bar(d: &mut RaylibDrawHandle, character: &CharacterData) {
    const THICKNESS: f32 = 8.0;
    const BORDER_THICKNESS: f32 = 1.0;
    const HORIZONTAL_OVERFLOW: f32 = 5.0;
    let x = character.x - CHARACTER_RADIUS - HORIZONTAL_OVERFLOW;
    let y = character.y - CHARACTER_RADIUS - THICKNESS - 8.0;
    let width = 2.0 * CHARACTER_RADIUS + 2.0 * HORIZONTAL_OVERFLOW;
    d.draw_rectangle_lines_ex(
        Rectangle::new(x, y, width, THICKNESS),
        BORDER_THICKNESS,
        Color::GREEN,
    );
    let health_percent = character.hp / INITIAL_HP;
    let health_width = (width - 2.0 * BORDER_THICKNESS - 2.0) * health_percent;
    let health_color = if health_percent <= 0.3 {
        Color::RED
    } else if health_percent <= 0.75 {
        Color::ORANGE
    } else {
        Color::GREEN
    };
    d.draw_rectangle_rec(
        Rectangle::new(
            x + BORDER_THICKNESS + 1.0,
            y + BORDER_THICKNESS + 1.0,
            health_width,
            THICKNESS - 2.0 * BORDER_THICKNESS - 2.0,
        ),
        health_color,
    );
}

pub struct GameRenderer {
    state: GameData,
    archer_sheet: Texture2D,
    arrow_sheet: Texture2D,
}

impl GameRenderer {
    pub fn new(archer_sheet: Texture2D, arrow_sheet: Texture2D) -> Self {
        Self {
            state: GameData::new(),
            archer_sheet,
            arrow_sheet,
        }
    }

    pub fn process_event(&mut self, event: GameEvent) {
        match event {
            GameEvent::Tick(_) => {
                for character in self.state.characters.values_mut() {
                    if character.frame > 0 {
                        // NOTE: depending on the kind of attack, we need to
                        // read/know its values here, so we don't animate for
                        // longer than there's time until the next attack starts
                        character.frame = (character.frame + 1) % (FRAME_DURATION * FRAME_COUNT);
                    }
                }
                for attack in self.state.attacks.values_mut() {
                    if attack.frame > 0 {
                        attack.frame = (attack.frame + 1) % (FRAME_DURATION * ARROW_FRAME_COUNT);
                    }
                }
            }
            GameEvent::RoundStarted(_, characters) => {
                self.state = GameData::default();
                for (meta, init_state) in characters.iter() {
                    self.state.characters.insert(
                        meta.clone(),
                        CharacterData::new(&meta, &init_state.pos, init_state.heading),
                    );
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
            GameEvent::Hit(id, _, victim, _) => {
                self.state.attacks.remove(&id);
                self.state.character(&victim).hp -= ATTACK_DAMAGE;
            }
            GameEvent::AttackAdvanced(id, pos) => {
                let attack = self.state.attack(&id);
                attack.x = pos.x;
                attack.y = pos.y;
            }
            GameEvent::AttackMissed(id) => {
                self.state.attacks.remove(&id);
            }
            GameEvent::AttackCreated(owner, a) => {
                self.state.attacks.insert(
                    a.id,
                    AttackData {
                        x: a.pos.x,
                        y: a.pos.y,
                        heading: a.heading,
                        frame: 0,
                    },
                );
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
            &self.archer_sheet,
            character.frame,
            character.x,
            character.y,
            character.heading,
            character.color,
        );
        draw_character_name(d, &character.display_name, x, y, 18);
        draw_health_bar(d, &character);
    }

    fn draw_characters(&self, d: &mut RaylibDrawHandle) {
        for character in self.state.characters.values() {
            self.draw_character(d, character);
        }
    }

    fn draw_attack_sprite(&self, d: &mut RaylibDrawHandle, attack: &AttackData) {
        const ORIGIN: Vector2 = Vector2::new(SPRITE_SCALE * 7.5, SPRITE_SCALE * 10.5);
        let frame_index = attack.frame / FRAME_DURATION;
        let source_rec = Rectangle::new(
            frame_index as f32 * SPRITE_SIZE,
            0.0,
            SPRITE_SIZE,
            SPRITE_SIZE,
        );
        let dest_rec = Rectangle::new(
            attack.x,
            attack.y,
            SPRITE_SCALE * SPRITE_SIZE,
            SPRITE_SCALE * SPRITE_SIZE,
        );
        d.draw_texture_pro(
            &self.arrow_sheet,
            source_rec,
            dest_rec,
            ORIGIN,
            attack.heading.to_degrees(),
            Color::WHITE,
        );
    }

    pub fn draw(&self, d: &mut RaylibDrawHandle) {
        d.clear_background(raylib::prelude::Color::BLACK);
        self.draw_characters(d);
        for attack in self.state.attacks.values() {
            self.draw_attack_sprite(d, attack);
        }
        d.draw_fps(5, 5);
    }
}

pub fn load_sprite(
    rl: &mut RaylibHandle,
    rl_thread: &RaylibThread,
    filename: &str,
) -> Result<Texture2D, String> {
    let sheet = rl
        .load_texture(rl_thread, filename)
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
    const ORIGIN: Vector2 = Vector2::new(SPRITE_SCALE * 7.5, SPRITE_SCALE * 10.5);
    let frame_index = frame / FRAME_DURATION;
    let src_x = frame_index as f32 * SPRITE_SIZE;
    let dest_rec = Rectangle::new(x, y, SPRITE_SCALE * SPRITE_SIZE, SPRITE_SCALE * SPRITE_SIZE);
    let source_rec = Rectangle::new(src_x, 0.0, SPRITE_SIZE, SPRITE_SIZE);
    d.draw_texture_pro(
        t,
        source_rec,
        dest_rec,
        ORIGIN,
        heading.to_degrees(),
        Color::WHITE,
    );
}

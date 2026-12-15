use std::collections::HashMap;

use crate::character;
use crate::game::GameEvent;

#[derive(Clone, Debug, Default)]
pub struct RoundStats {
    pub shots: u32,
    pub hits: u32,
    pub damage_dealt: f32,
    pub won: bool,
}

#[derive(Clone, Debug, Default)]
pub struct GameStats {
    pub shots: u32,
    pub hits: u32,
    pub damage_dealt: f32,
    pub wins: u32,
}

pub struct Collector {
    characters: Vec<character::Meta>,
    rounds: Vec<HashMap<character::Meta, RoundStats>>,
}

impl Collector {
    pub fn new<'a>(characters: impl IntoIterator<Item = &'a character::Meta>) -> Self {
        Self {
            characters: characters.into_iter().cloned().collect(),
            rounds: vec![],
        }
    }

    pub fn game_stats(&self) -> HashMap<character::Meta, GameStats> {
        let mut m: HashMap<character::Meta, GameStats> =
            HashMap::with_capacity(self.characters.len());
        for character in self.characters.iter() {
            let mut stats = GameStats::default();
            for r in self.rounds.iter() {
                let round_stats = r.get(character).unwrap();
                stats.shots += round_stats.shots;
                stats.hits += round_stats.hits;
                stats.damage_dealt += round_stats.damage_dealt;
                if round_stats.won {
                    stats.wins += 1;
                }
            }
            m.insert(character.clone(), stats);
        }
        return m;
    }

    pub fn observe(&mut self, events: &[GameEvent]) {
        for event in events {
            match event {
                GameEvent::RoundStarted(_, characters) => {
                    self.rounds.push(
                        characters
                            .keys()
                            .map(|meta| (meta.clone(), RoundStats::default()))
                            .collect(),
                    );
                }
                GameEvent::AttackCreated(owner, _) => {
                    self.current_round(owner).shots += 1;
                }
                GameEvent::Hit(_, owner, _, _) => {
                    let stats = self.current_round(owner);
                    stats.hits += 1;
                    stats.damage_dealt += 100.0;
                }
                GameEvent::RoundEnded(Some(winner)) => {
                    self.current_round(winner).won = true;
                }
                _ => {}
            }
        }
    }

    fn current_round(&mut self, meta: &character::Meta) -> &mut RoundStats {
        self.rounds
            .last_mut()
            .expect("Stats vector unexpectedly empty")
            .get_mut(meta)
            .expect("Encountered missing round stats")
    }

    pub fn print(&self) {
        println!("  Stats:");
        for (i, round) in self.rounds.iter().enumerate() {
            println!("    Round {}:", i + 1);
            for (character, stats) in round {
                println!(
                    "      {}: {} shots, {} hits, {:.1} damage",
                    character.display_name(),
                    stats.shots,
                    stats.hits,
                    stats.damage_dealt,
                );
            }
        }
        println!("  Total:");
        for (character, stats) in self.game_stats() {
            println!(
                "    {}: {} shots, {} hits, {:.1} damage",
                character.display_name(),
                stats.shots,
                stats.hits,
                stats.damage_dealt,
            );
            println!("    Wins: {}", stats.wins);
        }
    }
}

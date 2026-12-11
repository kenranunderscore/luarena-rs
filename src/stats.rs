use std::collections::HashMap;

use crate::character;
use crate::game::GameEvent;

#[derive(Clone, Debug, Default)]
pub struct RoundStats {
    pub shots: u32,
    pub hits: u32,
    pub damage_dealt: f32,
}

pub struct Collector {
    rounds: Vec<HashMap<character::Meta, RoundStats>>,
}

impl Collector {
    pub fn new() -> Self {
        Self { rounds: vec![] }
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
            for (meta, stats) in round {
                println!(
                    "      {}: {} shots, {} hits, {:.1} damage",
                    meta.display_name(),
                    stats.shots,
                    stats.hits,
                    stats.damage_dealt
                );
            }
        }
    }
}

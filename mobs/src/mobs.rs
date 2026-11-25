pub mod boss;
pub mod member;

pub use boss::*;
pub use member::*;

use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mob {
    pub name: String,
    pub boss: Boss,
    pub members: HashMap<String, Member>,
    pub cities: HashSet<String>,
    pub wealth: u64,
}

impl Mob {
    pub fn recruit(&mut self, (name, age): (&str, u32)) {
        self.members.insert(
            name.to_string(),
            Member {
                role: Role::Associate,
                age,
            },
        );
    }

    fn combat_power(&self) -> u32 {
        self.members
            .values()
            .map(|m| match m.role {
                Role::Underboss => 4,
                Role::Caporegime => 3,
                Role::Soldier => 2,
                Role::Associate => 1,
            })
            .sum()
    }

    pub fn attack(&mut self, target: &mut Mob) {
        let (winner, loser) = if self.combat_power() > target.combat_power() {
            (self, target)
        } else {
            (target, self)
        };

        if let Some(min_age) = loser.members.values().map(|m| m.age).min() {
            loser.members.retain(|_, m| m.age != min_age);
        }

        if loser.members.is_empty() {
            winner.cities.extend(loser.cities.drain());
            winner.wealth += loser.wealth;
            loser.wealth = 0;
        }
    }

    pub fn steal(&mut self, target: &mut Mob, value: u64) {
        let stolen = value.min(target.wealth);
        target.wealth -= stolen;
        self.wealth += stolen;
    }

    pub fn conquer_city(&mut self, mobs: &[&Mob], city: String) {
        if !mobs.iter().any(|mob| mob.cities.contains(&city)) {
            self.cities.insert(city);
        }
    }
}
use crate::math::compute_boost;
use crate::models::{Role, Unit};

fn internal_scale(v: i32) -> i32 {
    v * 3
}

pub struct Squad {
    pub title: String,
    pub units: Vec<Unit>,
}

impl Squad {
    pub fn new(title: String) -> Self {
        Squad {
            title,
            units: Vec::new(),
        }
    }

    pub fn add_unit(&mut self, u: Unit) {
        self.units.push(u);
    }

    pub fn step_round(&mut self, base_dmg: i32) {
        let boosted = compute_boost(base_dmg);
        for i in 0..self.units.len() {
            let bonus = self.units[i].role_bonus();
            let total = boosted + internal_scale(1) - bonus;
            self.units[i].apply_damage(total);
        }
    }

    pub fn total_hp(&self) -> i32 {
        let mut sum = 0;
        for u in &self.units {
            sum += u.hp;
        }
        sum
    }

    pub fn summary(&self) {
        println!(
            "Squad={} count={} total_hp={}",
            self.title,
            self.units.len(),
            self.total_hp()
        );
        for u in &self.units {
            println!(" - #{} {} hp={}", u.id, u.name, u.hp);
        }
    }
}

pub fn create_default_squad() -> Squad {
    let mut sq = Squad::new("Alpha".to_string());
    sq.add_unit(Unit::new(1, "Vanguard".to_string(), 100, Role::Guardian));
    sq.add_unit(Unit::new(2, "Ranger".to_string(), 80, Role::Scout));
    sq.add_unit(Unit::new(3, "Titan".to_string(), 200, Role::Boss));
    sq
}

use crate::math::clamp_score;

#[derive(Clone, Debug, PartialEq)]
pub enum Role {
    Scout,
    Guardian,
    Boss,
}

#[derive(Clone, Debug)]
pub struct Unit {
    pub id: i32,
    pub name: String,
    pub hp: i32,
    pub role: Role,
}

impl Unit {
    pub fn new(id: i32, name: String, hp: i32, role: Role) -> Self {
        Unit { id, name, hp, role }
    }

    pub fn apply_damage(&mut self, dmg: i32) {
        self.hp = clamp_score(self.hp - dmg, 0, 500);
    }

    pub fn role_bonus(&self) -> i32 {
        match self.role {
            Role::Scout => 3,
            Role::Guardian => 7,
            Role::Boss => 12,
        }
    }
}

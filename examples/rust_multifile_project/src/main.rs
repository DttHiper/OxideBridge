mod math;
mod models;
mod engine;

fn main() {
    let mut sq = engine::create_default_squad();
    sq.step_round(6);
    sq.step_round(4);
    sq.summary();
}

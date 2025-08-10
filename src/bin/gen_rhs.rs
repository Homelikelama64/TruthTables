use std::env;

use truth_tables::{GenRHS, open_utt};


// HOW TO USE: cargo run --bin gen_rhs "Input" "Gen Right Hand Side Cfg" "Output"
fn main() {
    let args: Vec<String> = env::args().collect();
    let unfinished_truth_table = open_utt(&args[1]).unwrap();
    let gen_rhs = GenRHS::open(&args[2]);
    let truth_table = gen_rhs.generate(&unfinished_truth_table);
    truth_table.write(&args[3]);
}


use std::env;

use truth_tables::{
    Expression, TruthTable,
    quine_mccluskey_algorithm::Qmc,
};

fn main() {
    let args: Vec<String> = env::args().collect();
    let truth_table = TruthTable::open(&args[1]).unwrap();
    let qmc = Qmc::from_truth_table(&truth_table, 0);

    let essential_prime_implicants = qmc.get_essential_prime_implincants();
    println!("{}", Expression::from_epis(qmc.names, essential_prime_implicants));
}

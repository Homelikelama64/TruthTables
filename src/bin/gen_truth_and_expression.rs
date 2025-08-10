use std::{env, fs};

use truth_tables::{Expression, GenRHS, UnfinishedTruthTable, quine_mccluskey_algorithm::Qmc};

fn main() {
    let args: Vec<String> = env::args().collect();
    let input_names = args[1]
        .split_whitespace()
        .map(Into::into)
        .collect::<Vec<String>>();
    let mut unfinished_table = UnfinishedTruthTable {
        names: input_names.clone(),
        table: vec![],
    };
    for i in 0..2usize.pow(input_names.len() as u32) {
        let mut row = usize_to_vec(i);
        row.reverse();
        row.truncate(input_names.len());
        row.reverse();
        unfinished_table.table.push(row);
    }
    let gen_rhs = GenRHS::open(args[2].clone());
    let truth_table = gen_rhs.generate(&unfinished_table);
    let mut string = truth_table.convert_to_string();

    let mut expressions = vec![];
    for i in 0..truth_table.out_names.len() {
        let qmc = Qmc::from_truth_table(&truth_table, i);
        expressions.push(Expression::from_epis(
            truth_table.in_names.clone(),
            qmc.get_essential_prime_implincants(),
        ));
    }
    string += "\n\n\n";
    for (index, expression) in expressions.iter().enumerate() {
        let rule = format!("{} = {}", truth_table.out_names[index], expression);
        string += rule.as_str();
        string += "\n\n";
    }
    let _ = fs::write(args[3].clone(), string.as_bytes());
}

fn usize_to_vec(value: usize) -> Vec<bool> {
    let mut result = vec![];
    for i in 0..usize::BITS {
        result.reverse();
        result.push((value >> i) & 1 != 0);
        result.reverse();
    }
    result
}

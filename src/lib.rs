pub mod quine_mccluskey_algorithm;

use std::{
    fmt::Display,
    fs::{self, File},
    io::{BufRead, BufReader},
    path::Path,
};

use serde::{Deserialize, Serialize};

use crate::quine_mccluskey_algorithm::MatchedPairs;

#[derive(Debug)]
pub struct UnfinishedTruthTable {
    pub names: Vec<String>,
    pub table: Vec<Vec<bool>>,
}

pub fn open_utt(path: impl AsRef<Path>) -> std::io::Result<UnfinishedTruthTable> {
    let mut reader = BufReader::new(File::open(path)?).lines();
    let names = reader
        .next()
        .expect("names header should be on the first line of the file")?
        .split_whitespace()
        .map(Into::into)
        .collect::<Vec<String>>();
    let mut table = vec![];
    for (i, line) in reader.enumerate() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let row = line
            .split_whitespace()
            .map(|bit| match bit {
                "0" => false,
                "1" => true,
                _ => panic!("unknown bit value {bit}"),
            })
            .collect::<Vec<_>>();
        assert_eq!(
            row.len(),
            names.len(),
            "expected line {i} to have {} values",
            names.len()
        );
        table.push(row);
    }
    Ok(UnfinishedTruthTable { names, table })
}

#[derive(Debug)]
pub struct TruthTable {
    pub in_names: Vec<String>,
    pub input_table: Vec<Vec<bool>>,
    pub out_names: Vec<String>,
    pub output_table: Vec<Vec<bool>>,
}

impl TruthTable {
    pub fn write(&self, path: impl AsRef<Path>) {
        let _ = fs::write(path, self.convert_to_string().as_bytes());
    }

    pub fn convert_to_string(&self) -> String {
        let mut string = "".to_string();
        for in_name in &self.in_names {
            string += in_name;
            string += " ";
        }
        string += "=> ";
        for out_name in &self.out_names {
            string += out_name;
            string += " ";
        }
        string += "\n";
        for (i, in_row) in self.input_table.iter().enumerate() {
            let out_row = &self.output_table[i];
            for value in in_row {
                if *value {
                    string += "1 ";
                } else {
                    string += "0 ";
                }
            }
            string += "   ";
            for value in out_row {
                if *value {
                    string += "1 ";
                } else {
                    string += "0 ";
                }
            }
            string += "\n";
        }
        string
    }

    pub fn open(path: impl AsRef<Path>) -> std::io::Result<Self> {
        let mut reader = BufReader::new(File::open(path)?).lines();
        let input_output_names = reader
            .next()
            .unwrap()
            .expect("names header should be on the first line of the file")
            .split("=>")
            .map(|string| {
                string
                    .split_whitespace()
                    .map(Into::into)
                    .collect::<Vec<String>>()
            })
            .collect::<Vec<Vec<String>>>();
        assert_eq!(input_output_names.len(), 2);

        let input_length = input_output_names[0].len();
        let mut truth_table = TruthTable {
            in_names: input_output_names[0].clone(),
            input_table: vec![],
            out_names: input_output_names[1].clone(),
            output_table: vec![],
        };

        for line in reader {
            let line = line?;
            if line.trim().is_empty() {
                break;
            }
            let row = line
                .split_whitespace()
                .map(|bit| match bit {
                    "0" => false,
                    "1" => true,
                    _ => panic!("unknown bit value {bit}"),
                })
                .collect::<Vec<_>>();
            let (left, right) = row.split_at(input_length);
            truth_table.input_table.push(left.to_vec());
            truth_table.output_table.push(right.to_vec());
        }

        Ok(truth_table)
    }
}

#[derive(Debug)]
pub enum Expression {
    Or(Vec<Expression>),
    And(Vec<Expression>),
    Not(Box<Expression>),
    Variable(String),
}

impl Expression {
    pub fn from_epis(names: Vec<String>, epis: Vec<MatchedPairs>) -> Self {
        let mut or: Vec<Expression> = vec![];
        for epi in epis {
            let mut and = vec![];
            for (index, bit) in epi.bit_representation.iter().enumerate() {
                match bit {
                    quine_mccluskey_algorithm::Bit::On => {
                        and.push(Expression::Variable(names[index].clone()))
                    }
                    quine_mccluskey_algorithm::Bit::Off => and.push(Expression::Not(Box::new(
                        Expression::Variable(names[index].clone()),
                    ))),
                    quine_mccluskey_algorithm::Bit::Eliminated => {}
                }
            }
            or.push(Expression::And(and));
        }
        Expression::Or(or)
    }
}

impl Display for Expression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Expression::Or(expressions) => {
                if expressions.is_empty() {
                    write!(f, "0")?;
                } else {
                    write!(f, "(")?;
                    for (i, expression) in expressions.iter().enumerate() {
                        if i > 0 {
                            write!(f, " + ")?;
                        }
                        write!(f, "{expression}")?;
                    }
                    write!(f, ")")?;
                }
            }
            Expression::And(expressions) => {
                if expressions.is_empty() {
                    write!(f, "1")?;
                } else {
                    write!(f, "(")?;
                    for (i, expression) in expressions.iter().enumerate() {
                        if i > 0 {
                            write!(f, ".")?;
                        }
                        write!(f, "{expression}")?;
                    }
                    write!(f, ")")?;
                }
            }
            Expression::Not(expression) => write!(f, "'{expression}")?,
            Expression::Variable(name) => write!(f, "{name}")?,
        }
        Ok(())
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GenRHS {
    pub out_names: Vec<String>,
    pub rules: Vec<Condition>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Condition {
    Or(Vec<Condition>),
    And(Vec<Condition>),
    Sum { vars: Vec<String>, equal: usize },
    On(String),
    Off(String),
    Invert(Box<Condition>),
}

impl GenRHS {
    pub fn open(path: impl AsRef<Path>) -> Self {
        let string = fs::read_to_string(path).unwrap();
        serde_json::from_str(string.as_str()).unwrap()
    }

    pub fn generate(&self, unfinished_truth_table: &UnfinishedTruthTable) -> TruthTable {
        let mut truth_table = TruthTable {
            in_names: unfinished_truth_table.names.clone(),
            input_table: unfinished_truth_table.table.clone(),
            out_names: self.out_names.clone(),
            output_table: vec![],
        };
        for row in &unfinished_truth_table.table {
            truth_table
                .output_table
                .push(self.generate_row(&truth_table.in_names, row));
        }
        truth_table
    }
    pub fn generate_row(&self, names: &[String], values: &[bool]) -> Vec<bool> {
        self.rules
            .iter()
            .map(|condition| condition.evaluate(names, values))
            .collect()
    }
}

impl Condition {
    pub fn evaluate(&self, names: &[String], values: &[bool]) -> bool {
        match self {
            Condition::Or(conditions) => conditions
                .iter()
                .any(|condition| condition.evaluate(names, values)),
            Condition::And(conditions) => conditions
                .iter()
                .all(|condition| condition.evaluate(names, values)),
            Condition::Sum { vars, equal } => {
                let value: usize = vars
                    .iter()
                    .map(|var| {
                        let index = names.iter().position(|name| name == var).unwrap();
                        values[index] as usize
                    })
                    .sum();
                value == *equal
            }
            Condition::On(var) => {
                let index = names.iter().position(|name| name == var).unwrap();
                values[index]
            }
            Condition::Off(var) => {
                let index = names.iter().position(|name| name == var).unwrap();
                !values[index]
            }
            Condition::Invert(condition) => !condition.evaluate(names, values),
        }
    }
}

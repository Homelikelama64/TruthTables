use crate::TruthTable;

#[derive(Debug, Clone)]
pub struct Qmc {
    pub names: Vec<String>,
    pub groups: Vec<Group>,
}

#[derive(Debug, Clone)]
pub struct Group {
    pub matched_pairs: Vec<MatchedPairs>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchedPairs {
    pub min_terms: Vec<usize>,
    pub bit_representation: Vec<Bit>,
    pub has_matched: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bit {
    On,
    Off,
    Eliminated,
}

impl Qmc {
    pub fn from_truth_table(truth_table: &TruthTable, out_column: usize) -> Self {
        let mut qmc = Qmc {
            names: truth_table.in_names.clone(),
            groups: vec![],
        };
        let min_terms: Vec<MatchedPairs> = truth_table
            .input_table
            .iter()
            .enumerate()
            .filter_map(|(row, values)| {
                if truth_table.output_table[row][out_column] {
                    let mut min_term_value = 0;
                    for (bit, &on) in values.iter().rev().enumerate() {
                        min_term_value += 2usize.pow(bit as u32) * on as usize
                    }
                    Some(MatchedPairs {
                        min_terms: vec![min_term_value],
                        bit_representation: values
                            .iter()
                            .map(|&boolen| match boolen {
                                true => Bit::On,
                                false => Bit::Off,
                            })
                            .collect::<Vec<Bit>>(),
                        has_matched: false,
                    })
                } else {
                    None
                }
            })
            .collect();

        for number_of_bits in 0..=truth_table.in_names.len() {
            let mut group = Group::empty();
            for min_term in &min_terms {
                let bits_on = min_term
                    .bit_representation
                    .iter()
                    .filter(|&&bit| bit == Bit::On)
                    .count();
                if bits_on == number_of_bits {
                    group.matched_pairs.push(min_term.clone());
                }
            }
            qmc.groups.push(group.clone());
        }

        qmc
    }

    pub fn get_essential_prime_implincants(&self) -> Vec<MatchedPairs> {
        let prime_implicants = self.get_prime_implicants();
        essential_prime_implicates(prime_implicants)
    }

    pub fn get_prime_implicants(&self) -> Vec<MatchedPairs> {
        let mut qmc = self.clone();
        let mut potential_prime_implicants = vec![];
        while !qmc.groups.is_empty() {
            let (new_potential_prime_implicants, new_groups) = qmc.match_groups();
            qmc.groups = new_groups;
            potential_prime_implicants.extend(new_potential_prime_implicants);
            qmc.cull_empty_groups();
        }
        potential_prime_implicants.retain(|matched_pair| !matched_pair.has_matched);

        let mut i = potential_prime_implicants.len();
        while i > 0 {
            i -= 1;
            let current = &potential_prime_implicants[i];
            if potential_prime_implicants[..i]
                .iter()
                .any(|other| current.is_same(other))
            {
                potential_prime_implicants.remove(i);
            }
        }

        potential_prime_implicants
    }

    fn match_groups(&self) -> (Vec<MatchedPairs>, Vec<Group>) {
        let mut potential_prime_implicants = vec![];
        let mut new_groups = vec![];

        let mut current = self.groups[0].clone();
        for i in 0..self.groups.len() {
            let other = self.groups.get(i + 1);
            let (new_potential_prime_implicants, next_group_and_new_group) = current.compare(other);
            potential_prime_implicants.extend(new_potential_prime_implicants);
            if let Some((next_group, new_group)) = next_group_and_new_group {
                current = next_group;
                new_groups.push(new_group);
            }
        }
        (potential_prime_implicants, new_groups)
    }

    fn cull_empty_groups(&mut self) {
        let mut result = vec![];
        for group in &self.groups {
            if !group.is_empty() {
                result.push(group.clone());
            }
        }
        self.groups = result;
    }
}

impl Group {
    fn is_empty(&self) -> bool {
        self.matched_pairs.is_empty()
    }

    fn empty() -> Self {
        Self {
            matched_pairs: vec![],
        }
    }

    fn compare(&self, other: Option<&Self>) -> (Vec<MatchedPairs>, Option<(Group, Group)>) {
        if let Some(other) = other {
            let mut prime_implicate_group = self.clone();
            let mut next_group = other.clone();
            let mut new_group = Self::empty();

            let mut group_additions = vec![];
            for pair in &mut prime_implicate_group.matched_pairs {
                let mut other_group_additions = vec![];
                for other_pair in &mut next_group.matched_pairs {
                    if let Some(mixed) = pair.compare(other_pair) {
                        pair.has_matched = true;
                        other_pair.has_matched = true;
                        new_group.matched_pairs.push(mixed);
                    }
                    other_group_additions.push(other_pair.clone());
                }
                next_group.matched_pairs = other_group_additions;
                group_additions.push(pair.clone());
            }
            prime_implicate_group.matched_pairs = group_additions;
            (
                prime_implicate_group.matched_pairs,
                Some((next_group, new_group)),
            )
        } else {
            (self.matched_pairs.clone(), None)
        }
    }
}

impl MatchedPairs {
    fn is_same(&self, other: &Self) -> bool {
        let mut sorted = self.min_terms.clone();
        sorted.sort();
        let mut sorted_other = other.min_terms.clone();
        sorted_other.sort();
        sorted == sorted_other
    }

    fn compare(&self, other: &Self) -> Option<MatchedPairs> {
        let (new_pair, difference) = self.mix(other);
        if difference != 1 {
            None
        } else {
            Some(new_pair)
        }
    }

    fn mix(&self, other: &Self) -> (MatchedPairs, usize) {
        let mut pair = self.clone();
        pair.has_matched = false;
        pair.min_terms.extend(other.min_terms.clone());
        let mut difference = 0;
        for (index, &bit) in self.bit_representation.iter().enumerate() {
            let &other_bit = &other.bit_representation[index];
            if bit != other_bit {
                pair.bit_representation[index] = Bit::Eliminated;
                difference += 1;
            }
        }
        (pair, difference)
    }
}

fn essential_prime_implicates(
    prime_implicants: Vec<MatchedPairs>,
) -> Vec<MatchedPairs> {
    let mut essential_prime_implicates = vec![];
    for prime_implicate in &prime_implicants {
        let mut unique_min_terms = prime_implicate.min_terms.clone();
        for other_prime_implicate in &prime_implicants {
            if prime_implicate == other_prime_implicate {
                continue;
            }
            let mut remove = vec![];
            for (index, unique_min_term) in unique_min_terms.iter().enumerate() {
                for min_term in &other_prime_implicate.min_terms {
                    if unique_min_term == min_term {
                        remove.push(index);
                    }
                }
            }
            remove.sort();
            for index in remove.iter().rev() {
                unique_min_terms.remove(*index);
            }
        }
        if !unique_min_terms.is_empty() {
            essential_prime_implicates.push(prime_implicate.clone());
        }
    }
    essential_prime_implicates
}

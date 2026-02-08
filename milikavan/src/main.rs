// my solution to https://quera.org/problemset/314566

use std::{collections::HashMap, io};

fn main() {
    let first_line = read_to_vec();
    let n = first_line[0];
    let m = first_line[1];
    let k = first_line[2];

    let mili_count = m * u32::pow(2, m);
    let kavan_count = u32::pow(2, k);

    let mut solved_qs = HashMap::new();
    let mut users: Vec<Option<Vec<u32>>> = Vec::new();
    for _ in 0..n {
        let user_vec = read_to_vec();
        if user_vec[0] > kavan_count {
            users.push(None);
            continue;
        }
        user_vec[1..].iter().for_each(|&q| {
            solved_qs
                .entry(q)
                .and_modify(|count_ref| *count_ref += 1)
                .or_insert(1);
        });
        users.push(Some(user_vec[1..].to_vec()));
    }
    let solved_qs_count = solved_qs.len();
    let prize_per_q = mili_count as f64 / solved_qs_count as f64;

    for user in users {
        if let Some(user_qs) = user {
            let user_total_prize = user_qs
                .iter()
                .fold(0.0, |acc, user_q| {
                    acc + (prize_per_q / *solved_qs.get(user_q).unwrap() as f64)
                })
                .ceil();
            println!("{user_total_prize}");
        } else {
            println!("0");
        }
    }
}

fn read_to_vec() -> Vec<u32> {
    let mut inp = String::new();
    io::stdin().read_line(&mut inp).unwrap();
    inp.split_whitespace().map(|e| e.parse().unwrap()).collect()
}

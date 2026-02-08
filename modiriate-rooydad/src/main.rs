// my solution to https://quera.org/problemset/306524

use std::io;

struct Event {
    name: String,
    cost_per_person: usize,
    users: Vec<String>,
}

impl Event {
    fn new(name: &str, cost: usize) -> Event {
        Event {
            name: name.to_string(),
            cost_per_person: cost,
            users: Vec::new(),
        }
    }
}

fn main() {
    let mut events = Vec::new();
    loop {
        let line_vec = read_to_vec();
        let instruct = &line_vec[0];
        match instruct.as_str() {
            "CREATE" => {
                let name = &line_vec[1];
                let cost = line_vec[2].parse().unwrap();
                create_event(&mut events, name, cost);
            }
            "DELETE" => {
                let name = &line_vec[1];
                delete_event(&mut events, name);
            }
            "ADD" => {
                let user_name = line_vec[1].clone();
                let name = &line_vec[2];
                add_user(&mut events, name, user_name);
            }
            "REMOVE" => {
                let user_name = line_vec[1].clone();
                let name = &line_vec[2];
                remove_user(&mut events, name, user_name);
            }
            "COST" => {
                let name = &line_vec[1];
                print_cost(&events, name);
            }
            "FINISH" => break,
            _ => {}
        }
    }
}

fn create_event(events: &mut Vec<Event>, name: &str, cost: usize) {
    if find_event(events, name).is_some() {
        println!("UNSUCCESSFUL CREATE");
    } else {
        events.push(Event::new(name, cost));
        println!("SUCCESSFUL");
    }
}

fn delete_event(events: &mut Vec<Event>, name: &str) {
    if let Some(i) = find_event(events, name) {
        events.remove(i);
        println!("SUCCESSFUL");
    } else {
        println!("INVALID EVENTNAME");
    }
}

fn add_user(events: &mut [Event], name: &str, user_name: String) {
    if let Some(i) = find_event(events, name) {
        if events[i].users.contains(&user_name) {
            println!("USER ALREADY ADDED TO EVENT");
        } else {
            events[i].users.push(user_name);
            println!("SUCCESSFUL");
        }
    } else {
        println!("INVALID EVENTNAME");
    }
}

fn remove_user(events: &mut [Event], name: &str, user_name: String) {
    if let Some(i) = find_event(events, name) {
        for (user_i, u_name) in events[i].users.iter().enumerate() {
            if *u_name == user_name {
                events[i].users.remove(user_i);
                println!("SUCCESSFUL");
                return;
            }
        }
        println!("USER NOT FOUND IN EVENT");
    } else {
        println!("INVALID EVENTNAME");
    }
}
fn print_cost(events: &[Event], name: &str) {
    if let Some(i) = find_event(events, name) {
        let total = events[i].cost_per_person * events[i].users.len();
        println!("{total}");
    } else {
        println!("INVALID EVENTNAME");
    }
}

fn find_event(events: &[Event], name: &str) -> Option<usize> {
    for (i, event) in events.iter().enumerate() {
        if event.name == name {
            return Some(i);
        }
    }
    None
}

fn read_to_vec() -> Vec<String> {
    let mut inp = String::new();
    io::stdin().read_line(&mut inp).unwrap();
    inp.split_whitespace().map(|e| e.to_string()).collect()
}

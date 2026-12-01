use std::fs::read_to_string;
use std::collections::HashMap;

fn main() {
    let input_string = read_to_string("../input.txt")
        .expect("Failed to read file");

    let parts: Vec<&str> = input_string.split_whitespace().collect();
    let ids: Vec<i32> = parts.into_iter().map(|x| x.parse().unwrap()).collect();

    let mut id_map: HashMap<i32, i32> = HashMap::new();

    for id in &ids {
        if let Some(quantity) = id_map.get_mut(id) {
            *quantity += 1;
        }
        else {
            id_map.insert(*id, 1);
        }
    }

    let mut top_ids = [0; 3];
    let mut top_quantities = [0; 3];

    for (id, quantity) in &id_map {
        let mut lowest_quantity = top_quantities[0];
        let mut lowest_index = 0;
        
        for i in 1..3 {
            if top_quantities[i] < lowest_quantity {
                lowest_quantity = top_quantities[i];
                lowest_index = i;
            }
        }

        if *quantity > lowest_quantity {
            top_quantities[lowest_index] = *quantity;
            top_ids[lowest_index] = *id;
        }
    }

    let answer = top_ids[0] * top_ids[1] * top_ids[2];
    println!("{}", answer);
}
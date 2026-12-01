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

    let mut bottom_ids = [0; 3];
    let mut bottom_quantities = [10; 3];

    for (id, quantity) in &id_map {
        let mut highest_quantity = bottom_quantities[0];
        let mut highest_index = 0;
        
        for i in 1..3 {
            if bottom_quantities[i] > highest_quantity {
                highest_quantity = bottom_quantities[i];
                highest_index = i;
            }
        }

        if *quantity < highest_quantity {
            bottom_quantities[highest_index] = *quantity;
            bottom_ids[highest_index] = *id;
        }
    }

    let answer = bottom_ids[0] * bottom_ids[1] * bottom_ids[2];
    println!("{}", answer);
}
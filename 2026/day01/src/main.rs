use std::collections::HashMap;

fn main() {
    let input_str = include_str!("input.txt");
    let input = input_str
        .lines()
        .filter_map(|s| match s.parse::<u32>() {
            Ok(n) => Some(n),
            Err(e) => {
                println!("Error parsing input {}: {} ", s, e);
                None
            }
        })
        .collect::<Vec<_>>();

    let mut count = HashMap::new();
    for n in input {
        match count.get_mut(&n) {
            Some(c) => *c += 1,
            None => {
                count.insert(n, 1);
            }
        }
    }

    let mut top3 = [(0u32, 0i32); 3];
    for c in count.into_iter() {
        if c.1 >= top3[2].1 {
            top3[2] = c;
            top3.sort_by(|a, b| a.1.cmp(&b.1).reverse());
        }
    }

    print!("top 3 = {:#?}", top3);
}

// HEHE
// no code required... it's just the number of input characters * 6 - 5
// * I assume that every letter is present at least once
// * The distance between every letter and itself is 6
// * The distance between every letter and the next furthest one is 5 (r -> v -> -> b -> g -> y -> o)
// * I start from r so I don't have to jump to it
// * I jump from letter to letter 5 times, so the total is input_charachters * 6 - 5

fn main() {
    let input_str = include_str!("input.txt");
    // Account for multiple strings in the same file for the tests (separated by a backspace)
    for input_row in input_str.lines() {
        println!("Distance: {}", input_row.chars().count() * 6 - 5);
    }
}

// (waypoint - last_waypoint) % 6
// o - g
// 1 - 3

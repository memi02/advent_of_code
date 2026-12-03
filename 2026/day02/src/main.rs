fn main() {
    let input_str = include_str!("input.txt");
    // Account for multiple strings in the same file for the tests (separated by a backspace)
    for input_row in input_str.lines() {
        let mut distance = 0;
        let mut last_waypoint = 0;
        for next in input_row.chars() {
            const LIST_LEN: u32 = 6;
            //stops order: roygbv
            let waypoint = match next {
                'r' => 0,
                'o' => 1,
                'y' => 2,
                'g' => 3,
                'b' => 4,
                'v' => 5,
                l => unreachable!("roygbv should be the only chars presents, {l} found"),
            };
            distance += (waypoint + LIST_LEN - last_waypoint - 1) % LIST_LEN + 1;
            last_waypoint = waypoint;
        }
        println!("Distance: {distance}");
    }
}

// (waypoint - last_waypoint) % 6
// o - g
// 1 - 3

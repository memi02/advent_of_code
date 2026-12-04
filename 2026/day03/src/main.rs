fn main() {
    let input_str = include_str!("input.txt");

    // Assuming the input is a square
    let len = input_str.lines().count();

    // If true there is a tree in the cell
    let ground = input_str
        .lines()
        .map(|s| {
            s.chars()
                .map(|c| match c {
                    '.' => false,
                    '#' => true,
                    c => unreachable!("Found {} in the map", c),
                })
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();

    let mut sqaures_count = 0u32;
    for x in 0..len {
        for y in 0..len {
            let max_square_size = usize::min(len - x, len - y);
            for square_size in 1..max_square_size {
                for square_rotation in 0..square_size {
                    if ground[x + square_rotation][y]
                        && ground[x + square_size][y + square_rotation]
                        && ground[x + square_size - square_rotation][y + square_size]
                        && ground[x][y + square_size - square_rotation]
                    {
                        sqaures_count += 1;
                    }
                }
            }
        }
    }

    println!("Squares found: {sqaures_count}");
}

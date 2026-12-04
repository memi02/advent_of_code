fn main() {
    let input_str = include_str!("input.txt");
    let mut operations_tot = 0;
    for barcode_str in input_str.lines() {
        let barcode = barcode_str.chars().collect::<Vec<_>>();

        println!("{barcode_str}");
        'operation_loop: for operations in 1..=barcode.len() {
            println!("  Operations: {operations}");
            'check_operation: {
                for color_pos in 0..operations {
                    println!("    Color_pos: {color_pos}");
                    let mut checking_pos = color_pos;
                    let mut checking_char = barcode[color_pos];
                    while checking_pos < barcode.len() {
                        print!(
                            "      Checking: {checking_char} == {}",
                            barcode[checking_pos]
                        );
                        if checking_char != barcode[checking_pos]
                            && checking_char != '?'
                            && barcode[checking_pos] != '?'
                        {
                            println!(", false");
                            break 'check_operation;
                        } else {
                            println!(", true");
                            if checking_char == '?' && barcode[checking_pos] != '?' {
                                checking_char = barcode[checking_pos]
                            }
                            checking_pos += operations;
                        }
                    }
                }
                operations_tot += operations;
                println!("{barcode_str}: {operations}");
                break 'operation_loop;
            }
        }
    }
    println!("Total operations: {operations_tot}");
}

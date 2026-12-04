fn main() {
    let input_str = include_str!("input.txt");
    let mut operations_tot = 0;
    let barcode_str = input_str.lines().collect::<String>();
    let barcode = barcode_str.chars().collect::<Vec<_>>();

    'operation_loop: for operations in 1..=barcode.len() {
        'check_operation: {
            for color_pos in 0..operations {
                let mut checking_pos = color_pos;
                let mut checking_char = barcode[color_pos];
                while checking_pos < barcode.len() {
                    if checking_char != barcode[checking_pos]
                        && checking_char != '?'
                        && barcode[checking_pos] != '?'
                    {
                        break 'check_operation;
                    } else {
                        if checking_char == '?' && barcode[checking_pos] != '?' {
                            checking_char = barcode[checking_pos]
                        }
                        checking_pos += operations;
                    }
                }
            }

            operations_tot = operations;
            break 'operation_loop;
        }
    }

    println!("Total operations: {operations_tot}");
}

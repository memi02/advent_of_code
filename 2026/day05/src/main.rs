use std::collections::HashSet;

fn main() {
    let input_str = include_str!("input.txt");
    let buttons = input_str
        .split_whitespace()
        .map(|s| {
            let str = s
                .strip_prefix("[")
                .expect("A well formed button has [ at the beginning")
                .strip_suffix("]")
                .expect("A well formed button has [ at the beginning");

            if str == "bksp" {
                Buttons::Backspace
            } else if str == "oct" {
                Buttons::Octal
            } else if let Some(str) = str.strip_prefix("*") {
                Buttons::Multiply(str.parse().expect("There should be only a number here"))
            } else if let Some(str) = str.strip_prefix("/") {
                Buttons::Divide(str.parse().expect("There should be only a number here"))
            } else if let Some((src, dst)) = str.split_once("->") {
                Buttons::Replace(
                    src.parse().expect("There should be only a number here"),
                    dst.parse().expect("There should be only a number here"),
                )
            } else {
                Buttons::Append(str.parse().expect("There should be only a number here"))
            }
        })
        .collect::<Vec<_>>();

    let mut unique_times = HashSet::with_capacity(input_str.split_whitespace().count() * 3);

    press_buttons(&buttons, Timer::default(), &mut unique_times, 0);

    println!(
        "found: {:?}, sum: {}",
        unique_times,
        unique_times.iter().fold(0, |acc, n| acc + n)
    );
}

fn press_buttons(
    buttons: &Vec<Buttons>,
    timer: Timer,
    unique_times: &mut HashSet<u32>,
    depth: usize,
) {
    if depth == 3 {
        return;
    }
    for button in buttons {
        let mut new_timer = timer;
        let time = new_timer.press(button);
        println!(
            "[{:>3}] {}{:?}, result: {}",
            timer.time(),
            "  ".repeat(depth),
            button,
            time
        );
        unique_times.insert(*time);
        // println!("-- inserting {} --", time);
        press_buttons(buttons, new_timer, unique_times, depth + 1);
    }
}

#[derive(Debug)]
enum Buttons {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    Octal,
    Backspace,
}

#[derive(Debug, Default, Clone, Copy)]
struct Timer {
    time: u32,
}

impl Timer {
    /// Press the given button and return the time of the timer after the press
    pub fn press(&mut self, button: &Buttons) -> &u32 {
        match button {
            Buttons::Append(n) => self.append(*n),
            Buttons::Multiply(n) => self.multiply(*n),
            Buttons::Divide(n) => self.divide(*n),
            Buttons::Replace(src, dst) => self.replace(*src, *dst),
            Buttons::Octal => self.octal(),
            Buttons::Backspace => self.backspace(),
        }
    }

    pub fn time(&self) -> &u32 {
        &self.time
    }

    fn append(&mut self, n: u32) -> &u32 {
        self.time *= 10;
        self.time += n;
        &self.time
    }

    fn multiply(&mut self, n: u32) -> &u32 {
        self.time *= n;
        &self.time
    }

    fn divide(&mut self, n: u32) -> &u32 {
        self.time /= n;
        &self.time
    }

    fn replace(&mut self, src: u32, dst: u32) -> &u32 {
        self.time = self
            .time
            .to_string()
            .replace(&src.to_string(), &dst.to_string())
            .parse()
            .expect("A number went in, a number should come out");
        &self.time
    }

    fn octal(&mut self) -> &u32 {
        self.time = format!("{:o}", self.time)
            .parse()
            .expect("A number to base 8 is still a number");
        &self.time
    }

    fn backspace(&mut self) -> &u32 {
        self.time /= 10;
        &self.time
    }
}

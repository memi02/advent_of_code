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

    let mut unique_times = HashSet::with_capacity(10000);
    let mut timer_stack = Vec::new();
    timer_stack.push(Timer::default());

    while timer_stack.len() > 0 {
        let timer = timer_stack
            .pop()
            .expect("There will be always one element left, given the while condition");
        for button in &buttons {
            let mut new_timer = timer;
            let time = new_timer.press(button);
            if unique_times.insert(time) {
                timer_stack.push(new_timer);
            }
        }
    }

    println!("sum: {}", unique_times.iter().fold(0, |acc, n| acc + n));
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
    pub fn press(&mut self, button: &Buttons) -> u32 {
        match button {
            Buttons::Append(n) => self.append(*n),
            Buttons::Multiply(n) => self.multiply(*n),
            Buttons::Divide(n) => self.divide(*n),
            Buttons::Replace(src, dst) => self.replace(*src, *dst),
            Buttons::Octal => self.octal(),
            Buttons::Backspace => self.backspace(),
        }
    }

    pub fn time(&self) -> u32 {
        self.time
    }

    fn append(&mut self, n: u32) -> u32 {
        let new_time = (self.time * 10) + n;
        self.time = match new_time {
            t @ 0..10000 => t,
            _ => self.time,
        };
        self.time
    }

    fn multiply(&mut self, n: u32) -> u32 {
        let new_time = self.time * n;
        self.time = match new_time {
            t @ 0..10000 => t,
            _ => self.time,
        };
        self.time
    }

    fn divide(&mut self, n: u32) -> u32 {
        self.time /= n;
        self.time
    }

    fn replace(&mut self, src: u32, dst: u32) -> u32 {
        self.time = self
            .time
            .to_string()
            .replace(&src.to_string(), &dst.to_string())
            .parse()
            .expect("A number went in, a number should come out");
        self.time
    }

    fn octal(&mut self) -> u32 {
        let new_time = format!("{:o}", self.time)
            .parse()
            .expect("A number to base 8 is still a number");

        self.time = match new_time {
            t @ 0..10000 => t,
            _ => self.time,
        };
        self.time
    }

    fn backspace(&mut self) -> u32 {
        self.time /= 10;
        self.time
    }
}

use std::fs;
use std::collections::HashSet;

#[derive(Debug)]
enum Button {
	Insert(u32),
	Multiply(u32),
	Divide(u32),
	Translate(u32, u32),
	Octal,
	Backspace
}

fn press(button: &Button, number: u32) -> u32 {
	match button {
		Button::Multiply(value) => number * value,
		Button::Divide(value) => number / value,
		Button::Backspace => number / 10,

		Button::Insert(value) =>
			format!("{number}{value}")
				.parse().unwrap(),

		Button::Translate(from, to) =>
			number.to_string()
				.replace(&from.to_string(), &to.to_string())
				.parse().unwrap(),

		Button::Octal => format!("{number:o}").parse().unwrap()
	}
}

fn part1(buttons: &[Button]) -> u32 {
	fn rec(number: u32, max_depth: usize, numbers: &mut HashSet<u32>, buttons: &[Button]) {
		if max_depth == 0 {
			numbers.insert(number);
		} else {
			for button in buttons {
				rec(press(button, number), max_depth-1, numbers, buttons);
			}
		}
	}

	let mut numbers = HashSet::new();
	rec(0, 3, &mut numbers, buttons);

	numbers.iter().fold(0, |acc, number| acc+number)
}

fn part2(buttons: &[Button]) -> u32 {
	fn rec(number: u32, numbers: &mut HashSet<u32>, buttons: &[Button]) {
		if numbers.contains(&number) {
			return;	// Avoid getting in infinite loops
		}
		for button in buttons {
			let result = press(button, number);
			if format!("{result}").len() <= 4 {
				numbers.insert(number);
				rec(press(button, number), numbers, buttons);
			}
		}
	}

	let mut numbers = HashSet::new();
	rec(0, &mut numbers, buttons);

	numbers.iter().fold(0, |acc, number| acc+number)
}

fn main() {
	let input = fs::read_to_string("input.txt").unwrap();

	let buttons = input.trim()
		.split(" ")
		.map(|repr| {
			assert!(&repr[..1] == "[" && &repr[repr.len()-1..] == "]");

			let repr = &repr[1..repr.len()-1];
			match &repr[..1] {
				"*" => Button::Multiply(repr[1..].parse().unwrap()),
				"/" => Button::Divide(repr[1..].parse().unwrap()),
				"o" => Button::Octal,
				"b" => Button::Backspace,
				_ => if repr.contains("->") {
					let mut it = repr.split("->");
					Button::Translate(
						it.next().and_then(|n| n.parse().ok()).unwrap(),
						it.next().and_then(|n| n.parse().ok()).unwrap()
					)
				} else {
					Button::Insert(repr.parse().unwrap())
				}
			}
		})
		.collect::<Vec<_>>();

	println!("{}", part1(&buttons));
	println!("{}", part2(&buttons));
}

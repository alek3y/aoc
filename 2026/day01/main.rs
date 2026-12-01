use std::fs;
use std::collections::HashMap;

fn part1(entries: &[(i32, i32)]) -> i32 {
	entries.iter().rev().take(3)
		.fold(1, |acc, (id, _)| acc * id)
}

fn part2(entries: &[(i32, i32)]) -> i32 {
	entries.iter().take(3)
		.fold(1, |acc, (id, _)| acc * id)
}

fn main() {
	let input = fs::read_to_string("input.txt").unwrap();

	let ids: Vec<i32> = input.trim()
		.split('\n')
		.map(str::trim)
		.map(|line| line.parse().unwrap())
		.collect();

	let mut freqs = HashMap::new();
	for id in ids {
		*freqs.entry(id).or_insert(0) += 1;
	}

	let mut entries = freqs.into_iter().collect::<Vec<_>>();
	entries.sort_by(|(_, a), (_, b)| a.cmp(b));

	println!("{}", part1(&entries));
	println!("{}", part2(&entries));
}

use std::fs;

const SEQ: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

// Distance matrix:
//    r o y g b v
//  r 6 1 2 3 4 5
//  o 5 6 1 2 3 4
//  y 4 5 6 1 2 3
//  g 3 4 5 6 1 2
//  b 2 3 4 5 6 1
//  v 1 2 3 4 5 6
fn dist(waypoint_from: char, waypoint_to: char) -> usize {
	let from_pos = SEQ.iter().position(|&waypoint| waypoint == waypoint_from).unwrap();
	let to_pos = SEQ.iter().position(|&waypoint| waypoint == waypoint_to).unwrap();

	if to_pos > from_pos {
		to_pos - from_pos
	} else {
		SEQ.len() - (from_pos - to_pos)
	}
}

fn part1(steps: &[char]) -> usize {
	steps.iter().fold(
		('r', 0),
		|(waypoint, distance), &step| (step, distance + dist(waypoint, step))
	).1
}

fn part2(steps: &[char]) -> usize {
	let mut available = (0..steps.len()).map(|_| true).collect::<Vec<_>>();
	let mut waypoint = 'r';
	let mut distance = 0;
	while available.iter().any(|&step| step) {
		let best_step = steps
			.iter().enumerate()
			.filter(|&(i, _)| available[i])
			.map(|(i, &step)| (i, step, dist(waypoint, step)))
			.max_by_key(|&(_, _, distance)| distance)
			.unwrap();

		waypoint = best_step.1;
		distance += best_step.2;
		available[best_step.0] = false;
	}
	distance
}

fn main() {
	let input = fs::read_to_string("input.txt").unwrap();

	let steps = input.trim()
		.chars()
		.collect::<Vec<_>>();

	println!("{}", part1(&steps));
	println!("{}", part2(&steps));
}

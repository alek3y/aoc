use std::fs;
use std::cmp;
use std::collections::HashSet;

fn part1(trees: &HashSet<(usize, usize)>, width: usize, height: usize) -> usize {
	let mut squares = 0;
	for &(x, y) in trees {
		let bound = cmp::min(width - x, height - y);
		for i in 1..bound {
			if trees.contains(&(x+i, y+i))
				&& trees.contains(&(x+i, y))
				&& trees.contains(&(x, y+i)) {
				squares += 1;
			}
		}
	}
	squares
}

fn part2(trees: &HashSet<(usize, usize)>) -> usize {
	let mut squares = 0;
	for &(tx, ty) in trees {
		for &(rx, ry) in trees {
			if rx > tx && ry >= ty && tx >= ry-ty {
				let (dx, dy) = (rx - tx, ry - ty);
				let (lx, ly) = (tx - dy, ty + dx);
				let (bx, by) = (lx + dx, ly + dy);
				if trees.contains(&(lx, ly)) && trees.contains(&(bx, by)) {
					squares += 1;
				}
			}
		}
	}
	squares
}

fn main() {
	let input = fs::read_to_string("input.txt").unwrap();

	let grid = input.trim()
		.split("\n")
		.map(str::trim)
		.collect::<Vec<_>>();

	let (width, height) = (grid[0].len(), grid.len());

	let mut trees = HashSet::new();
	for x in 0..width {
		for y in 0..height {
			if grid[y][x..x+1] == *"#" {
				trees.insert((x, y));
			}
		}
	}

	println!("{}", part1(&trees, width, height));
	println!("{}", part2(&trees));
}

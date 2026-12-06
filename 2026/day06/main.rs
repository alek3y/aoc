use std::fs;
use std::collections::{HashMap, HashSet};

fn find_side(corner_start: i32, corner_end: i32, lights: &HashMap<i32, HashSet<i32>>) -> Option<Vec<i32>> {
	let options = lights[&corner_start].iter()
		.filter(|neighbor| lights[neighbor].len() == 3);	// A corner has two sides to choose from

	'options:
	for &option in options {
		let mut side = vec![corner_start, option];
		let mut node = option;
		loop {
			let mut next = lights[&node].iter()
				.filter(|neighbor| !side.contains(neighbor) && lights[neighbor].len() <= 3);
			assert!(next.clone().count() == 1);

			node = *next.next().unwrap();
			side.push(node);

			if lights[&node].len() == 2 {
				if node == corner_end {
					break;
				} else {
					continue 'options;
				}
			}
		}
		return Some(side);
	}
	None
}

fn find_corners(lights: &HashMap<i32, HashSet<i32>>) -> HashSet<i32> {
	lights.iter()
		.filter_map(|(&light, neighbors)| (neighbors.iter().count() == 2).then_some(light))
		.collect()
}

fn find_sides(lights: &HashMap<i32, HashSet<i32>>) -> HashSet<Vec<i32>> {
	let corners = find_corners(&lights)
		.into_iter()
		.collect::<Vec<_>>();

	let mut sides = HashSet::new();
	for i in 0..corners.len() {
		for j in i+1..corners.len() {
			let corner_start = corners[i];
			let corner_end = corners[j];
			if let Some(side) = find_side(corner_start, corner_end, &lights) {
				sides.insert(side);
			}
		}
	}
	sides
}

fn strip_lights(strip: &HashSet<i32>, lights: &HashMap<i32, HashSet<i32>>) -> HashMap<i32, HashSet<i32>> {
	let mut lights = lights.clone();
	for light in strip {
		lights.remove(light);
		for (_, neighbors) in &mut lights {
			neighbors.remove(light);
		}
	}

	lights
		.extract_if(|_, neighbors| neighbors.len() != 0)
		.collect()
}

fn part1(lights: &HashMap<i32, HashSet<i32>>) -> i32 {
	let mut all_lights = lights.keys()
		.map(|&light| light)
		.collect::<HashSet<_>>();

	let mut lights = lights.clone();
	while all_lights.len() > 1 {
		let frame_lights = find_sides(&lights)
			.into_iter()
			.flatten()
			.collect::<HashSet<_>>();

		lights = strip_lights(&frame_lights, &lights);
		for light in frame_lights {
			all_lights.remove(&light);
		}
	}

	*all_lights.iter().next().unwrap()
}

fn find_perpendicular_side(corner: i32, sides: &HashSet<Vec<i32>>) -> Vec<i32> {
	sides.iter()
		.find_map(|side| {
			if side[0] == corner {
				Some(side.clone())
			} else if side[side.len()-1] == corner {
				let mut side = side.clone(); side.reverse();
				Some(side)
			} else {
				None
			}
		})
		.unwrap()
}

// NOTE: Because of strip_lights, the center light will not be placed on the grid, but we don't need it
fn find_grid(lights: &HashMap<i32, HashSet<i32>>) -> Vec<Vec<i32>> {
	let mut grid: Vec<Vec<i32>> = Vec::new();
	let mut diagonal_offset = 0;
	let mut current_lights = lights.clone();
	while current_lights.len() > 0 {
		let sides = find_sides(&current_lights);

		let mut side_top = if diagonal_offset == 0 {
			sides.iter().next().unwrap().clone()	// Arbitrary
		} else {
			let first_above_side = grid[diagonal_offset-1][diagonal_offset+1];
			sides.iter().find_map(|side| {
				if lights[&first_above_side].contains(&side[1]) {
					Some(side.clone())
				} else if lights[&first_above_side].contains(&side[side.len()-2]) {
					let mut side = side.clone(); side.reverse();
					Some(side)
				} else {
					None
				}
			}).unwrap()
		};

		let mut remaining_sides = sides.clone();
		side_top.reverse(); remaining_sides.remove(&side_top);
		side_top.reverse(); remaining_sides.remove(&side_top);

		let mut side_left = find_perpendicular_side(side_top[0], &remaining_sides);
		side_left.reverse(); remaining_sides.remove(&side_left);
		side_left.reverse(); remaining_sides.remove(&side_left);

		let mut side_right = find_perpendicular_side(side_top[side_top.len()-1], &remaining_sides);
		side_right.reverse(); remaining_sides.remove(&side_right);
		side_right.reverse(); remaining_sides.remove(&side_right);

		let mut side_bottom = remaining_sides.iter().next().unwrap().clone();
		side_bottom.reverse(); remaining_sides.remove(&side_bottom);
		side_bottom.reverse(); remaining_sides.remove(&side_bottom);

		assert!(remaining_sides.len() == 0);
		assert!(side_top.len() == side_bottom.len() && side_left.len() == side_right.len());

		if diagonal_offset == 0 {
			grid = vec![vec![0; side_top.len()]; side_left.len()];
		}

		for (i, &light) in side_top.iter().enumerate() {
			grid[diagonal_offset][diagonal_offset + i] = light;
		}
		for (i, &light) in side_bottom.iter().enumerate() {
			grid[diagonal_offset + side_left.len()-1][diagonal_offset + i] = light;
		}
		for (i, &light) in side_left.iter().enumerate() {
			grid[diagonal_offset + i][diagonal_offset] = light;
		}
		for (i, &light) in side_right.iter().enumerate() {
			grid[diagonal_offset + i][diagonal_offset + side_top.len()-1] = light;
		}

		let frame_lights = sides.into_iter()
			.flatten()
			.collect::<HashSet<_>>();
		current_lights = strip_lights(&frame_lights, &current_lights);
		diagonal_offset += 1;
	}
	grid
}

fn rotate_grid(grid: &Vec<Vec<i32>>) -> Vec<Vec<i32>> {
	let (width, height) = (grid[0].len(), grid.len());

	let mut rotated = vec![vec![0; height]; width];
	for y in 0..height {
		for x in 0..width {
			rotated[x][height-1 - y] = grid[y][x];
		}
	}
	rotated
}

fn mirror_grid(grid: &Vec<Vec<i32>>) -> Vec<Vec<i32>> {
	let mut mirrored = grid.clone();
	for row in &mut mirrored {
		row.reverse();
	}
	mirrored
}

// TODO:
// Sometimes either arbitrarily_oriented_grid or a rotated grid flip the direction
// of the nodes in side *except for* the corners (i.e. the constructed grid is wrong)
// which prevents this algorithm from finding the correct orientation
fn part2(light: i32, coordinates: &HashMap<i32, (isize, isize)>, lights: &HashMap<i32, HashSet<i32>>) -> Option<(isize, isize)> {
	let mut grids = Vec::new();
	let arbitrarily_oriented_grid = find_grid(lights);
	for grid in [mirror_grid(&arbitrarily_oriented_grid), arbitrarily_oriented_grid.clone()] {
		let mut rotated = grid;
		for _ in 0..4 {
			grids.push(rotated.clone());
			rotated = rotate_grid(&rotated);
		}
	}

	let (&first_coord_light, &first_coord) = coordinates.iter().next().unwrap();
	for grid in grids {
		let offset: (isize, isize) = (|| {
			for y in 0..grid.len() {
				for x in 0..grid[y].len() {
					if grid[y][x] == first_coord_light {
						return (first_coord.0 - x as isize, first_coord.1 - y as isize);
					}
				}
			}
			unreachable!();
		})();

		if coordinates.iter().all(|(&aligned_light, &coord)| {
			let x = (coord.0 - offset.0) as usize;
			let y = (coord.1 - offset.1) as usize;
			x < grid[0].len() && y < grid.len() && grid[y][x] == aligned_light
		}) {
			for y in 0..grid.len() {
				for x in 0..grid[y].len() {
					if grid[y][x] == light {
						return Some((x as isize + offset.0, y as isize + offset.1));
					}
				}
			}
		}
	}
	None
}

fn main() {
	let input = fs::read_to_string("input.txt").unwrap();

	let aligned_light_to_find = 2026;
	let aligned_coords: HashMap<i32, (isize, isize)> = HashMap::from([(1, (47, 30)), (2, (29, 59)), (3, (56, 35))]);

	let pairs = input.trim()
		.split("\n")
		.map(|line| {
			let mut split = line.trim().split("-");

			let light: i32 = split.next()
				.and_then(|key| key.trim().parse().ok())
				.unwrap();

			let neighbors: Vec<i32> = split.next().unwrap()
				.split(",")
				.map(|value| value.trim().parse().unwrap())
				.collect();

			(light, neighbors)
		})
		.collect::<Vec<_>>();

	let mut lights = HashMap::new();
	for (light, neighbors) in &pairs {
		for &neighbor in neighbors {
			lights.entry(*light)
				.or_insert_with(HashSet::new)
				.insert(neighbor);
			lights.entry(neighbor)
				.or_insert_with(HashSet::new)
				.insert(*light);
		}
	}

	println!("{}", part1(&lights));
	if let Some(coord) = part2(aligned_light_to_find, &aligned_coords, &lights) {
		println!("{},{}", coord.0, coord.1);
	}
}

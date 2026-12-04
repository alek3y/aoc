use std::fs;
use std::collections::HashSet;
use std::iter::FromIterator;

fn part1(barcodes: &Vec<Vec<char>>) -> usize {
	let mut count = 0;
	for barcode in barcodes {
		let min_pattern_len = HashSet::<char>::from_iter(
			barcode.iter()
				.filter_map(|&symbol| (symbol != '?').then(|| symbol))
		).len();

		if min_pattern_len == 0 {
			count += 1;
			continue;
		}

		for len in min_pattern_len..=barcode.len() {
			let mut pattern = (0..len)
				.map(|_| '?')
				.collect::<Vec<_>>();

			let mut pattern_fits = true;

			'fit:
			for offset in (0..barcode.len()).step_by(len) {
				for i in 0..len {
					if offset+i < barcode.len() && barcode[offset+i] != '?' {
						if pattern[i] == '?' {
							pattern[i] = barcode[offset+i];
						} else if pattern[i] != barcode[offset+i] {
							pattern_fits = false;
							break 'fit;
						}
					}
				}
			}

			if pattern_fits {
				count += len;
				break;
			}
		}
	}
	count
}

fn part2(barcodes: &Vec<Vec<char>>) -> usize {
	let flat = barcodes.iter()
		.flatten()
		.map(|&symbol| symbol)
		.collect::<Vec<_>>();
	part1(&vec![flat])
}

fn main() {
	let input = fs::read_to_string("input.txt").unwrap();

	let barcodes = input.trim()
		.split("\n")
		.map(|line| line.trim().chars().collect::<Vec<_>>())
		.collect::<Vec<_>>();

	println!("{}", part1(&barcodes));
	println!("{}", part2(&barcodes));
}

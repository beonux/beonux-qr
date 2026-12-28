// SPDX-FileCopyrightText: 2022-2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

use super::*;

#[test]
fn an_error_says_what_is_wrong() {
    let error = QrCode::new(&[0; 3000], EcLevel::L).unwrap_err();
    assert_eq!(error.to_string(), "data too long");
}

#[test]
fn the_example_of_the_standard() {
    // ISO/IEC 18004, annex I: 01234567 in version 1-M, mask 2.
    let (version, words) = bits::encode(b"01234567", EcLevel::M).unwrap();
    let grid = place::Grid::new(version, &ecc::protect(&words, version, EcLevel::M));
    let dark = mask::masked(&grid, EcLevel::M, 2);
    let picture: Vec<String> = dark
        .chunks(21)
        .map(|r| r.iter().map(|d| if *d { '#' } else { '.' }).collect())
        .collect();
    assert_eq!(
        picture,
        [
            "#######..#.##.#######",
            "#.....#..####.#.....#",
            "#.###.#.#.....#.###.#",
            "#.###.#.##....#.###.#",
            "#.###.#.#.###.#.###.#",
            "#.....#.#...#.#.....#",
            "#######.#.#.#.#######",
            "........#..##........",
            "#.#####..#..#.#####..",
            "...#.#.##.#.#..#.##..",
            "..#...##.#.#.#..#####",
            "....#....#.....####..",
            "...######..#.#..#....",
            "........#.#####..##..",
            "#######..##.#.##.....",
            "#.....#.#.#####...#.#",
            "#.###.#.#...#..#.##..",
            "#.###.#.##..#..#.....",
            "#.###.#.#.##.#..#.#..",
            "#.....#........##.##.",
            "#######.####.#..#.#..",
        ]
    );
}

#[test]
fn a_code_knows_its_version_and_level() {
    let code = QrCode::new(&[b'a'; 100], EcLevel::Q).unwrap();
    assert_eq!((code.version(), code.level()), (8, EcLevel::Q));
    assert_eq!(code.width(), 49);
}

#[test]
#[should_panic(expected = "outside the code")]
fn a_module_outside_is_refused() {
    let code = QrCode::new(b"a", EcLevel::L).unwrap();
    let _ = code[(21, 0)];
}

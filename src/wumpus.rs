// Hunt the Wumpus: an 8-room cube, one pit, one bat room, one Wumpus. Provided code.
//
// TODO (Lab 14): refactor this into a 20-room cave stored as a table, with two pits and
// two bat rooms.
// TODO: remove the next line once every item below is used.
#![allow(dead_code)]

use crate::input::{read_int, read_line_trimmed};
use rand::RngExt;
use std::io::{self, Write};

// Provided for Lab 14. The new cave has 20 rooms.
const ROOM_COUNT: u32 = 20;
const ARROWS: u32 = 5;

// Exits of each room of the new cave. Room r is stored at index r - 1.
const CAVE: [[u32; 3]; 20] = [
    [2, 5, 8],
    [1, 3, 10],
    [2, 4, 12],
    [3, 5, 14],
    [1, 4, 6],
    [5, 7, 15],
    [6, 8, 17],
    [1, 7, 9],
    [8, 10, 18],
    [2, 9, 11],
    [10, 12, 19],
    [3, 11, 13],
    [12, 14, 20],
    [4, 13, 15],
    [6, 14, 16],
    [15, 17, 20],
    [7, 16, 18],
    [9, 17, 19],
    [11, 18, 20],
    [13, 16, 19],
];

/// True if `target` appears in `values`. Recursive: no loops.
pub fn contains(values: &[u32], target: u32) -> bool {
    if values.is_empty() {
        return false; // base case: an empty list contains nothing
    }
    if values[0] == target {
        return true;
    }
    contains(&values[1..], target) // recursive case: ask the rest of the list
}

/// True if no value appears twice in `values`. Recursive, using `contains`.
pub fn all_distinct(values: &[u32]) -> bool {
    if values.len() <= 1 {
        return true; // base case: zero or one items have no repeats
    }
    if contains(&values[1..], values[0]) {
        return false; // the first item appears again in the rest
    }
    all_distinct(&values[1..]) // recursive case: check the rest of the list
}

/// The three exits of `room` (1 to ROOM_COUNT), read from the CAVE table.
/// Room r is stored at index r - 1.
pub fn exits(room: u32) -> [u32; 3] {
    CAVE[(room - 1) as usize]
}

/// True if `target` is one of the exits of `room`.
pub fn is_exit(room: u32, target: u32) -> bool {
    contains(&exits(room), target)
}

/// Print a hint for each kind of hazard next to `room`. Each hint prints at most once.
pub fn print_warnings(room: u32, pits: &[u32], bats: &[u32], wumpus: u32) {
    let mut draft = false;
    let mut rustling = false;
    let mut smell = false;
    for exit in exits(room) {
        if contains(pits, exit) {
            draft = true;
        }
        if contains(bats, exit) {
            rustling = true;
        }
        if exit == wumpus {
            smell = true;
        }
    }
    if draft {
        println!("You feel a draft.");
    }
    if rustling {
        println!("You hear rustling.");
    }
    if smell {
        println!("You smell a Wumpus.");
    }
}

/// Returns (player, pits, bats, wumpus): six rooms, all different.
/// Picks all six at random, then checks them together with `all_distinct`.
pub fn place_hazards() -> (u32, [u32; 2], [u32; 2], u32) {
    let mut rng = rand::rng();
    loop {
        let player = rng.random_range(1..=ROOM_COUNT);
        let pits = [rng.random_range(1..=ROOM_COUNT), rng.random_range(1..=ROOM_COUNT)];
        let bats = [rng.random_range(1..=ROOM_COUNT), rng.random_range(1..=ROOM_COUNT)];
        let wumpus = rng.random_range(1..=ROOM_COUNT);
        let rooms = [player, pits[0], pits[1], bats[0], bats[1], wumpus];
        if all_distinct(&rooms) {
            return (player, pits, bats, wumpus);
        }
    }
}

pub fn shoot(target: u32, wumpus: u32) -> bool {
    target == wumpus
}

/// A random room from 1 to ROOM_COUNT, where the bats drop the player.
pub fn bat_destination() -> u32 {
    rand::rng().random_range(1..=ROOM_COUNT)
}

/// With probability 3/4 the Wumpus moves to a random exit; otherwise it stays.
pub fn wake_wumpus(wumpus: u32) -> u32 {
    let mut rng = rand::rng();
    if rng.random_range(0..4) < 3 {
        let choices = exits(wumpus);
        choices[rng.random_range(0..3)]
    } else {
        wumpus
    }
}

fn read_exit(room: u32, prompt: &str) -> u32 {
    loop {
        let target = read_int(prompt, 1, ROOM_COUNT);
        if is_exit(room, target) {
            return target;
        }
        println!("That is not an exit.");
    }
}

pub fn play() {
    let (mut player, pits, bats, mut wumpus) = place_hazards();
    let mut arrows = ARROWS;
    println!("You enter the cave with {arrows} arrows.");
    loop {
        println!();
        let [a, b, c] = exits(player);
        println!("You are in room {player}. Exits: {a}, {b}, {c}.");
        print_warnings(player, &pits, &bats, wumpus);
        print!("Move or shoot (m/s)? ");
        io::stdout().flush().expect("failed to flush output");
        let action = read_line_trimmed().to_ascii_lowercase();
        if action == "m" {
            player = read_exit(player, "Move to room: ");
            if contains(&bats, player) {
                println!("Bats carry you away!");
                player = bat_destination();
            }
            if contains(&pits, player) {
                println!("You fell into a pit. You lose.");
                return;
            }
            if player == wumpus {
                println!("The Wumpus ate you. You lose.");
                return;
            }
        } else if action == "s" {
            let target = read_exit(player, "Shoot into room: ");
            if shoot(target, wumpus) {
                println!("You hit the Wumpus. You win.");
                return;
            }
            arrows -= 1;
            println!("You missed. Arrows left: {arrows}.");
            if arrows == 0 {
                println!("You are out of arrows. You lose.");
                return;
            }
            wumpus = wake_wumpus(wumpus);
            if wumpus == player {
                println!("The Wumpus found you. You lose.");
                return;
            }
        } else {
            println!("Enter m or s.");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // The exits of a room as a list of three. `.into()` accepts the old tuple and the new
    // array, so the supplied tests compile before and after you change `exits`.
    fn exits_of(room: u32) -> [u32; 3] {
        exits(room).into()
    }

    // Supplied by the instructor. They fail until `exits` reads the 20-room cave.
    #[test]
    fn cave_exits_in_range() {
        for room in 1..=ROOM_COUNT {
            for exit in exits_of(room) {
                assert!(exit >= 1 && exit <= ROOM_COUNT);
            }
        }
    }

    #[test]
    fn cave_is_symmetric() {
        for a in 1..=ROOM_COUNT {
            for b in exits_of(a) {
                assert!(exits_of(b).contains(&a), "room {b} does not lead back to room {a}");
            }
        }
    }

    // Six different rooms, each from 1 to ROOM_COUNT.
    #[test]
    fn hazards_are_distinct() {
        for _ in 0..200 {
            let (player, pits, bats, wumpus) = place_hazards();
            let rooms = [player, pits[0], pits[1], bats[0], bats[1], wumpus];
            for i in 0..rooms.len() {
                assert!(rooms[i] >= 1 && rooms[i] <= ROOM_COUNT, "room {} is out of range", rooms[i]);
                for j in (i + 1)..rooms.len() {
                    assert_ne!(rooms[i], rooms[j], "two hazards share room {}", rooms[i]);
                }
            }
        }
    }

    // Written by the student.
    #[test]
    fn contains_handles_empty_end_and_missing() {
        assert!(!contains(&[], 3)); // empty list
        assert!(contains(&[7, 12, 3], 3)); // target at the end
        assert!(contains(&[7, 12, 3], 7)); // target at the start
        assert!(!contains(&[7, 12, 3], 5)); // target missing
    }

    #[test]
    fn all_distinct_finds_repeats() {
        assert!(all_distinct(&[])); // empty list
        assert!(all_distinct(&[4])); // one item
        assert!(!all_distinct(&[4, 9, 4])); // a repeat
        assert!(all_distinct(&[1, 2, 3])); // no repeat
        assert!(!all_distinct(&[1, 2, 3, 4, 5, 1])); // repeat at the end
        assert!(!all_distinct(&[1, 2, 3, 4, 5, 5])); // repeat in the last two items
    }

    #[test]
    fn exits_of_room_1_are_2_5_8() {
        assert_eq!(exits(1), [2, 5, 8]);
    }

    #[test]
    fn exits_of_room_20_are_13_16_19() {
        assert_eq!(exits(20), [13, 16, 19]); // last row of the table, no off-by-one
    }

    #[test]
    fn is_exit_uses_the_table() {
        assert!(is_exit(1, 8));
        assert!(!is_exit(1, 4)); // an exit in the old cube cave, not in the new cave
    }
}

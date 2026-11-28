# Game Collection

A menu of six text games written in Rust: Mad Libs, Hunt the Wumpus, Bulls and Cows,
Tic-Tac-Toe, Battleship, and Game of Life.

## How to run

Run every command from the project folder (the one that contains `Cargo.toml`), not from `src/`.

```
cargo build                  # compile; should finish with no warnings
cargo run                    # start the menu, then type 1 to 6 to pick a game, or 0 to quit
cargo test --no-fail-fast    # run every test, even if one fails
```

## The games

Each game returns to the menu when it ends.

1. Mad Libs: type a name, a noun, an adjective, a verb, a place, a whole number, and a decimal, and the game builds a silly story from them, then the number inspector shows a number in binary and hex and the code of a character you type.
2. Hunt the Wumpus: move through a 20-room cave (each room has three exits) using the draft, rustling, and smell warnings to avoid the two pits and the Wumpus, survive the two bat rooms that drop you somewhere random, and shoot one of your 5 arrows into the Wumpus's room to win before you run out or it finds you.
3. Bulls and Cows: guess the secret 4-digit code with no repeated digits in 10 tries, where a bull is a right digit in the right place and a cow is a right digit in the wrong place (type q to give up).
4. Tic-Tac-Toe: you are X and the computer is O, take turns picking cells 1 to 9, and the first to get three in a row, column, or diagonal wins (a full board with no line is a draw).
5. Battleship: place your two ships (lengths 3 and 2) on an 8x8 board yourself or automatically, then take turns with the computer firing at coordinates like C5, and whoever sinks the whole enemy fleet first wins.
6. Game of Life: pick a blinker, block, or glider and a number of generations, then press Enter to watch each generation, where a live cell with 2 or 3 live neighbors survives and a dead cell with exactly 3 comes to life.

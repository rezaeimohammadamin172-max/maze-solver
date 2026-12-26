# Maze Solver (Rust)

A console-based maze solver implemented in Rust using the Breadth-First Search (BFS) algorithm.

## Features

- Supports 7x7 mazes.
- Finds the shortest path from the start (S) to the end (E).
- Uses four movement directions: Up, Down, Left, and Right.
- Displays the maze using ASCII characters.
- Highlights the shortest path with green stars (*).
- Shows the shortest path length, movement directions, and cell coordinates.
- Includes a console menu for entering a maze or exiting the program.
- Validates user input and handles invalid maze rows.
- Detects missing or duplicate start and end positions.
- Reports when no valid path exists.

## Requirements

- Rust
- Cargo

No external libraries are required.

## How to Run

Open a terminal in the project directory and run:

```bash
cargo run
```

## Input Format

The maze must contain exactly 7 rows, with exactly 7 characters in each row.

The allowed characters are:

- `S` : Start position
- `E` : End position
- `#` : Wall
- `.` : Open cell

Do not use spaces between characters.

The maze must contain exactly one `S` and one `E`.

## Sample Input

```text
S.#....
.#.#.#.
.#...#.
.###.#.
.....#.
###.##.
......E
```

## Sample Output

```text
S . # . . . .
* # . # . # .
* # . . . # .
* # # # . # .
* * * * . # .
# # # * # # .
. . . * * * E

S = start    E = end    # = wall
. = open     * = path

Shortest path: 12 moves
Moves: D D D D R R R D D R R R
cells: (0, 0) (1, 0) (2, 0) (3, 0) (4, 0) (4, 1) (4, 2) (4, 3) (5, 3) (6, 3) (6, 4) (6, 5) (6, 6)
```

## Algorithm

The program uses Breadth-First Search (BFS) to find a shortest path between the start and end positions.

## Bonus Features Implemented

- 7x7 maze support (25 points).
- ASCII maze and path visualization (25 points).
- Console user interface with a main menu (20

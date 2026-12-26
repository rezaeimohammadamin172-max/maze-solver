//محمد امین رضایی
//پروژه هزارتو

use std::io::{self, Write};
const SIZE: usize = 7;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Cell {
    Wall,
    Open,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Position {
    row: usize,
    col: usize,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug)]
enum InputError {
    WrongLength,
    InvalidChar,
}
// ورودی کاربر می خواند
fn read_line_trimmed() -> Option<String> {
    let mut input = String::new();

    match io::stdin().read_line(&mut input) {
        Ok(0) => None,
        Ok(_) => Some(input.trim().to_string()),
        Err(_) => None,
    }
}
// ردیف ها را به دیوار یا باز تبدیل میکنه
fn parse_maze_row(line: &str) -> Result<Vec<Cell>, InputError> {
    if line.chars().count() != SIZE {
        return Err(InputError::WrongLength);
    }

    let mut cells: Vec<Cell> = Vec::new();

    for ch in line.chars() {
        match ch {
            '#' => cells.push(Cell::Wall),
            '.' | 'S' | 'E' => cells.push(Cell::Open),
            _ => return Err(InputError::InvalidChar),
        }
    }

    Ok(cells)
}
// maze را می خواند و نقاط را مشخص می کند
fn read_maze() -> Option<(Vec<Vec<Cell>>, Position, Position)> {
    loop {
        let mut maze: Vec<Vec<Cell>> = Vec::new();
        let mut start = Position { row: 0, col: 0 };
        let mut end = Position { row: 0, col: 0 };
        let mut start_count = 0;
        let mut end_count = 0;

        let mut row = 0;

        while row < SIZE {
            loop {
                print!(
                    "enter row {} (7 chars, # = wall, . = open, S = start, E = end): ",
                    row + 1
                );
                let _ = io::stdout().flush();
                let line = match read_line_trimmed() {
                    Some(value) => value,
                    None => return None,
                };

                match parse_maze_row(&line) {
                    Ok(cells) => {
                        let mut col = 0;

                        for ch in line.chars() {
                            if ch == 'S' {
                                start = Position { row, col };
                                start_count += 1;
                            }

                            if ch == 'E' {
                                end = Position { row, col };
                                end_count += 1;
                            }

                            col += 1;
                        }

                        maze.push(cells);
                        row += 1;
                        break;
                    }
                    Err(error) => match error {
                        InputError::WrongLength => {
                            println!(
                                "error: a row must have exactly {} characters try again",
                                SIZE
                            );
                        }
                        InputError::InvalidChar => {
                            println!("error: only #, ., S, and E are allowed try again");
                        }
                    },
                }
            }
        }

        if start_count == 0 {
            println!("error: the maze must contain one S. Please enter the maze again");
            continue;
        }

        if start_count > 1 {
            println!("error: the maze must contain only one S. Please enter the maze again");
            continue;
        }

        if end_count == 0 {
            println!("error: the maze must contain one E. Please enter the maze again");
            continue;
        }

        if end_count > 1 {
            println!("error: the maze must contain only one E. Please enter the maze again");
            continue;
        }

        return Some((maze, start, end));
    }
}
// مکان سلول بعدی
fn get_next_position(position: Position, direction: Direction) -> Option<Position> {
    let row = position.row as i32;
    let col = position.col as i32;

    let (new_row, new_col) = match direction {
        Direction::Up => (row - 1, col),
        Direction::Down => (row + 1, col),
        Direction::Left => (row, col - 1),
        Direction::Right => (row, col + 1),
    };

    if new_row < 0 || new_row >= SIZE as i32 || new_col < 0 || new_col >= SIZE as i32 {
        return None;
    }

    Some(Position {
        row: new_row as usize,
        col: new_col as usize,
    })
}
// یافت مسیر کوتاه
fn bfs(maze: &Vec<Vec<Cell>>, start: Position, end: Position) -> Option<Vec<Position>> {
    let mut visited = vec![vec![false; SIZE]; SIZE];
    let mut parent: Vec<Vec<Option<Position>>> = vec![vec![None; SIZE]; SIZE];
    let mut queue: Vec<Position> = Vec::new();
    let mut head = 0;

    queue.push(start);
    visited[start.row][start.col] = true;

    while head < queue.len() {
        let current = queue[head];
        head += 1;

        if current == end {
            break;
        }

        let directions = [
            Direction::Up,
            Direction::Down,
            Direction::Left,
            Direction::Right,
        ];

        for direction in directions {
            let next = match get_next_position(current, direction) {
                Some(position) => position,
                None => continue,
            };

            if maze[next.row][next.col] != Cell::Wall && visited[next.row][next.col] == false {
                visited[next.row][next.col] = true;
                parent[next.row][next.col] = Some(current);
                queue.push(next);
            }
        }
    }

    if visited[end.row][end.col] == false {
        return None;
    }

    let mut path: Vec<Position> = Vec::new();
    let mut current = end;

    path.push(current);

    while current != start {
        match parent[current.row][current.col] {
            Some(previous) => {
                current = previous;
                path.push(current);
            }
            None => return None,
        }
    }

    path.reverse();
    Some(path)
}

fn path_to_moves(path: &Vec<Position>) -> Vec<Direction> {
    let mut moves: Vec<Direction> = Vec::new();
    let mut i = 0;

    while i + 1 < path.len() {
        let current = path[i];
        let next = path[i + 1];

        if next.row + 1 == current.row {
            moves.push(Direction::Up);
        } else if next.row == current.row + 1 {
            moves.push(Direction::Down);
        } else if next.col + 1 == current.col {
            moves.push(Direction::Left);
        } else if next.col == current.col + 1 {
            moves.push(Direction::Right);
        }

        i += 1;
    }

    moves
}
//چاپ مسیر
fn print_maze(maze: &Vec<Vec<Cell>>, start: Position, end: Position, path: &Vec<Position>) {
    for row in 0..maze.len() {
        for col in 0..maze[row].len() {
            let position = Position { row, col };

            if position == start {
                print!("S ");
            } else if position == end {
                print!("E ");
            } else if maze[row][col] == Cell::Wall {
                print!("# ");
            } else {
                let mut is_path = false;

                for path_position in path {
                    if *path_position == position {
                        is_path = true;
                        break;
                    }
                }

                if is_path == true {
                    print!("\x1b[32m* \x1b[0m");
                } else {
                    print!(". ");
                }
            }
        }

        println!();
    }

    println!();
    println!("S = start    E = end    # = wall");
    println!(". = open     * = path");
}
// چاپ نتایج
fn print_result(
    maze: &Vec<Vec<Cell>>,
    start: Position,
    end: Position,
    path: Option<Vec<Position>>,
) {
    match path {
        Some(path) => {
            print_maze(maze, start, end, &path);
            let moves = path_to_moves(&path);

            println!("Shortest path: {} moves", moves.len());
            print!("Moves: ");

            for direction in moves {
                match direction {
                    Direction::Up => print!("U "),
                    Direction::Down => print!("D "),
                    Direction::Left => print!("L "),
                    Direction::Right => print!("R "),
                }
            }

            println!();
            print!("cells: ");

            for position in path {
                print!("({}, {}) ", position.row, position.col);
            }

            println!();
        }
        None => {
            println!("no path found");
        }
    }
}

fn ask_again() -> Option<bool> {
    loop {
        println!("Run again? (y/n): ");

        let answer = match read_line_trimmed() {
            Some(value) => value,
            None => return None,
        };

        if answer == "y" {
            return Some(true);
        } else if answer == "n" {
            return Some(false);
        } else {
            println!("error: please answer y or n. Try again.");
        }
    }
}
// رابط کاربری کنسولی
fn main_menu() -> Option<bool> {
    loop {
        println!();
        println!("================================");
        println!("       MAZE SOLVER (BFS)");
        println!("================================");

        println!("1. enter a maze");
        println!("2. exit");

        print!("your choice: ");
        let _ = io::stdout().flush();

        let choice = match read_line_trimmed() {
            Some(value) => value,
            None => return None,
        };

        if choice == "1" {
            return Some(true);
        } else if choice == "2" {
            return Some(false);
        } else {
            println!("invalid choice. Please enter 1 or 2.");
        }
    }
}
//تابع اصلی
fn main() {
    loop {
        match main_menu() {
            Some(true) => {
                let (maze, start, end) = match read_maze() {
                    Some(value) => value,
                    None => {
                        println!("input closed");
                        break;
                    }
                };

                let path = bfs(&maze, start, end);

                print_result(&maze, start, end, path);
            }

            Some(false) => {
                println!("goodbye");
                break;
            }

            None => {
                println!("input closed");
                break;
            }
        }
    }
}

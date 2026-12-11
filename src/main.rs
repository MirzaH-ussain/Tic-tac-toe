use std::io::{self, Write};
use rand::RngExt;

fn main() {
    grid();
    let mut grid: [&str; 9] = ["0", "1", "2", "3", "4", "5", "6", "7", "8"];
    loop{
        let pos: usize = prompt();
        let mut values: Vec<usize> = update_grid(&mut grid, "X", pos);
        let bot_pos: usize = bot_move(values);
        if bot_pos == 9{
            break;
        }
        values = update_grid(&mut grid, "O", bot_pos);
        
        let win_check: i32 = win_check(grid);
        if win_check == 1{
            break;
        }
        if values.len() == 0{
            println!("Game over:\nIt's a tie.");
            break;
        }

    }   
}
fn win_check(grid: [&str; 9])-> i32{
    let winning_idx: [[usize; 3]; 8] = [
        [0, 1, 2],
        [0, 3, 6],
        [0, 4, 8],
        [1, 4, 7],
        [2, 5, 8],
        [2, 4, 6],
        [3, 4, 5],
        [6, 7, 8]
    ];

    for row in 0..winning_idx.len(){
        let [p1, p2, p3]: [usize; 3] = winning_idx[row];
        if (grid[p1] == "X" && grid[p2] == "X" && grid[p3] == "X")
            ||
            (grid[p1] == "O" && grid[p2] == "O" && grid[p3] == "O")
        {
            println!("Game over:");
            println!("{} Wins", grid[p1]);
            return 1;
        }
    }
    0
}
fn bot_move(values: Vec<usize>)-> usize{
    if values.len() != 0{
    let mut rng = rand::rng();
    let val: usize = rng.random_range(0..values.len());
    return values[val]
    }
    9
}
fn prompt()-> usize{
    print!("Which cell do you want to play in: ");
    io::stdout().flush().unwrap();
    let mut user_move: String = String::new();
    io::stdin()
    .read_line(&mut user_move)
    .expect("Incorrect cell");

    let pos: usize = user_move.trim()
                        .parse()
                        .unwrap();
    pos
}

fn grid(){
    println!("  0  |  1  |   2 ");
    println!("__________________");
    println!("  3  |  4  |   5 ");
    println!("__________________");
    println!("  6  |  7  |   8 ");
    println!("");
}

fn update_grid<'a>(grid: &mut [&'a str; 9], move_played: &'a str, pos: usize)-> Vec<usize>{
    if grid[pos] != "X" || grid[pos] != "O"{
        grid[pos] = move_played;
        show_grid(*grid);
    }
    let mut values:Vec<usize> = Vec::new();
    for i in 0..grid.len(){
        if grid[i] != "X" && grid[i] != "O"{
            values.push(i);
        }
    }
    values
}

fn show_grid(grid: [&str; 9]){
    println!();
    println!();
    println!(
    " {}  | {}  |  {} ",
    if grid[0] == "X" || grid[0] == "O" { grid[0] } else { " " },
    if grid[1] == "X" || grid[1] == "O" { grid[1] } else { " " },
    if grid[2] == "X" || grid[2] == "O" { grid[2] } else { " " }
);
    println!("__________________");
    println!(
    " {}  | {}  |  {} ",
    if grid[3] == "X" || grid[3] == "O" { grid[3] } else { " " },
    if grid[4] == "X" || grid[4] == "O" { grid[4] } else { " " },
    if grid[5] == "X" || grid[5] == "O" { grid[5] } else { " " }
);
    println!("__________________");
    println!(
    " {}  | {}  |  {} ",
    if grid[6] == "X" || grid[6] == "O" { grid[6] } else { " " },
    if grid[7] == "X" || grid[7] == "O" { grid[7] } else { " " },
    if grid[8] == "X" || grid[8] == "O" { grid[8] } else { " " }
);
    println!();
}


// FIx the overwriting errors
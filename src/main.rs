use std::io::{self, Write};
use rand::RngExt;

fn main() {
    grid();
    let mut grid: [&str; 9] = ["0", "1", "2", "3", "4", "5", "6", "7", "8"];
    loop{
        let pos: usize = prompt();
        let mut values: Vec<usize> = update_grid(&mut grid, "X", pos);
        let bot_pos: usize = bot_move(values);
        values = update_grid(&mut grid, "O", bot_pos);
        
        if values.len() == 0{
            break;
        }
    }   
}

fn bot_move(values: Vec<usize>)-> usize{
    if values.len() != 0{
    let mut rng = rand::rng();
    let val: usize = rng.random_range(0..values.len());
    return values[val]
    }
    0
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
    println!(" {}  | {}  |  {} ", grid[0], grid[1], grid[2]);
    println!("__________________");
    println!(" {}  | {}  |  {} ", grid[3], grid[4], grid[5]);
    println!("__________________");
    println!(" {}  | {}  |  {} ", grid[6], grid[7], grid[8]);
    println!();
}

use crossterm::{
    cursor::MoveTo, 
    event::{self, Event, KeyCode}, 
    execute, 
    terminal::{Clear, ClearType, disable_raw_mode, enable_raw_mode},
};

use std::{
    io::{self, Write},
    thread,
    time::Duration,
};

use rand::RngExt;

enum Direction {
    Up,
    Down,
    Right,
    Left,
}

fn main() -> io::Result<()> {
    let width = 20;
    let height = 20;

    let mut snake = vec![(5, 5), (4, 5), (3, 5)];
    let mut direction = Direction::Right;

    let mut rng = rand::rng();
    let mut food: (i32, i32) = (
        rng.random_range(0..width) as i32,
        rng.random_range(0..height) as i32,
    );

    enable_raw_mode()?;

    loop {
        clear_screen()?;

        
        for y in 0..height {
            for x in 0..width {
                if snake.contains(&(x, y)) {
                    print!("■ ");
                } else if (x,y) == food {
                    print!("● ");
                }  else {
                    print!(". "); 
                }
            }
            print!("\r\n");
        }
        print!("Score: {}\r\n", snake.len()-3);
        io::stdout().flush()?;
        
        if event::poll(Duration::from_millis(0))? {
            if let Event::Key(key) = event::read()? {
                direction = match key.code {
                    KeyCode::Char('q') => break,

                    KeyCode::Up if !matches!(direction, Direction::Down) => Direction::Up,
                    KeyCode::Down if !matches!(direction, Direction::Up) => Direction::Down,
                    KeyCode::Left if !matches!(direction, Direction::Right) => Direction::Left,
                    KeyCode::Right if !matches!(direction, Direction::Left) => Direction::Right,

                    _ => direction,
                };
            }
        }

        
        let head = snake[0];
        let new_head = match direction {
            Direction::Right => (head.0 + 1, head.1),
            Direction::Left => (head.0 - 1, head.1),
            Direction::Up => (head.0, head.1 - 1),
            Direction::Down => (head.0, head.1 + 1),
        };

        if new_head.0 >= width || new_head.1 >= height || new_head.0 < 0 || new_head.1 < 0 {
            break;
        };

        if snake.contains(&(new_head)){
            break;
        };

        snake.insert(0, new_head);

        if new_head == food {
            food = (
                rng.random_range(0..width) as i32,
                rng.random_range(0..height) as i32,
            )
        } else {
            snake.pop();
        }
        thread::sleep(Duration::from_millis(150));

       
    }

    disable_raw_mode()?;

    clear_screen()?;

    println!("Score: {}", snake.len()-3);

    println!(" 



  ░██████                                             ░██████                                     ░██ 
 ░██   ░██                                           ░██   ░██                                    ░██ 
░██         ░██████   ░█████████████   ░███████     ░██     ░██ ░██    ░██  ░███████  ░██░████    ░██ 
░██  █████       ░██  ░██   ░██   ░██ ░██    ░██    ░██     ░██ ░██    ░██ ░██    ░██ ░███        ░██ 
░██     ██  ░███████  ░██   ░██   ░██ ░█████████    ░██     ░██  ░██  ░██  ░█████████ ░██         ░██ 
 ░██  ░███ ░██   ░██  ░██   ░██   ░██ ░██            ░██   ░██    ░██░██   ░██        ░██             
  ░█████░█  ░█████░██ ░██   ░██   ░██  ░███████       ░██████      ░███     ░███████  ░██         ░██ 
                                                                                                      



                                                                                                      
                                                                                                      ");
    Ok(())
}

fn clear_screen() -> io::Result<()> {
    execute!(io::stdout(), Clear(ClearType::All), MoveTo(0,0),)?;
    Ok(())
}

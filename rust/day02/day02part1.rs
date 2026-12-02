use std::fs::File;
use std::io::BufRead;
use std::io::BufReader;

fn distance_next_r(next: char) -> u32 {
    let distance = match next {
        'r' => 6,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Invalid character: {}", next),
    };
    distance
}

fn distance_next_o(next: char) -> u32 {
    let distance = match next {
        'r' => 5,
        'o' => 6,
        'y' => 1,
        'g' => 2,
        'b' => 3,
        'v' => 4,
        _ => panic!("Invalid character: {}", next),
    };
    distance
}

fn distance_next_y(next: char) -> u32 {
    let distance = match next {
        'r' => 4,
        'o' => 5,
        'y' => 6,
        'g' => 1,
        'b' => 2,
        'v' => 3,
        _ => panic!("Invalid character: {}", next),
    };
    distance
}

fn distance_next_g(next: char) -> u32 {
    let distance = match next {
        'r' => 3,
        'o' => 4,
        'y' => 5,
        'g' => 6,
        'b' => 1,
        'v' => 2,
        _ => panic!("Invalid character: {}", next),
    };
    distance
}

fn distance_next_b(next: char) -> u32 {
    let distance = match next {
        'r' => 2,
        'o' => 3,
        'y' => 4,
        'g' => 5,
        'b' => 6,
        'v' => 1,
        _ => panic!("Invalid character: {}", next),
    };
    distance
}

fn distance_next_v(next: char) -> u32 {
    let distance = match next {
        'r' => 1,
        'o' => 2,
        'y' => 3,
        'g' => 4,
        'b' => 5,
        'v' => 6,
        _ => panic!("Invalid character: {}", next),
    };
    distance
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let f = File::open("rust/day02/input")?;

    let mut reader = BufReader::new(f);
    let mut buf = String::new();

    reader.read_line(&mut buf)?;

    let mut distance: u32 = 0;
    let mut current = 'r';

    for c in buf.chars() {
        distance += match current {
            'r' => distance_next_r(c),
            'o' => distance_next_o(c),
            'y' => distance_next_y(c),
            'g' => distance_next_g(c),
            'b' => distance_next_b(c),
            'v' => distance_next_v(c),
            _ => panic!("Invalid character: {}", c),
        };
        current = c;
    }

    println!("Total distance: {}", distance);

    Ok(())
}

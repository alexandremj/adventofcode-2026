use std::fs::File;
use std::io::BufRead;
use std::io::BufReader;

struct Count {
    r: u32,
    o: u32,
    y: u32,
    g: u32,
    b: u32,
    v: u32,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let f = File::open("rust/day02/input")?;

    let mut reader = BufReader::new(f);
    let mut buf = String::new();

    reader.read_line(&mut buf)?;

    let mut count = Count {
        r: 0,
        o: 0,
        y: 0,
        g: 0,
        b: 0,
        v: 0,
    };

    for c in buf.chars() {
        match c {
            'r' => count.r += 1,
            'o' => count.o += 1,
            'y' => count.y += 1,
            'g' => count.g += 1,
            'b' => count.b += 1,
            'v' => count.v += 1,
            _ => panic!("Invalid character: {}", c),
        };
    }

    let mut optimal_distance = 0;

    if count.r > 0 {
        optimal_distance += (count.r - 1) * 6 + 5;
    }
    if count.o > 0 {
        optimal_distance += (count.o - 1) * 6 + 5;
    }
    if count.y > 0 {
        optimal_distance += (count.y - 1) * 6 + 5;
    }
    if count.g > 0 {
        optimal_distance += (count.g - 1) * 6 + 5;
    }
    if count.b > 0 {
        optimal_distance += (count.b - 1) * 6 + 5;
    }
    if count.v > 0 {
        optimal_distance += (count.v - 1) * 6 + 5;
    }

    println!("Total distance: {}", optimal_distance);
    Ok(())
}

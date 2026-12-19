use std::{fs::File, io::{self, BufRead}, path::Path};


pub fn get_first_film() -> String {
    if let Ok(lines) = read_lines("C:/Users/willi/Documents/Git Clones/FilmTracker/film-data.txt") {
        let line = lines.map_while(Result::ok).next();
        match line {
            Some(inner) => inner,
            None => String::from("None"),
        }
    } else {
        // let path = Path::new("./film_data.txt");
        // match path.to_str() {
        //     Some(inner) => inner.into(),
        //     None => String::from("none"),
        // }
        return String::from("error");
    }
}

fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where P: AsRef<Path>, {
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}

fn main() {
    println!("{}", get_first_film());
}
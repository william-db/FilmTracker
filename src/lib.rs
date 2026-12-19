use std::{fs::File, io::{self, BufRead}};

use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    pub fn alert(s: &str);
}

#[wasm_bindgen]
pub fn greet(name: &str) {
    alert(&format!("Hello, {}!", name));
}

#[wasm_bindgen]
pub fn get_first_film() -> String {
    if let Ok(lines) = read_lines_of_film_data() {
        let line = lines.map_while(Result::ok).next();
        match line {
            Some(inner) => inner,
            None => String::from("none"),
        }
    } else {
        return String::from("error");
    }
}

fn read_lines_of_film_data() -> io::Result<io::Lines<io::BufReader<File>>> {
    let file = File::open("./film-data.txt")?;
    Ok(io::BufReader::new(file).lines())
}
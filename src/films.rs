use js_sys::Math::random;
use wasm_bindgen::prelude::*;
#[wasm_bindgen(getter_with_clone)]
pub struct Film {
    pub id: i32,
    pub title: String,
    pub year: i32,
    pub director: String,
    pub description: String,
    pub rating: i32,
}

pub fn get_film_data() -> Vec<String> {
    return std::include_str!(".././film-data.txt") // Get file as string
        .to_string() // Change to correct type
        .split("\n") // Split file along newlines
        .map(|v| v.to_string()) // Change to correct type
        .collect(); // Collect into Vec<String>
}

pub fn data_to_films(data: Vec<String>) -> Vec<Film> {
    let mut out: Vec<Film> = Vec::new();
    let mut i = 0;
    for film_str in data {
        i = i + 1;
        let film_vec: Vec<&str> = film_str.split(";").collect();
        if film_vec.len() < 4 {
            panic!("Film lacks enough data");
        }
        let film_obj: Film = Film {
            id: i,
            title: film_vec[0].trim().to_string(),
            year: film_vec[1].trim().parse().unwrap(),
            director: film_vec[2].trim().to_string(),
            description: film_vec[3].trim().to_string(),
            rating: ((random() * 5.0).floor() + 1.0) as i32,
        };
        out.push(film_obj);
    }
    return out;
}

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

impl Clone for Film {
    fn clone(&self) -> Self {
        return Film {
            id: self.id,
            title: self.title.clone(),
            year: self.year,
            director: self.director.clone(),
            description: self.description.clone(),
            rating: self.rating,
        };
    }
}

#[wasm_bindgen(getter_with_clone)]
pub struct FilmList {
    pub films: Vec<Film>,
    pub order: Vec<i32>,
}

pub fn get_film_data() -> Vec<String> {
    return std::include_str!(".././film-data.txt") // Get file as string
        .to_string() // Change to correct type
        .split("\n") // Split file along newlines
        .map(|v| v.to_string()) // Change to correct type
        .collect(); // Collect into Vec<String>
}

pub fn data_to_films(data: Vec<String>) -> FilmList {
    let mut films: Vec<Film> = Vec::new();
    let mut order: Vec<i32> = Vec::new();
    let mut idx = 0;
    for film_str in data {
        idx = idx + 1;
        let film_id = idx;
        let film_vec: Vec<&str> = film_str.split(";").collect();
        if film_vec.len() < 4 {
            panic!("Film lacks enough data");
        }
        let film_obj: Film = Film {
            id: film_id,
            title: film_vec[0].trim().to_string(),
            year: film_vec[1].trim().parse().unwrap(),
            director: film_vec[2].trim().to_string(),
            description: film_vec[3].trim().to_string(),
            rating: ((random() * 5.0).floor() + 1.0) as i32,
        };
        films.push(film_obj);
        order.push(film_id);
    }
    return FilmList { films, order };
}

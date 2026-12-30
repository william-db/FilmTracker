use crate::film_html::*;
use js_sys::Error;
use std::collections::HashMap;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(getter_with_clone)]
pub struct Film {
    pub id: i32,
    pub title: String,
    pub year: i32,
    pub director: String,
    pub description: String,
    pub rating: i32,
    pub favorite: bool,
    pub watched: bool,
}

impl Film {
    fn new(film_vec: Vec<&str>, film_id: i32) -> Film {
        Film {
            id: film_id,
            title: film_vec[0].trim().to_string(),
            year: film_vec[1].trim().parse().unwrap(),
            director: film_vec[2].trim().to_string(),
            description: film_vec[3].trim().to_string(),
            rating: 0,
            favorite: false,
            watched: false,
        }
    }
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
            favorite: self.favorite,
            watched: self.watched,
        };
    }
}

#[wasm_bindgen(getter_with_clone)]
pub struct FilmList {
    pub films: Vec<Film>,
    pub order: Vec<i32>,
}

#[wasm_bindgen]
impl FilmList {
    pub fn set_rating(&mut self, film_id: i32, rating: i32) {
        for film in self.films.iter_mut() {
            if film.id == film_id {
                film.rating = rating;
                break;
            }
        }
    }

    pub fn set_favorite(&mut self, film_id: i32, favorite: bool) {
        for film in self.films.iter_mut() {
            if film.id == film_id {
                film.favorite = favorite;
                break;
            }
        }
    }

    pub fn set_watched(&mut self, film_id: i32, watched: bool) {
        for film in self.films.iter_mut() {
            if film.id == film_id {
                film.watched = watched;
                break;
            }
        }
    }

    pub fn sort(&mut self, attribute: &str) -> Result<(), JsValue> {
        match attribute {
            "rating" => self.films.sort_by(|a, b| a.rating.cmp(&b.rating)),
            "title" => self.films.sort_by(|a, b| b.title.cmp(&a.title)),
            "year" => self.films.sort_by(|a, b| b.year.cmp(&a.year)),
            "order" => {
                let mut ordering_map: HashMap<i32, i32> = HashMap::new();
                for i in 0..self.order.len() {
                    ordering_map.insert(self.order[i], i as i32);
                }
                self.films
                    .sort_by(|a, b| ordering_map[&b.id].cmp(&ordering_map[&a.id]))
            }
            _ => {
                return Result::Err(
                    Error::new(format!("Unable to sort by attribute: '{}'", attribute).as_str())
                        .into(),
                );
            }
        }
        sort_film_elements(&self)?;
        Ok(())
    }
}

pub fn get_film_data() -> Vec<String> {
    return std::include_str!(".././film-data.txt")
        .to_string()
        .split("\n")
        .map(|v| v.to_string())
        .collect();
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
        let film_obj: Film = Film::new(film_vec, film_id);
        films.push(film_obj);
        order.push(film_id);
    }
    return FilmList { films, order };
}

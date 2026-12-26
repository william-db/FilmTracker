mod film;
mod film_html;

use std::collections::HashMap;

use film::*;
use film_html::*;
use js_sys::Error;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    fn log(s: &str);
}

#[wasm_bindgen]
pub fn load_film_list() -> Result<FilmList, JsValue> {
    let list = data_to_films(get_film_data());
    for film in &list.films {
        create_film(film)?;
    }
    Ok(list)
}

#[wasm_bindgen]
pub fn change_rating(
    mut list: FilmList,
    film_id: i32,
    new_rating: i32,
) -> Result<FilmList, JsValue> {
    for film in list.films.iter_mut() {
        if film.id == film_id {
            film.rating = new_rating + 1;
        }
    }
    Ok(list)
}

#[wasm_bindgen]
pub fn sort(mut list: FilmList, attribute: &str) -> Result<FilmList, JsValue> {
    match attribute {
        "rating" => list.films.sort_by(|a, b| a.rating.cmp(&b.rating)),
        "title" => list.films.sort_by(|a, b| b.title.cmp(&a.title)),
        "order" => {
            let mut ordering_map: HashMap<i32, i32> = HashMap::new();
            for i in 0..list.order.len() {
                ordering_map.insert(list.order[i], i as i32);
            }
            list.films
                .sort_by(|a, b| ordering_map[&b.id].cmp(&ordering_map[&a.id]))
        }
        _ => {
            return Result::Err(
                Error::new(format!("Unable to sort by attribute: '{}'", attribute).as_str()).into(),
            );
        }
    }
    sort_film_elements(&list)?;
    Ok(list)
}

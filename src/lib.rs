mod film;
mod film_html;

use film::*;
use film_html::*;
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

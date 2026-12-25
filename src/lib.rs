use wasm_bindgen::prelude::*;
use web_sys::Element;
mod films;
use crate::films::{Film, data_to_films, get_film_data};

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    fn log(s: &str);
}

#[wasm_bindgen]
pub fn load_film_list() -> Result<Vec<Film>, JsValue> {
    let films = data_to_films(get_film_data());
    for film in &films {
        create_film(film)?;
    }
    Ok(films)
}

#[wasm_bindgen]
pub fn change_rating(
    mut films: Vec<Film>,
    film_id: i32,
    new_rating: i32,
) -> Result<Vec<Film>, JsValue> {
    for film in films.iter_mut() {
        if film.id == film_id {
            film.rating = new_rating + 1;
        }
    }
    Ok(films)
}

#[wasm_bindgen]
pub fn sort(mut films: Vec<Film>) -> Result<Vec<Film>, JsValue> {
    films.sort_by(|a, b| b.rating.cmp(&a.rating));
    let window = web_sys::window().expect("no global `window` exists");
    let document = window.document().expect("should have a document on window");
    let list = document
        .get_elements_by_class_name("film-list")
        .item(0)
        .expect("body should have list");
    for film in films.iter_mut() {
        for i in 0..list.children().length() {
            let list_elem = list.children().item(i).expect("msg");
            if list_elem.get_attribute("data-film-id") == Some(film.id.to_string()) {
                list.append_child(&list_elem)?;
            }
        }
    }
    Ok(films)
}

fn create_film(film: &Film) -> Result<(), JsValue> {
    // Use `web_sys`'s global `window` function to get a handle on the global
    // window object.
    let window = web_sys::window().expect("no global `window` exists");
    let document = window.document().expect("should have a document on window");
    let list = document
        .get_elements_by_class_name("film-list")
        .item(0)
        .expect("body should have list");

    // Add elemnts for the film information
    let title_box = create_div(&document, "film-title", None)?;
    title_box.set_inner_html(film.title.as_str());
    title_box.set_attribute("data-film-id", &film.id.to_string().as_str())?;
    let year_box = create_div(&document, "film-year", None)?;
    year_box.set_inner_html(format!("({})", film.year).as_str());
    year_box.set_attribute("data-film-id", &film.id.to_string().as_str())?;
    let director_box = create_div(&document, "film-dir", None)?;
    director_box.set_inner_html(format!("dir. {}", film.director).as_str());
    director_box.set_attribute("data-film-id", &film.id.to_string().as_str())?;
    let desc_box = create_div(&document, "film-desc", None)?;
    desc_box.set_inner_html(film.description.as_str());
    desc_box.set_attribute("data-film-id", &film.id.to_string().as_str())?;
    let info_box = create_div(
        &document,
        "film-info",
        Some(vec![title_box, year_box, director_box, desc_box]),
    )?;
    info_box.set_attribute("data-film-id", &film.id.to_string().as_str())?;

    // Create all the stars
    let mut stars: Vec<Element> = Vec::new();
    for i in 1..6 {
        stars.push(document.create_element("img")?);
        stars
            .last()
            .expect("hmm?")
            .set_attribute("src", "/imgs\\star.png")?;
        stars.last().expect("hmm?").set_class_name("film-star");
        stars
            .last()
            .expect("hmm?")
            .set_attribute("data-star-index", (i - 1).to_string().as_str())?;
        stars
            .last()
            .expect("hmm?")
            .set_attribute("data-film-id", &film.id.to_string().as_str())?;
        if i <= film.rating {
            stars
                .last()
                .expect("hmm?")
                .class_list()
                .add_1("film-star-filled")?;
        }
    }
    let star_wrapper = create_div(&document, "film-stars", Some(stars))?;
    star_wrapper.set_attribute("data-film-id", &film.id.to_string().as_str())?;
    let personal = create_div(&document, "film-personal", Some(vec![star_wrapper]))?;
    personal.set_attribute("data-film-id", &film.id.to_string().as_str())?;

    // Wrap all the details
    let details = create_div(&document, "film-details", Some(vec![info_box, personal]))?;
    details.set_attribute("data-film-id", &film.id.to_string().as_str())?;

    // Create the poster
    let poster_img = document.create_element("img")?;
    poster_img.set_attribute("data-film-id", &film.id.to_string().as_str())?;
    poster_img.set_attribute(
        "src",
        format!("/imgs\\{}.jpg", film.title.replace(" ", "_")).as_str(),
    )?;
    let poster = create_div(&document, "film-poster-wrapper", Some(vec![poster_img]))?;
    poster.set_attribute("data-film-id", &film.id.to_string().as_str())?;

    // Wrap all the poster and details together
    let wrapper = create_div(&document, "film-wrapper", Some(vec![poster, details]))?;
    wrapper.set_attribute("data-film-id", &film.id.to_string().as_str())?;
    list.append_child(&wrapper)?;

    Ok(())
}

fn create_div(
    document: &web_sys::Document,
    elem_class: &str,
    children: Option<Vec<Element>>,
) -> Result<Element, JsValue> {
    // Create a div
    let new_div = document.create_element("div")?;
    // Add a class
    new_div.set_class_name(elem_class);
    // Append any children
    if let Some(vector) = children {
        for child in vector {
            new_div.append_child(&child)?;
        }
    }
    return Ok(new_div);
}

use js_sys::Function;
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
pub fn load_film_list() -> Result<(), JsValue> {
    let films = data_to_films(get_film_data());
    for film in films {
        create_film(film)?;
    }
    Ok(())
}

fn create_film(film: Film) -> Result<(), JsValue> {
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
    let year_box = create_div(&document, "film-year", None)?;
    year_box.set_inner_html(format!("({})", film.year).as_str());
    let director_box = create_div(&document, "film-dir", None)?;
    director_box.set_inner_html(format!("dir. {}", film.director).as_str());
    let desc_box = create_div(&document, "film-desc", None)?;
    desc_box.set_inner_html(film.description.as_str());
    let info_box = create_div(
        &document,
        "film-info",
        Some(vec![title_box, year_box, director_box, desc_box]),
    )?;

    // Create all the stars
    let mut stars: Vec<Element> = Vec::new();
    for i in 1..6 {
        stars.push(document.create_element("img")?);
        stars
            .last()
            .expect("hmm?")
            .set_attribute("src", "/imgs\\star.png")?;
        stars.last().expect("hmm?").set_class_name("film-star");
        // stars
        //     .last()
        //     .expect("hmm?")
        //     .add_event_listener_with_callback(
        //         "click",
        //         &Function::new_no_args("load_film_list()"),
        //     )?;
        if i <= film.rating {
            stars
                .last()
                .expect("hmm?")
                .class_list()
                .add_1("film-star-filled")?;
        }
    }
    let star_wrapper = create_div(&document, "film-stars", Some(stars))?;
    let personal = create_div(&document, "film-personal", Some(vec![star_wrapper]))?;

    // Wrap all the details
    let details = create_div(&document, "film-details", Some(vec![info_box, personal]))?;

    // Create the poster
    let poster_img = document.create_element("img")?;
    poster_img.set_attribute(
        "src",
        format!("/imgs\\{}.jpg", film.title.replace(" ", "_")).as_str(),
    )?;
    let poster = create_div(&document, "film-poster-wrapper", Some(vec![poster_img]))?;

    // Wrap all the poster and details together
    let wrapper = create_div(&document, "film-wrapper", Some(vec![poster, details]))?;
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

fn change_rating() {}

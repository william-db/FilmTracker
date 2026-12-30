use crate::film::*;
use wasm_bindgen::prelude::*;
use web_sys::Element;

pub fn sort_film_elements(film_list: &FilmList) -> Result<(), JsValue> {
    let window = web_sys::window().expect("no global `window` exists");
    let document = window.document().expect("should have a document on window");
    let list = document
        .get_elements_by_class_name("film-list")
        .item(0)
        .expect("body should have list");
    for film in film_list.films.iter().rev() {
        let list_elem = list
            .query_selector(format!["[data-film-id='{}']", film.id].as_str())?
            .expect("msg");
        list.append_child(&list_elem)?;
    }
    Ok(())
}

pub fn create_film(film: &Film) -> Result<(), JsValue> {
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

    // Create statuses
    let watched = document.create_element("img")?;
    watched.set_attribute("src", "/imgs\\eye.png")?;
    watched.set_attribute("data-film-id", &film.id.to_string().as_str())?;
    watched.set_class_name("film-watched");
    let favorited = document.create_element("img")?;
    favorited.set_attribute("src", "/imgs\\heart.png")?;
    favorited.set_attribute("data-film-id", &film.id.to_string().as_str())?;
    favorited.set_class_name("film-favorite");
    let status_wrapper = create_div(&document, "film_statuses", Some(vec![watched, favorited]))?;
    status_wrapper.set_attribute("data-film-id", &film.id.to_string().as_str())?;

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
                .add_1("icon-filled")?;
        }
    }
    let star_wrapper = create_div(&document, "film-stars", Some(stars))?;
    star_wrapper.set_attribute("data-film-id", &film.id.to_string().as_str())?;
    let personal = create_div(
        &document,
        "film-personal",
        Some(vec![status_wrapper, star_wrapper]),
    )?;
    personal.set_attribute("data-film-id", &film.id.to_string().as_str())?;

    // Wrap all the details
    let details = create_div(&document, "film-details", Some(vec![info_box, personal]))?;
    details.set_attribute("data-film-id", &film.id.to_string().as_str())?;

    // Create the poster
    let poster_img = document.create_element("img")?;
    poster_img.set_attribute("data-film-id", &film.id.to_string().as_str())?;
    poster_img.set_attribute(
        "src",
        format!(
            "/imgs/posters\\{}.jpg",
            film.title.replace(" ", "_").replace(":", "")
        )
        .as_str(),
    )?;
    let poster = create_div(&document, "film-poster-wrapper", Some(vec![poster_img]))?;
    poster.set_attribute("data-film-id", &film.id.to_string().as_str())?;

    // Create number label
    let num_label = create_div(&document, "film-pos-label", Some(vec![]))?;
    num_label.set_inner_html(&film.id.to_string().as_str());
    num_label.set_attribute("data-film-id", &film.id.to_string().as_str())?;

    // Wrap all the poster and details together
    let wrapper = create_div(
        &document,
        "film-wrapper",
        Some(vec![poster, details, num_label]),
    )?;
    wrapper.set_attribute("data-film-id", &film.id.to_string().as_str())?;
    list.append_child(&wrapper)?;

    Ok(())
}

pub fn create_div(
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

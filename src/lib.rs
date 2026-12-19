use std::{
    fs::File,
    io::{self, BufRead},
};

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

// Called by our JS entry point to run the example
#[wasm_bindgen]
pub fn add_tile_film(title: &str) -> Result<(), JsValue> {
    // Use `web_sys`'s global `window` function to get a handle on the global
    // window object.
    let window = web_sys::window().expect("no global `window` exists");
    let document = window.document().expect("should have a document on window");
    let list = document.get_element_by_id("film-list").expect("body should have list");

    // Manufacture the element we're gonna append
    let title_box = create_div(&document, "film-title", Some(vec![]))?;
    title_box.set_inner_html(title);
    let details = create_div(&document, "film-details", Some(vec![title_box]))?;
    let poster_img = document.create_element("img")?;
    poster_img.set_attribute("src", format!("imgs\\{}.jpg", title.to_string().replace(" ", "_")).as_str())?;
    let poster = create_div(&document, "film-poster-wrapper", Some(vec![poster_img]))?;
    let wrapper = create_div(&document, "film-wrapper", Some(vec![poster, details]))?;

    list.append_child(&wrapper)?;

    Ok(())
}

fn create_div(
    document: &web_sys::Document,
    elem_class: &str,
    children: Option<Vec<web_sys::Element>>,
) -> Result<web_sys::Element, JsValue> {
    let new_div = document.create_element("div");
    if let Ok(elem) = new_div {
        elem.set_class_name(elem_class);
        if let Some(vector) = children {
            for child in vector {
                elem.append_child(&child)?;
            }
        }
        return Ok(elem);
    } else {
        return new_div;
    }
}

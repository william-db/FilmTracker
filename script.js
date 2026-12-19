import init from "./pkg/film_tracker.js"
import * as lib from "./pkg/film_tracker.js"

init().then(() => {
    add_tile_film("Cléo de 5 à 7")
    lib.add_tile_film("Cléo de 5 à 7")
    // alert(lib.get_first_film());
});

function add_large_list_film(title) {
    let list = document.getElementById("film-list");
    let title_wrapper = createDiv("film-title");
    title_wrapper.append(title);
    let year = createDiv("film-year");
    let director = createDiv("film-dir");
    let description = createDiv("film-desc");
    let details = createDiv("film-details", "", [title_wrapper, year, director, description]);
    let poster_img = document.createElement("img");
    poster_img.setAttribute("src", "imgs\\" + title.replaceAll(" ", "_") + ".jpg");
    let poster = createDiv("film-poster-wrapper", "", [poster_img])
    let stars = new Array(5);
    for (let i = 0; i < 5; i++) {
        stars[i] = document.createElement("img");
        stars[i].setAttribute("src", "imgs\\star.png");
    }
    let star_wrapper = createDiv("film-stars", "", stars);
    let personal = createDiv("film-personal", "", [star_wrapper]);
    let wrapper = createDiv("film-wrapper", "", [poster, details, personal]);
    let box = createDiv("film-box", "", [wrapper]);
    list.appendChild(box);
}

function add_tile_film(title) {
    let list = document.getElementById("film-list");
    let title_wrapper = createDiv("film-title");
    title_wrapper.append(title);
    let year = createDiv("film-year");
    let director = createDiv("film-dir");
    let stars = new Array(5);
    for (let i = 0; i < 5; i++) {
        stars[i] = document.createElement("img");
        stars[i].setAttribute("src", "imgs\\star.png");
    }
    let star_wrapper = createDiv("film-stars", "", stars);
    let details = createDiv("film-details", "", [title_wrapper, year, director, star_wrapper]);
    let poster_img = document.createElement("img");
    poster_img.setAttribute("src", "imgs\\" + title.replaceAll(" ", "_") + ".jpg");
    let poster = createDiv("film-poster-wrapper", "", [poster_img])

    let wrapper = createDiv("film-wrapper", "", [poster, details]);
    list.appendChild(wrapper);
}

function createDiv(elem_class = "", elem_id = "", children = []) {
    let new_div = document.createElement("div");
    new_div.setAttribute("class", elem_class);
    if (elem_id != "") {
        new_div.setAttribute("id", elem_id);
    }
    children.forEach(child => {
        new_div.append(child);
    });
    return new_div;
}
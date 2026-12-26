import init from "../pkg/film_tracker.js";
import * as lib from "../pkg/film_tracker.js";
init().then(() => {
    let films = lib.load_film_list();
    const details_list = document.getElementsByClassName("film-details");
    for (let i = 0; i < details_list.length; i++) {
        details_list.item(i).addEventListener('transitionend', function () {
            this.removeAttribute("style");
        });
    }
    const stars = document.getElementsByClassName('film-star');
    for (let i = 0; i < stars.length; i++) {
        const clicked_star = stars[i];
        clicked_star?.addEventListener('click', function () {
            const new_rating = +this.getAttribute("data-star-index");
            films = lib.change_rating(films, +this.getAttribute("data-film-id"), new_rating);
            const all_stars = clicked_star.parentElement?.getElementsByClassName("film-star");
            for (let i = 0; i < all_stars.length; i++) {
                if (i <= new_rating) {
                    all_stars[i]?.classList.add("film-star-filled");
                }
                else {
                    all_stars[i]?.classList.remove("film-star-filled");
                }
            }
        });
    }
    const default_order = "order";
    const sort_order = document.getElementById('sort-order-button');
    sort_order?.addEventListener('click', function () {
        films = lib.sort(films, default_order);
        films = lib.sort(films, "order");
    });
    const sort_title = document.getElementById('sort-title-button');
    sort_title?.addEventListener('click', function () {
        films = lib.sort(films, default_order);
        films = lib.sort(films, "title");
    });
    const sort_rating = document.getElementById('sort-rating-button');
    sort_rating?.addEventListener('click', function () {
        films = lib.sort(films, default_order);
        films = lib.sort(films, "rating");
    });
});
const format_tile = document.getElementById('format-tile-button');
format_tile?.addEventListener('click', function () {
    const details_list = document.getElementsByClassName("film-details");
    for (let i = 0; i < details_list.length; i++) {
        details_list.item(i)?.setAttribute("style", "transition: all 0s ease 0s;");
    }
    document.getElementById("list-css")?.setAttribute("href", "/css/tile_list-min.css");
});
const format_large = document.getElementById('format-large-button');
format_large?.addEventListener('click', function () {
    document.getElementById("list-css")?.setAttribute("href", "/css/large_list-min.css");
});
//# sourceMappingURL=list.js.map
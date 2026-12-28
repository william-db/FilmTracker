import init from "../pkg/film_tracker.js";
import * as lib from "../pkg/film_tracker.js";

init().then(() => {
    let films = lib.load_film_list();
    let filtered_watched = false;

    const details_list = document.getElementsByClassName("film-details");
    for (let i = 0; i < details_list.length; i++) {
        details_list.item(i)!.addEventListener('transitionend', function (this: Element) {
            this.removeAttribute("style");
        });
    }

    const stars = document.getElementsByClassName('film-star');
    for (let i = 0; i < stars.length; i++) {
        const clicked_star = stars[i];
        clicked_star?.addEventListener('click', function (this: Element) {
            const id = +this.getAttribute("data-film-id")!;

            const watched_icon = document.querySelector(`[data-film-id='${id}']`)?.querySelector(".film-watched")!;
            films.set_watched(id, true);
            watched_icon.classList.add("icon-filled");

            const new_rating = +this.getAttribute("data-star-index")! + 1;
            films.set_rating(id, new_rating);
            const all_stars = clicked_star.parentElement?.getElementsByClassName("film-star")!;
            for (let i = 0; i < all_stars.length; i++) {
                if (i < new_rating) {
                    all_stars[i]?.classList.add("icon-filled");
                } else {
                    all_stars[i]?.classList.remove("icon-filled");
                }

            }
        });
    }

    const favorites = document.getElementsByClassName('film-favorite');
    for (let i = 0; i < favorites.length; i++) {
        const clicked_icon = favorites[i];
        clicked_icon?.addEventListener('click', function (this: Element) {
            const favorited = !this.classList.contains("icon-filled");
            films.set_favorite(+this.getAttribute("data-film-id")!, favorited);
            if (favorited) {
                clicked_icon.classList.add("icon-filled");
            } else {
                clicked_icon.classList.remove("icon-filled");
            }
        });
    }

    const watcheds = document.getElementsByClassName('film-watched');
    for (let i = 0; i < favorites.length; i++) {
        watcheds[i]?.addEventListener('click', function (this: Element) {
            const watched = !this.classList.contains("icon-filled");
            films.set_watched(+this.getAttribute("data-film-id")!, watched);
            if (watched) {
                this.classList.add("icon-filled");
            } else {
                this.classList.remove("icon-filled");
            }
        });
    }

    const default_order = "order";

    const sort_order = document.getElementById('sort-order-button');
    sort_order?.addEventListener('click', function () {
        films.sort(default_order);
        films.sort("order");
    });

    const sort_title = document.getElementById('sort-title-button');
    sort_title?.addEventListener('click', function () {
        films.sort(default_order);
        films.sort("title");
    });

    const sort_rating = document.getElementById('sort-rating-button');
    sort_rating?.addEventListener('click', function () {
        films.sort(default_order);
        films.sort("rating");
    });

    const filter_watched = document.getElementById('filter-watched-button');
    filter_watched?.addEventListener('click', function () {
        const film_wraps = document.getElementsByClassName("film-wrapper");
        for (let i = 0; i < film_wraps.length; i++) {
            film_wraps[i]?.classList.remove("hidden");
            if (!films.films[i]?.watched && !filtered_watched) {
                film_wraps[i]?.classList.add("hidden");
            }
        }
        filtered_watched = !filtered_watched;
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


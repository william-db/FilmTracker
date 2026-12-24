import init from "../pkg/film_tracker.js";
import * as lib from "../pkg/film_tracker.js";
init().then(() => {
    lib.load_film_list();
    const stars = document.getElementsByClassName('film-star');
    for (let i = 0; i < stars.length; i++) {
        const clicked_star = stars[i];
        clicked_star?.addEventListener('click', () => {
            const star_wrapper = clicked_star.parentElement?.getElementsByClassName("film-star");
            for (let i = 0; i < star_wrapper.length; i++) {
                const star = star_wrapper[i];
                star?.classList.remove("film-star-filled");
            }
            for (let i = 0; i < star_wrapper.length; i++) {
                const star = star_wrapper[i];
                star?.classList.add("film-star-filled");
                if (star == clicked_star) {
                    break;
                }
            }
        });
    }
});
const tile = document.getElementById('tile-button');
tile?.addEventListener('click', function () {
    const details_list = document.getElementsByClassName("film-details");
    for (let i = 0; i < details_list.length; i++) {
        details_list.item(i)?.removeEventListener('transitionend', () => {
            this.removeAttribute("style");
        });
        details_list.item(i)?.setAttribute("style", "transition: all 0s ease 0s;");
    }
    document.getElementById("list-css")?.setAttribute("href", "/css/tile_list-min.css");
    for (let i = 0; i < details_list.length; i++) {
        details_list.item(i)?.addEventListener('transitionend', () => {
            this.removeAttribute("style");
        });
    }
});
const large = document.getElementById('large-button');
large?.addEventListener('click', function () {
    document.getElementById("list-css")?.setAttribute("href", "/css/large_list-min.css");
});
//# sourceMappingURL=list.js.map
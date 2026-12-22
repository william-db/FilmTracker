import init from "../pkg/film_tracker.js"
import * as lib from "../pkg/film_tracker.js"

init().then(() => {
    lib.load_tile_films();
    const button = document.querySelector('button');
});

const tile = document.getElementById('tile-button');
tile.addEventListener('click', function () {
    document.getElementById("list-css").setAttribute("href", "/css/tile_list-min.css")
});

const large = document.getElementById('large-button');
large.addEventListener('click', function () {
    document.getElementById("list-css").setAttribute("href", "/css/large_list-min.css")
});
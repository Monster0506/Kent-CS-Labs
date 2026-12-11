// writes a Bootstrap list-group; the item equal to activeItem is shown as the active (non-link) entry
function outputList(items, activeItem) {
    document.write("<ul class='list-group'>");
    for (var i = 0; i < items.length; i++) {
        if (items[i] === activeItem) {
            document.write("<li class='list-group-item active'>" + items[i] + "</li>");
        } else {
            document.write("<li class='list-group-item'><a href='#'>" + items[i] + "</a></li>");
        }
    }
    document.write("</ul>");
}

// writes one post summary row from a post object in travel-data.js
function outputPost(post) {
    var link = "post.php?id=" + post.id;
    var s = "<div class='row'>";
    s += "<div class='col-md-2'>";
    s += "<a href='" + link + "'><img src='images/travel/" + post.thumb + "' alt='" + post.title + "' class='img-thumbnail'/></a>";
    s += "</div>";
    s += "<div class='col-md-10'>";
    s += "<h2>" + post.title + "</h2>";
    s += "<div class='details'>Posted by " + post.user;
    s += "<span class='pull-right'>" + post.postdate + "</span></div>";
    s += "<p class='excerpt'>" + post.excerpt + "</p>";
    s += "<p><a href='" + link + "' class='btn btn-primary btn-sm'>Read more</a></p>";
    s += "</div>";
    s += "</div>";
    document.write(s);
}

// writes a Bootstrap pagination list with pages 1..totalPages and the current page highlighted
function outputPagination(totalPages, currentPage) {
    document.write("<ul class='pagination'>");
    document.write("<li><a href='#'>&laquo;</a></li>");
    for (var page = 1; page <= totalPages; page++) {
        if (page === currentPage) {
            document.write("<li class='active'><a href='#'>" + page + "</a></li>");
        } else {
            document.write("<li><a href='#'>" + page + "</a></li>");
        }
    }
    document.write("<li><a href='#'>&raquo;</a></li>");
    document.write("</ul>");
}

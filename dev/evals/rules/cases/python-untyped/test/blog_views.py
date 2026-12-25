# needs: flask
from flask import Blueprint, jsonify, request
from flask.typing import ResponseReturnValue

blog = Blueprint("blog", __name__)
POSTS: dict[str, str] = {}


@blog.get("/posts")  #<
def index():  #~
    return jsonify(sorted(POSTS))


@blog.get("/posts/<slug>")  #<
def show(slug):  #~
    return POSTS.get(slug, "nothing here")


@blog.put("/posts/<slug>")
def save(slug: str) -> ResponseReturnValue:
    POSTS[slug] = request.get_data(as_text=True)
    return "", 204


@blog.errorhandler(404)
def missing(error: Exception) -> ResponseReturnValue:
    return str(error), 404

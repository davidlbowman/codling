# needs: pymongo
from typing import Any

from pymongo import ASCENDING, MongoClient
from pymongo.collection import Collection

Document = dict[str, Any]


class Articles:
    def __init__(self, client: "MongoClient[Document]") -> None:
        self.articles: Collection[Document] = client["news"]["articles"]

    def publish(self, title: str, tags: list[str]) -> str:
        done = self.articles.insert_one({"title": title, "tags": tags})  #~
        return str(done.inserted_id)

    def tagged(self, tag: str) -> list[str]:
        found = self.articles.find({"tags": tag}).sort("title", ASCENDING)  #?
        return [article["title"] for article in found]  #~

    def rename(self, old: str, new: str) -> bool:
        result = self.articles.update_many({"tags": old}, {"$set": {"tags.$": new}})  #~
        return result.modified_count > 0


def headline(article: Document) -> str:
    return article["title"].title()

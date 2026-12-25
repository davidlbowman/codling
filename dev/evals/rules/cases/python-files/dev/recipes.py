import json
from pathlib import Path


class RecipeBook:
    def __init__(self, folder: Path) -> None:
        self.folder = folder

    def load(self, name: str) -> dict[str, list[str]]:
        text = (self.folder / f"{name}.json").read_text(encoding="utf-8")  #~
        return json.loads(text)

    def save(self, name: str, recipe: dict[str, list[str]]) -> None:
        target = self.folder / f"{name}.json"
        target.parent.mkdir(parents=True, exist_ok=True)  #?
        target.write_text(json.dumps(recipe, indent=2), encoding="utf-8")  #~

    def names(self) -> list[str]:
        return sorted(path.stem for path in self.folder.glob("*.json"))  #?

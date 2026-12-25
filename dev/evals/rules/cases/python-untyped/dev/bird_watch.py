from collections import Counter


class Sighting:
    species: str
    place: str

    def __init__(self):  #?
        self.species = "unknown"

    def __repr__(self): return f"<{self.species}>"  #~


def summary(sightings: list[Sighting]) -> dict[str, int]:
    def key(sighting):  #~
        return sighting.species.lower()

    return Counter(map(key, sightings))


def rare(sightings: list[Sighting], limit: int, /, *places: str) -> list[str]:
    counted = summary([one for one in sightings if not places or one.place in places])
    return [species for species, count in counted.items() if count <= limit]

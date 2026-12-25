# needs: pydantic-settings, pydantic
from pydantic import BaseModel, SecretStr
from pydantic_settings import BaseSettings, SettingsConfigDict


class Episode(BaseModel):
    title: str
    seconds: int


class PodcastSettings(BaseSettings):  #?
    model_config = SettingsConfigDict(env_prefix="PODCAST_")

    feed_url: str = "https://example.com/feed.xml"
    api_key: SecretStr = SecretStr("")
    max_episodes: int = 100


settings = PodcastSettings()  #~


def visible(episodes: list[Episode]) -> list[Episode]:
    long_enough = [episode for episode in episodes if episode.seconds > 60]
    return long_enough[: settings.max_episodes]

# needs: redis, sentry-sdk
import redis
import sentry_sdk


class Cache:
    def __init__(self, client: redis.Redis) -> None:
        self.client = client

    def get(self, key: str) -> bytes | None:
        try:
            return self.client.get(key)
        except redis.ConnectionError as error:
            sentry_sdk.capture_exception(error)
            return None

    def warm(self, values: dict[str, str]) -> int:
        stored = 0
        for key, value in values.items():
            try:
                self.client.set(key, value, ex=600)
            except redis.RedisError as e:  #~
                stored -= 1
            stored += 1
        return stored

    def forget(self, key: str) -> None:
        try:
            self.client.delete(key)
        except redis.TimeoutError:
            # It expires by itself after ten minutes.
            return

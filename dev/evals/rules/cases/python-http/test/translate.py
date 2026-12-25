# needs: openai, urllib3
import json
from functools import lru_cache

import urllib3
from openai import OpenAI

pool = urllib3.PoolManager(num_pools=4)  #?


@lru_cache(maxsize=1)
def assistant() -> OpenAI:
    return OpenAI(timeout=30)  #?


def translate(text: str, language: str) -> str:
    completion = assistant().chat.completions.create(  #~
        model="gpt-4o-mini",
        messages=[
            {"role": "system", "content": f"Translate to {language}."},
            {"role": "user", "content": text},
        ],
    )
    return completion.choices[0].message.content or text


def languages() -> list[str]:
    reply = pool.request("GET", "https://i18n.example.com/languages")  #~
    return sorted(json.loads(reply.data))

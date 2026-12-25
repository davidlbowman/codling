# needs: boto3
from typing import Any

import boto3


class PhotoArchive:
    def __init__(self, bucket: str) -> None:
        self.bucket = bucket
        self.s3: Any = boto3.client("s3")  #?

    def store(self, name: str, content: bytes) -> str:
        key = f"photos/{name}"
        self.s3.put_object(Bucket=self.bucket, Key=key, Body=content)  #~
        return key

    def names(self) -> list[str]:
        pages = self.s3.get_paginator("list_objects_v2").paginate(Bucket=self.bucket)  #?
        return [item["Key"] for page in pages for item in page.get("Contents", [])]  #~

    def public_url(self, key: str) -> str:
        return f"https://{self.bucket}.s3.amazonaws.com/{key}"

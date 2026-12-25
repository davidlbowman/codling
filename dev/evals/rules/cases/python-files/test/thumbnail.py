# needs: pillow
import io
from zipfile import ZIP_DEFLATED, ZipFile

from PIL import Image


def thumbnail(content: bytes, size: int) -> bytes:
    with Image.open(io.BytesIO(content)) as image:
        image.thumbnail((size, size))
        buffer = io.BytesIO()
        image.save(buffer, format="PNG")
    return buffer.getvalue()


def watermark(path: str, mark: Image.Image) -> None:
    image = Image.open(path).convert("RGBA")  #~
    image.alpha_composite(mark)
    image.save(path)  #~


def bundle(path: str, pictures: dict[str, bytes]) -> None:
    with ZipFile(path, "w", ZIP_DEFLATED) as archive:  #~
        for name, content in pictures.items():
            archive.writestr(name, thumbnail(content, 128))  #?

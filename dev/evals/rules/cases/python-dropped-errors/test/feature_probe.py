# needs: orjson
try:
    import orjson as codec
except ImportError:  #?
    import json as codec

try:
    import resource
except ModuleNotFoundError:
    # Windows does not have it, and there we simply show no memory use.
    resource = None


class Probe:
    def __init__(self) -> None:
        self.codec = codec.__name__

    def memory(self) -> int | None:
        if resource is None:
            return None
        return resource.getrusage(resource.RUSAGE_SELF).ru_maxrss

    def encoding(self, sample: bytes) -> str:
        for name in ("utf-8", "cp1252"):
            try:
                sample.decode(name)
            except UnicodeDecodeError:  #?
                pass
            else:
                return name
        return "latin-1"

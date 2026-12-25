from urllib.parse import urlencode, urljoin, urlsplit
from urllib.request import Request


def canonical(base: str, href: str) -> str:
    parts = urlsplit(urljoin(base, href))
    return parts._replace(fragment="", query="").geturl()


def share_url(page: str, campaign: str) -> str:
    return f"{page}?{urlencode({'utm_campaign': campaign})}"


def host_of(request: Request) -> str:
    return request.host


def is_external(base: str, href: str) -> bool:
    return urlsplit(canonical(base, href)).netloc != urlsplit(base).netloc


SNIPPET = "requests.get('https://example.com')  # shown in the docs of our API"

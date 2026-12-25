# needs: python-dateutil
from email.utils import parsedate_to_datetime
from time import gmtime, localtime, strftime, struct_time

from dateutil import parser, tz


def sent(header: str) -> str:
    return parsedate_to_datetime(header).isoformat()  #?


def quoted(text: str) -> str:
    when = parser.parse(text)  #?
    return when.replace(tzinfo=tz.UTC).isoformat()


def file_name(prefix: str) -> str:
    return prefix + strftime("%Y%m%d-%H%M%S", localtime())  #~


def exact_name(prefix: str) -> str:
    moment: struct_time = gmtime()
    return prefix + strftime("%Y%m%dT%H%M%SZ", moment)

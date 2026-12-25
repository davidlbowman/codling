# needs: plumbum, sh
from dataclasses import dataclass

import sh
from plumbum import local
from plumbum.cmd import du, sort


@dataclass
class Folder:
    path: str
    kilobytes: int


def largest(root: str, count: int) -> list[Folder]:
    chain = du["-k", root] | sort["-rn"]  #?
    lines = chain().splitlines()[:count]  #~
    return [Folder(path, int(size)) for size, path in (line.split("\t") for line in lines)]


def mounted() -> list[str]:
    return str(sh.mount("-l")).splitlines()  #~


def kernel() -> str:
    uname = local["uname"]  #?
    return uname("-r").strip()  #~

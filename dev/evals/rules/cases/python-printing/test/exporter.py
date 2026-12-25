import argparse
import json
import sys


def parser() -> argparse.ArgumentParser:
    result = argparse.ArgumentParser(prog="exporter")
    result.add_argument("--pretty", action="store_true")
    result.add_argument("names", nargs="*")
    return result


def export(arguments: list[str]) -> None:
    options = parser().parse_args(arguments)  #?
    if not options.names:
        parser().print_usage()  #~
        return
    json.dump(options.names, sys.stdout, indent=2 if options.pretty else None)  #~
    sys.stdout.writelines(["\n"])  #~


def encoding() -> str:
    return sys.stdout.encoding or "utf-8"

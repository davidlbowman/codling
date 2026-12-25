//! A rule about a Python name has to find every place that certainly means it, and
//! nothing else.

use codling_core::{Settings, Standard, Standards};
use codling_testing::TestRepo;

/// Lines of `src/shop/web/views.py` that go against a ban.
fn lines(ban: &str, code: &str) -> Vec<usize> {
    let standard = format!("intent = \"i\"\nin = [\"src/shop/web/views.py\"]\nban = [{ban:?}]\n");
    let repo = TestRepo::with_files(&[
        ("codling/s.toml", &standard),
        (
            "src/shop/__init__.py",
            "from .http import fetch\nfrom .http import client\n",
        ),
        (
            "src/shop/http.py",
            "import requests as client\nfrom requests import get as fetch, post\n\n\ndef own(): ...\n",
        ),
        (
            "src/shop/listed.py",
            "from subprocess import run, call\n__all__ = [\"run\"]\n",
        ),
        (
            "src/shop/computed.py",
            "from subprocess import run\n__all__ = [n for n in dir()]\n",
        ),
        ("src/shop/outside.py", "from requests import *\n"),
        ("src/shop/again.py", "from .http import *\n"),
        ("src/shop/types.pyi", "from subprocess import run\n"),
        ("src/shop/random.py", "def choice(): ...\n"),
        ("src/shop/web/__init__.py", ""),
        ("src/shop/web/tools.py", "from os import environ\n"),
        ("src/shop/web/views.py", code),
        ("services/a/app/__init__.py", "from requests import get\n"),
        (
            "services/b/app/__init__.py",
            "from requests import put as get\n",
        ),
        ("docker/build.py", ""),
        ("tests/redis/__init__.py", ""),
    ]);
    let standards = Standards::read(repo.root()).unwrap();
    let places = standards.places(repo.root(), &Settings::default());
    places.unwrap().iter().map(|p| p.line).collect()
}

#[track_caller]
fn assert_found(ban: &str, code: &str, expected: &[usize]) {
    assert_eq!(lines(ban, code), expected, "{ban} in\n{code}");
}

#[test]
fn every_way_to_import_a_name_is_followed() {
    let ban = "requests.get";
    for code in [
        "import requests\nrequests.get(x)",
        "import requests as r\nr.get(x)",
        "import requests\nf(callback=requests.get)",
        "import requests\n@requests.get\ndef f(): ...",
        "import requests\nx = f'{requests.get(y)}'",
        "import requests\ndef f(a=requests.get): ...",
        "import requests\ndef f(): return [requests.get(x) for x in y]",
        "import requests.adapters\nrequests.get(x)",
        "import requests\nrequests.get.__name__",
        "def f():\n    import requests; requests.get(x)",
        "import shop.http\nshop.http.fetch(x)",
        "import shop.http as h\nh.client.get(x)",
        "from shop import http\nhttp.fetch(x)",
        "from .. import http\nhttp.client.get(x)",
        "from ..http import *\nfetch(x)",
        "from ..again import *\nfetch(x)",
        "from shop import *\nfetch(x)",
        "from .. import client\nclient.get(x)",
    ] {
        assert_found(ban, code, &[2]);
    }
    for code in [
        "from requests import get\nget(x)",
        "from requests import (\n    get as fetch)\nfetch(x)",
        "from shop import fetch as f\nf(x)",
        "from ..http import fetch\nfetch(x)",
    ] {
        let last = code.lines().count();
        assert_found(ban, code, &[last - 1, last]);
    }
    assert_found(
        ban,
        "try:\n    import requests\nexcept ImportError:\n    requests = None\nrequests.get(x)",
        &[5],
    );
    assert_found(
        ban,
        "def f():\n    global requests\n    import requests\ndef g():\n    requests.get(x)",
        &[5],
    );
    assert_found("shop.http.post", "from ..http import post", &[1]);
    assert_found("shop.http.own", "from shop.http import own\nown()", &[1, 2]);
    assert_found(
        "shop.http.*",
        "from .. import http\nhttp.own()\nhttp.none()",
        &[2],
    );
}

#[test]
fn a_name_that_may_mean_something_else_is_not_found() {
    let ban = "requests.get";
    for code in [
        "requests.get(x)",
        "# requests.get\nx = 'requests.get'",
        "import requests\nrequests.exceptions.get\nself.requests.get(x)\nx().requests.get(y)",
        "import requests\ndef f(requests): requests.get(x)",
        "import requests\ndef f(*requests): requests.get(x)",
        "import requests\ndef f(requests: int = 1): requests.get(x)",
        "import requests\nlambda requests: requests.get(x)",
        "import requests\n[requests.get(x) for requests in y]",
        "import requests\ndef f():\n    requests.get(x)\n    requests = y",
        "import requests\ndef f():\n    for a, (requests, *b) in y: requests.get(x)",
        "import requests\ndef f():\n    with y as requests: requests.get(x)",
        "import requests\ndef f():\n    try: ...\n    except E as requests: requests.get(x)",
        "import requests\ndef f():\n    if (requests := y): requests.get(x)",
        "import requests\ndef f():\n    match y:\n        case A(b=requests): requests.get(x)",
        "import requests\ndef f():\n    match y:\n        case [requests, *_]: requests.get(x)",
        "import requests\ndef f():\n    def requests(): ...\n    requests.get(x)",
        "import requests\nrequests = Fake()\nrequests.get(x)",
        "try:\n    import requests\nexcept ImportError:\n    import httpx as requests\nrequests.get(x)",
        "from requests import *\nget(x)",
        "from ..outside import *\nget(x)",
        "from ..outside import get\nget(x)",
        "from requests.nothing import get2 as get\nget(x)",
        "from .requests import get\nget(x)",
        "from ....... import requests\nrequests.get(x)",
        "class A:\n    from requests import get as g\n    def f(self): return g(x)",
        // Two packages have this name.
        "import app\napp.get(x)",
    ] {
        let found = lines(ban, code);
        let imports = code
            .lines()
            .zip(1..)
            .filter(|(l, _)| l.contains("from requests import get"));
        let imports: Vec<usize> = imports.map(|(_, line)| line).collect();
        assert_eq!(found, imports, "{code}");
    }
    assert_found("random.choice", "from ..random import choice", &[]);
    assert_found("random.choice", "import random\nrandom.choice(x)", &[2]);
}

#[test]
fn importing_everything_gives_what_the_module_says() {
    assert_found("subprocess.run", "from ..listed import *\nrun(x)", &[2]);
    assert_found("subprocess.call", "from ..listed import *\ncall(x)", &[]);
    assert_found(
        "subprocess.call",
        "from ..listed import call\ncall(x)",
        &[1, 2],
    );
    assert_found("subprocess.run", "from ..computed import *\nrun(x)", &[]);
    assert_found("subprocess.run", "from ..types import run\nrun(x)", &[]);
    assert_found("subprocess.*", "from subprocess import *\nrun(x)", &[1]);
}

#[test]
fn built_in_names_are_followed_until_something_hides_them() {
    assert_found("print", "print(x)\na.print(x)\nf(print=1)", &[1]);
    assert_found(
        "builtins.print",
        "import builtins\nbuiltins.print(x)\nprint(x)",
        &[2, 3],
    );
    assert_found(
        "open",
        "import io\nio.open(x)\nwith open(x) as f: ...",
        &[2, 3],
    );
    for code in [
        "def print(x): ...\nprint(x)",
        "from rich import print\nprint(x)",
        "from rich import *\nprint(x)",
        "def f(print): print(x)",
        "class A:\n    def print(self): self.print()",
    ] {
        assert_found("print", code, &[]);
    }
    assert_found("print", "from ..http import *\nprint(x)", &[2]);
    assert_found("print", "class A:\n    def print(self): print(self)", &[2]);
}

#[test]
fn what_code_does_with_a_name_is_part_of_it() {
    let code = "import os
os.environ['a']
os.environ['a'] = 'b'
del os.environ['a']
'a' in os.environ
'a' not in os.environ
os.environ.get('a')
f(os.environ)";
    assert_found("os.environ", code, &[2, 3, 4, 5, 6, 7, 8]);
    assert_found("os.environ.__getitem__", code, &[2]);
    assert_found("os.environ.__setitem__", code, &[3]);
    assert_found("os.environ.__delitem__", code, &[4]);
    assert_found("os.environ.__contains__", code, &[5, 6]);
}

#[test]
fn a_ban_can_be_only_about_calls() {
    let code = "from threading import Thread
import threading as t
def f(a: Thread) -> t.Thread: ...
Thread(target=x)
class A(t.Thread, x=1): ...
isinstance(a, Thread)
Thread.join(a)
Thread(x).start()";
    assert_found("threading.Thread()", code, &[4, 5, 8]);
    assert_found("threading.Thread", code, &[1, 3, 3, 4, 5, 6, 7, 8]);
    assert_found("threading.*()", code, &[4, 5, 8]);
}

#[test]
fn directories_can_have_the_names_of_libraries() {
    // Neither a directory without code of its own nor one in tests is the library.
    assert_found("docker.run", "import docker\ndocker.run(x)", &[2]);
    assert_found("redis.Redis", "import redis\nredis.Redis(x)", &[2]);
    assert_found("docker.run", "from docker.build import run\nrun(x)", &[]);
    assert_found("subprocess.run", "from ..types import *\nrun(x)", &[]);
}

#[test]
fn python_and_rust_do_not_mix() {
    let repo = TestRepo::with_files(&[
        (
            "codling/s.toml",
            "intent = \"i\"\nban = [\"polars.read\", \"polars::read\", \"os.getenv\"]\n",
        ),
        ("pyproject.toml", "[project]\nname = \"polars\"\n"),
        ("Cargo.toml", "[package]\nname = \"polars\"\n"),
        ("src/lib.rs", "pub mod io;\npub use io::read;\n"),
        ("src/io.rs", "pub fn read() {}\n"),
        (
            "app.py",
            "import polars\nimport os\npolars.read()\nos.getenv(x)\n",
        ),
    ]);
    let standards = Standards::read(repo.root()).unwrap();
    let places = standards.places(repo.root(), &Settings::default()).unwrap();
    let show = |p: &codling_core::Place| format!("{} {}:{}", p.way, p.path, p.line);
    let places: Vec<String> = places.iter().map(show).collect();
    assert_eq!(
        places,
        [
            "os.getenv app.py:4",
            "polars.read app.py:3",
            "polars::read src/lib.rs:2",
        ]
    );
}

#[test]
fn names_that_nothing_here_can_follow_are_refused() {
    let standard = "intent = \"i\"\nban = [\"Math.random\"]\n";
    let files = [("codling/s.toml", standard), ("a.ts", "Math.random();\n")];
    let repo = TestRepo::with_files(&files);
    let standards = Standards::read(repo.root()).unwrap();
    let message = standards.places(repo.root(), &Settings::default());
    let message = message.unwrap_err().to_string();
    assert!(
        message.contains("Math.random can only be followed in Python"),
        "{message}"
    );

    for (ban, swap) in [
        ("os.getenv", "app.env.get"),
        ("std::env::var", "a.b"),
        ("a.b", "a::b"),
    ] {
        let text = format!("intent = \"i\"\nban = [{ban:?}]\n[swap]\n{ban:?} = {swap:?}\n");
        let message = Standard::parse("s", &text).unwrap_err().to_string();
        assert!(message.contains("only `swap` names in Rust"), "{message}");
    }
}

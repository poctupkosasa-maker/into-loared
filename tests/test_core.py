import json
import os
import tempfile

import pytest

from into_loared import load, register, Loader
from into_loared.errors import UnknownFormatError, LoadError
from into_loared.loaders import JsonLoader, TextLoader, CsvLoader


def _write(tmp, name, content):
    path = os.path.join(tmp, name)
    with open(path, "w", encoding="utf-8") as f:
        f.write(content)
    return path


def test_json_loader(tmp_path):
    p = _write(tmp_path, "c.json", '{"a": 1, "b": [2, 3]}')
    assert load(p) == {"a": 1, "b": [2, 3]}


def test_text_loader(tmp_path):
    p = _write(tmp_path, "note.txt", "привет лоадер")
    assert load(p) == "привет лоадер"


def test_csv_loader(tmp_path):
    p = _write(tmp_path, "t.csv", "name,age\nann,1\nbob,2\n")
    data = load(p)
    assert data == [
        {"name": "ann", "age": "1"},
        {"name": "bob", "age": "2"},
    ]


def test_unknown_extension_raises(tmp_path):
    p = _write(tmp_path, "x.unknown", "data")
    with pytest.raises(UnknownFormatError):
        load(p)


def test_explicit_loader_name(tmp_path):
    p = _write(tmp_path, "c.json", '{"x": true}')
    assert load(p, loader="json") == {"x": True}


def test_custom_loader_registration(tmp_path):
    @register("reverse", extensions=[".rev"])
    class ReverseLoader(Loader):
        def load(self, path, **kwargs):
            with open(path, encoding="utf-8") as f:
                return f.read()[::-1]

    p = _write(tmp_path, "s.rev", "abc")
    assert load(p) == "cba"

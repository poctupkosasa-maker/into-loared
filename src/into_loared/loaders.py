"""Встроенные загрузчики форматов."""

import csv
import json
import os
from typing import List

try:
    import yaml
except ImportError:  # pragma: no cover
    yaml = None

from .core import Loader, register
from .errors import LoadError


@register("json", extensions=[".json"])
class JsonLoader(Loader):
    def load(self, path: str, **kwargs):
        with open(path, "r", encoding="utf-8") as f:
            return json.load(f, **kwargs)


@register("text", extensions=[".txt", ".text"])
class TextLoader(Loader):
    def load(self, path: str, encoding: str = "utf-8", **kwargs):
        with open(path, "r", encoding=encoding) as f:
            return f.read()


@register("csv", extensions=[".csv"])
class CsvLoader(Loader):
    def load(
        self,
        path: str,
        delimiter: str = ",",
        as_dicts: bool = True,
        encoding: str = "utf-8",
        **kwargs,
    ) -> List[dict]:
        with open(path, "r", encoding=encoding, newline="") as f:
            reader = csv.DictReader(f, delimiter=delimiter, **kwargs)
            if as_dicts:
                return [row for row in reader]
            return list(reader)


if yaml is not None:

    @register("yaml", extensions=[".yaml", ".yml"])
    class YamlLoader(Loader):
        def load(self, path: str, **kwargs):
            with open(path, "r", encoding="utf-8") as f:
                return yaml.safe_load(f, **kwargs)

else:  # pragma: no cover
    raise LoadError("Для загрузчика YAML нужен установленный pyyaml")

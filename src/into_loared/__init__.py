"""into-loared — универсальный фреймворк загрузчиков."""

from .core import Loader, LoaderRegistry, register, load, get_registry
from .errors import LoaderError, UnknownFormatError, LoadError

__version__ = "0.1.0"

__all__ = [
    "Loader",
    "LoaderRegistry",
    "register",
    "load",
    "get_registry",
    "LoaderError",
    "UnknownFormatError",
    "LoadError",
]

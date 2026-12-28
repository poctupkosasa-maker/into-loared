"""Ядро фреймворка: базовый Loader и реестр загрузчиков."""

import os
from typing import Dict, List, Optional, Type

from .errors import LoadError, UnknownFormatError


class Loader:
    """Базовый класс загрузчика.

    Подклассы реализуют :meth:`load`. Имя класса (в lower-case) и
    список расширений используются реестром для выбора загрузчика.
    """

    #: Расширения файлов, которые обрабатывает загрузчик (с точкой).
    extensions: List[str] = []

    def load(self, path: str, **kwargs):
        """Загрузить данные из ``path``. Переопределяется в подклассах."""
        raise NotImplementedError(
            f"{type(self).__name__} не реализует метод load()"
        )


class LoaderRegistry:
    """Реестр загрузчиков, сопоставляющий расширения файлов с классами."""

    def __init__(self) -> None:
        self._by_extension: Dict[str, Type[Loader]] = {}
        self._by_name: Dict[str, Type[Loader]] = {}

    def register(
        self,
        loader_cls: Type[Loader],
        name: Optional[str] = None,
        extensions: Optional[List[str]] = None,
    ) -> Type[Loader]:
        """Зарегистрировать класс загрузчика.

        Возвращает тот же класс, чтобы работал как декоратор.
        """
        name = name or loader_cls.__name__.lower()
        exts = extensions if extensions is not None else loader_cls.extensions
        self._by_name[name] = loader_cls
        for ext in exts:
            self._by_extension[ext.lower()] = loader_cls
        return loader_cls

    def get_by_extension(self, path: str) -> Optional[Type[Loader]]:
        _, ext = os.path.splitext(path)
        return self._by_extension.get(ext.lower())

    def get_by_name(self, name: str) -> Optional[Type[Loader]]:
        return self._by_name.get(name.lower())

    def extensions(self) -> List[str]:
        return sorted(self._by_extension)

    def names(self) -> List[str]:
        return sorted(self._by_name)


_DEFAULT_REGISTRY = LoaderRegistry()


def get_registry() -> LoaderRegistry:
    """Вернуть глобальный реестр загрузчиков."""
    return _DEFAULT_REGISTRY


def register(name: Optional[str] = None, extensions: Optional[List[str]] = None):
    """Декоратор для регистрации загрузчика в глобальном реестре.

    Пример::

        @register("json", extensions=[".json"])
        class JsonLoader(Loader):
            ...
    """

    def decorator(loader_cls: Type[Loader]) -> Type[Loader]:
        return get_registry().register(loader_cls, name=name, extensions=extensions)

    return decorator


def load(path: str, loader: Optional[str] = None, **kwargs):
    """Загрузить данные из ``path``.

    Если ``loader`` не задан, загрузчик выбирается по расширению файла.
    """
    registry = get_registry()

    if loader is not None:
        loader_cls = registry.get_by_name(loader)
        if loader_cls is None:
            raise UnknownFormatError(f"Неизвестный загрузчик: {loader!r}")
    else:
        loader_cls = registry.get_by_extension(path)
        if loader_cls is None:
            ext = os.path.splitext(path)[1]
            raise UnknownFormatError(
                f"Нет загрузчика для расширения {ext!r}. "
                f"Доступны: {registry.extensions()}"
            )

    try:
        return loader_cls().load(path, **kwargs)
    except Exception as exc:  # оборачиваем в единый тип
        if isinstance(exc, LoadError):
            raise
        raise LoadError(f"Ошибка загрузки {path!r}: {exc}") from exc

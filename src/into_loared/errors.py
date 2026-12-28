"""Исключения into-loared."""


class LoaderError(Exception):
    """Базовое исключение для всех ошибок загрузчиков."""


class UnknownFormatError(LoaderError):
    """Нет зарегистрированного загрузчика под запрошенный формат/расширение."""


class LoadError(LoaderError):
    """Ошибка при загрузке данных конкретным загрузчиком."""

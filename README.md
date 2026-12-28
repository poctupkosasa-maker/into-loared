# into-loared

Универсальный фреймворк загрузчиков (loader framework) на Python.

`into-loared` даёт простой способ регистрировать и вызывать
загрузчики разных типов данных через единый интерфейс. Удобно как
каркас для собственного лоадера: игрового, ассетного, data-loader'а
или чего угодно ещё.

## Возможности

- Единый интерфейс `Loader` для любых источников данных.
- Реестр загрузчиков с автоматическим выбором по расширению файла.
- Встроенные загрузчики: `json`, `yaml`, `csv`, `text`.
- Легко добавлять свои загрузчики через декоратор `@register`.

## Установка

```bash
cd into-loared
pip install -e .
```

## Быстрый старт

```python
from into_loared import load, Loader, register

# встроенные загрузчики
data = load("config.json")

# свой загрузчик
@register("uppercase", extensions=[".up"])
class UpperLoader(Loader):
    def load(self, path, **kwargs):
        with open(path, encoding="utf-8") as f:
            return f.read().upper()
```

См. `examples/basic_usage.py`.

## Структура

```
into-loared/
├── src/into_loared/   # исходники пакета
│   ├── core.py        # базовый Loader и реестр
│   ├── loaders.py     # встроенные загрузчики
│   └── errors.py      # исключения
├── tests/             # тесты
└── examples/          # примеры использования
```

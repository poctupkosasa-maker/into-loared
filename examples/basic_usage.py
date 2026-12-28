"""Пример использования into-loared."""

import os
import tempfile

from into_loared import load, Loader, register


def main() -> None:
    with tempfile.TemporaryDirectory() as tmp:
        cfg = os.path.join(tmp, "config.json")
        with open(cfg, "w", encoding="utf-8") as f:
            f.write('{"name": "into-loared", "version": 1}')

        print("JSON:", load(cfg))

        # Свой загрузчик
        @register("shout", extensions=[".shout"])
        class ShoutLoader(Loader):
            def load(self, path, **kwargs):
                with open(path, encoding="utf-8") as f:
                    return f.read().upper() + "!"

        shout_file = os.path.join(tmp, "hi.shout")
        with open(shout_file, "w", encoding="utf-8") as f:
            f.write("hello loader")

        print("SHOUT:", load(shout_file))


if __name__ == "__main__":
    main()

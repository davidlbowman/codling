import importlib
from types import ModuleType


class PluginLoader:
    def __init__(self, names: list[str]) -> None:
        self.names = names
        self.failed: dict[str, Exception] = {}

    def load(self) -> list[ModuleType]:
        modules = []
        for name in self.names:
            try:
                modules.append(importlib.import_module(name))
            except ImportError as error:
                self.failed[name] = error
        return modules

    def version(self, module: ModuleType) -> str:
        try:
            return module.__version__
        except AttributeError:
            # Plugins do not have to say their version, so there is nothing to report.
            return "unknown"

    def explain(self) -> list[str]:
        return [f"{name}: {error}" for name, error in self.failed.items()]

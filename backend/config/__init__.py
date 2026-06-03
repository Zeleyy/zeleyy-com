from functools import cached_property

from .path import load_path_config, PathConfig
from .settings import load_settings, Settings

class AppConfig:
    @cached_property
    def path(self) -> PathConfig:
        try:
            return load_path_config()
        except Exception as e:
            raise RuntimeError(f"Failed to load path config: {e}")

    @cached_property
    def settings(self) -> Settings:
        try:
            return load_settings()
        except Exception as e:
            raise RuntimeError(f"Failed to load settings: {e}")

app_config = AppConfig()

__all__ = ["app_config"]

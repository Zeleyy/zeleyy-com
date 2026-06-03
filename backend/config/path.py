from pydantic import BaseModel
from app import Path, BASE_DIR

class PathConfig(BaseModel):
    static_folder: str = "static"
    storage_folder: str = "storage"
    
    public_sub: str = "public"
    private_sub: str = "private"

    github_dir: str = "github"
    valorant_dir: str = "valorant"

    icons_dir: str = "icons"

    images_dir: str = "images"
    branding_sub: str = "branding"
    placeholders_sub: str = "placeholders"

    root_directory: Path

    def setup_folders(self):
        root = self.root_directory

        static_path = root / self.static_folder
        storage_path = root / self.storage_folder
        public_path = storage_path / self.public_sub
        private_path = storage_path / self.private_sub

        folders_to_create = [
            static_path,
            storage_path,
            public_path,
            private_path,

            static_path / "favicon",
            static_path / self.images_dir / self.branding_sub,
            static_path / self.images_dir / self.placeholders_sub,

            public_path / self.github_dir,
            public_path / self.valorant_dir,
        ]

        for folder in folders_to_create:
            folder.mkdir(parents=True, exist_ok=True)

    def get_storage_path(self, is_public: bool = True) -> Path:
        sub = self.public_sub if is_public else self.private_sub
        path = self.root_directory / self.storage_folder / sub
        path.mkdir(parents=True, exist_ok=True)
        return path

    def get_directory(self, folder_name: str, is_public: bool = True) -> Path:
        path = self.get_storage_path(is_public) / folder_name
        path.mkdir(parents=True, exist_ok=True)
        return path

    def get_public_url(self, folder: str, filename: str) -> str:
        return f"/data/{folder}/{filename}"

    def get_static_path(self) -> Path:
        return self.root_directory / self.static_folder

    def get_static_url(self, subpath: str) -> str:
        return f"/{self.static_folder}/{subpath.lstrip('/')}"


def load_path_config() -> PathConfig:
    return PathConfig(
        root_directory=BASE_DIR
    )
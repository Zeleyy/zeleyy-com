use std::{env, fs, io, path::PathBuf};

#[derive(Debug, Clone)]
pub struct PathConfig {
    pub static_folder: String,
    pub storage_folder: String,

    pub public_sub: String,
    pub private_sub: String,

    pub github_dir: String,
    pub valorant_dir: String,
    pub icons_dir: String,

    pub images_dir: String,
    pub branding_sub: String,
    pub placeholders_sub: String,

    pub root_directory: PathBuf,
}

impl PathConfig {
    pub fn load() -> Result<Self, String> {
        let root_directory = match env::var("BASE_DIR") {
            Ok(dir) if !dir.trim().is_empty() => PathBuf::from(dir),
            _ => env::current_dir()
                .map_err(|e| format!("Не удалось определить текущую директорию: {e}"))?,
        };

        Ok(Self {
            static_folder: "static".to_string(),
            storage_folder: "storage".to_string(),
            public_sub: "public".to_string(),
            private_sub: "private".to_string(),
            github_dir: "github".to_string(),
            valorant_dir: "valorant".to_string(),
            icons_dir: "icons".to_string(),
            images_dir: "images".to_string(),
            branding_sub: "branding".to_string(),
            placeholders_sub: "placeholders".to_string(),
            root_directory,
        })
    }

    pub fn setup_folders(&self) -> io::Result<()> {
        let static_path = self.get_static_path();
        let storage_path = self.root_directory.join(&self.storage_folder);
        let public_path = storage_path.join(&self.public_sub);
        let private_path = storage_path.join(&self.private_sub);

        let folders_to_create = [
            static_path.clone(),
            storage_path,
            public_path.clone(),
            private_path,
            static_path.join("favicon"),
            static_path.join(&self.images_dir).join(&self.branding_sub),
            static_path
                .join(&self.images_dir)
                .join(&self.placeholders_sub),
            public_path.join(&self.github_dir),
            public_path.join(&self.valorant_dir),
        ];

        for folder in folders_to_create {
            fs::create_dir_all(folder)?;
        }

        Ok(())
    }

    pub fn get_storage_path(&self, is_public: bool) -> io::Result<PathBuf> {
        let sub = if is_public {
            &self.public_sub
        } else {
            &self.private_sub
        };
        let path = self.root_directory.join(&self.storage_folder).join(sub);
        fs::create_dir_all(&path)?;
        Ok(path)
    }

    pub fn get_directory(&self, folder_name: &str, is_public: bool) -> io::Result<PathBuf> {
        let path = self.get_storage_path(is_public)?.join(folder_name);
        fs::create_dir_all(&path)?;
        Ok(path)
    }

    pub fn get_public_url(&self, folder: &str, filename: &str) -> String {
        format!("/data/{folder}/{filename}")
    }

    pub fn get_static_path(&self) -> PathBuf {
        self.root_directory.join(&self.static_folder)
    }

    pub fn get_static_url(&self, subpath: &str) -> String {
        format!(
            "/{}/{}",
            self.static_folder,
            subpath.trim_start_matches('/')
        )
    }
}

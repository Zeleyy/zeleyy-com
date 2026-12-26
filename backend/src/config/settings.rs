use serde::Deserialize;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub enum ListenTarget {
    Tcp { host: String, port: u16 },
    Unix(PathBuf),
}

#[derive(Debug, Clone)]
pub struct Settings {
    pub listen: ListenTarget,
    pub github_username: String,
    pub github_cache_ttl_hours: u64,
}

#[derive(Debug, Deserialize, Default)]
struct RawSettings {
    host: Option<String>,
    port: Option<u16>,
    socket_path: Option<String>,

    #[serde(default)]
    github_username: String,

    #[serde(default = "default_github_ttl")]
    github_cache_ttl_hours: u64,
}

fn default_github_ttl() -> u64 {
    24
}

impl Settings {
    pub fn load() -> Result<Self, String> {
        let raw: RawSettings =
            envy::from_env().map_err(|err| format!("Ошибка загрузки настроек из env: {err}"))?;

        let host = raw.host.filter(|s| !s.trim().is_empty());
        let socket_path = raw.socket_path.filter(|s| !s.trim().is_empty());

        let listen = match (host, raw.port, socket_path) {
            (Some(h), Some(p), _) => ListenTarget::Tcp { host: h, port: p },
            (Some(h), None, _) => ListenTarget::Tcp {
                host: h,
                port: 8080,
            },
            (None, Some(p), _) => ListenTarget::Tcp {
                host: "127.0.0.1".to_string(),
                port: p,
            },
            (None, None, Some(path)) => ListenTarget::Unix(PathBuf::from(path)),
            (None, None, None) => ListenTarget::Tcp {
                host: "127.0.0.1".to_string(),
                port: 8080,
            },
        };

        Ok(Self {
            listen,
            github_username: raw.github_username,
            github_cache_ttl_hours: raw.github_cache_ttl_hours,
        })
    }
}

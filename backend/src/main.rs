use std::{net::SocketAddr, sync::Arc};

use axum::{Router, routing::get};
use tokio::{net::TcpListener, signal};
use tower_http::services::ServeDir;
use zeleyy_backend::{
    AppState, api,
    config::{Config, ListenTarget},
    logs::init_tracing,
};

#[tokio::main]
async fn main() {
    init_tracing();

    let config = Arc::new(Config::from_env().expect("Ошибка загрузки конфигурации"));
    let http_client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .user_agent("zeleyy-backend")
        .build()
        .expect("Не удалось создать HTTP-клиент");
    let state = AppState {
        config: Arc::clone(&config),
        http_client,
    };

    config
        .path
        .setup_folders()
        .expect("Не удалось создать рабочие директории");

    let static_dir = config.path.get_static_path();
    let public_data_dir = config
        .path
        .get_storage_path(true)
        .expect("Не удалось получить путь к public storage");

    let app = Router::new()
        .route("/api/health", get(|| async { "OK" }))
        .nest_service("/static", ServeDir::new(static_dir))
        .nest_service("/data", ServeDir::new(public_data_dir))
        .merge(api::routes())
        .with_state(state);

    match &config.settings.listen {
        ListenTarget::Tcp { host, port } => {
            let addr: SocketAddr = format!("{host}:{port}")
                .parse()
                .unwrap_or_else(|e| panic!("Некорректный адрес '{host}:{port}': {e}"));

            tracing::info!("Сервер запущен на http://{}", addr);
            tracing::info!(
                "Swagger UI доступен по адресу: http://{}:{}/docs",
                host,
                port
            );

            let listener = TcpListener::bind(addr)
                .await
                .unwrap_or_else(|e| panic!("Не удалось занять TCP {addr}: {e}"));

            axum::serve(listener, app)
                .with_graceful_shutdown(shutdown_signal())
                .await
                .unwrap();
        }

        #[cfg(unix)]
        ListenTarget::Unix(path) => {
            use std::{fs, os::unix::fs::PermissionsExt};
            use tokio::net::UnixListener;

            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)
                    .unwrap_or_else(|e| panic!("Не удалось создать папку {:?}: {e}", parent));
            }

            if path.exists() {
                fs::remove_file(&path)
                    .unwrap_or_else(|e| panic!("Не удалось удалить старый сокет {:?}: {e}", path));
            }

            let listener = UnixListener::bind(&path)
                .unwrap_or_else(|e| panic!("Не удалось создать Unix-сокет {:?}: {e}", path));

            fs::set_permissions(&path, fs::Permissions::from_mode(0o660))
                .expect("Не удалось установить права на сокет");

            tracing::info!("Слушаем Unix Socket: {}", path.display());
            axum::serve(listener, app)
                .with_graceful_shutdown(shutdown_signal())
                .await
                .unwrap();

            let _ = fs::remove_file(&path);
        }

        #[cfg(not(unix))]
        ListenTarget::Unix(_) => {
            panic!("Unix-сокеты не поддерживаются на этой ОС. Задайте HOST и PORT в .env");
        }
    }
}

async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("Не удалось установить обработчик Ctrl+C");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("Не удалось установить обработчик SIGTERM")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }

    tracing::info!("Получен сигнал остановки, завершаем работу...");
}

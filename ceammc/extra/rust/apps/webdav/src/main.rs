use std::convert::Infallible;
use std::net::SocketAddr;

// Обратите внимание на новые пути импорта для hyper 1.x
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper_util::rt::TokioIo;
use tokio::net::TcpListener;

use dav_server::{DavHandler, fakels::FakeLs, localfs::LocalFs};

mod qr;

const WEBDAV_DIR: &str = "/Users/serge/Downloads";
const WEBDAV_PORT: u16 = 4918;

#[tokio::main]
async fn main() {
    env_logger::init();

    let addr = SocketAddr::from(([0, 0, 0, 0], WEBDAV_PORT));

    // Создаём обработчик WebDAV
    let dav_server = DavHandler::builder()
        .filesystem(LocalFs::new(WEBDAV_DIR, false, false, false))
        .locksystem(FakeLs::new())
        .build_handler();

    // В hyper 1.x мы сами создаём TcpListener
    let listener = TcpListener::bind(addr).await.unwrap();
    log::info!("WebDAV server listening on {}", addr);
    log::info!("WebDAV server directory: {WEBDAV_DIR}");

    match qr::generate_code(WEBDAV_PORT) {
        Ok(code) => println!("{code}"),
        Err(err) => log::error!("{err}"),
    }

    // Цикл принятия соединений
    loop {
        let (stream, _) = listener.accept().await.unwrap();

        // Клонируем обработчик для каждого соединения
        let dav_server = dav_server.clone();

        // Адаптер для совместимости tokio и hyper
        let io = TokioIo::new(stream);

        // Запускаем обработку соединения в отдельной задаче
        tokio::task::spawn(async move {
            // Создаём сервис, который делегирует запросы в dav_server
            let service = service_fn(move |req| {
                let dav_server = dav_server.clone();
                async move { Ok::<_, Infallible>(dav_server.handle(req).await) }
            });

            // Обслуживаем соединение
            if let Err(err) = http1::Builder::new().serve_connection(io, service).await {
                eprintln!("Error serving connection: {:?}", err);
            }
        });
    }
}

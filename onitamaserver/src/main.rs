#[macro_use]
extern crate log;
extern crate pretty_env_logger;
extern crate slog;
extern crate slog_json;

use std::convert::TryFrom;
use std::{env, path};
use std::sync::Mutex;

use actix::prelude::*;
use actix_files::Files;
use actix_web::dev::Service;
use actix_web::http::header::{CacheControl, CacheDirective, HeaderValue, CACHE_CONTROL};
use actix_web::{web, App, HttpServer};
use slog::{o, Drain};

use crate::rooms::OnitamaServer;
use crate::routes::CardsJson;
use crate::routes::{cards_file, create_room, event_receive, join_room, ServerData};

#[cfg(feature = "agent")]
mod agents;
mod messages;
mod rooms;
mod routes;
mod utils;

fn load_cards_file() -> String {
    let path = env::var("CARDS_FILE").unwrap_or_else(|_| "cards.json".to_string());
    if !path::Path::new(&path).exists() {
        info!("No {} found, using the built-in cards", path);
        return onitamalib::default_cards_json().to_string();
    }
    let json = std::fs::read_to_string(&path).unwrap_or_else(|err| {
        eprintln!("Could not read {}: {}", path, err);
        std::process::exit(1);
    });
    if let Err(err) = onitamalib::load_cards(&json) {
        eprintln!("Problem in {}: {}", path, err);
        std::process::exit(1);
    }
    info!("Loaded cards from {}", path);
    json
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    pretty_env_logger::init();
    let cards_json = load_cards_file();
    let server_addr = OnitamaServer::new().start();
    let drain = Mutex::new(slog_json::Json::default(std::io::stdout())).fuse();
    let logger = slog::Logger::root(drain, o!());
    let data = ServerData {
        server_addr,
        logger,
    };
    let data = web::Data::new(data);
    let cards_json = web::Data::new(CardsJson(cards_json));
    let mut built_path = path::Path::new("./build");
    if !built_path.exists() {
        built_path = path::Path::new("../build");
    }
    info!(
        "Does build path exist ({}): {}",
        built_path.as_os_str().to_string_lossy(),
        built_path.exists()
    );
    let host = match env::var("PORT") {
        Ok(port) => format!("0.0.0.0:{}", port),
        Err(_) => "0.0.0.0:8080".to_string(),
    };
    info!("Starting server");
    HttpServer::new(move || {
        cfg_if::cfg_if! {
            if #[cfg(feature = "agent")] {
                use crate::routes::ai_room;
                let factory =
                    web::scope("/ws")
                        .route("/event", web::post().to(event_receive))
                        .route("/ai/{difficulty}", web::get().to(ai_room))
                        .route("/{key}", web::get().to(join_room))
                        .route("/", web::get().to(create_room));
            } else {
                let factory =
                    web::scope("/ws")
                        .route("/event", web::post().to(event_receive))
                        .route("/{key}", web::get().to(join_room))
                        .route("/", web::get().to(create_room));
            }
        }
        let app = App::new()
            // Cache all requests to paths in /static otherwise don't cache
            .wrap_fn(|req, srv| {
                let is_cards = req.path() == "/cards.json";
                let is_static = req.path().starts_with("/static") || req.path().ends_with(".wasm");
                let is_serviceworker = req.path() == "/service-worker.js";
                let cache_static = match (is_static, is_serviceworker) {
                    _ if is_cards => CacheControl(vec![CacheDirective::NoStore]).to_string(),
                    (true, _) => CacheControl(vec![
                        CacheDirective::MaxAge(86400),
                        CacheDirective::Public,
                        CacheDirective::Extension("immutable".to_string(), None),
                    ])
                    .to_string(),
                    (false, false) => CacheControl(vec![CacheDirective::Extension(
                        "s-maxage".to_owned(),
                        Some("300".to_owned()),
                    )])
                    .to_string(),
                    (false, true) => CacheControl(vec![
                        CacheDirective::Extension(
                            "stale-if-error".to_owned(),
                            Some("86400".to_owned()),
                        ),
                        CacheDirective::Extension("must-revalidate".to_owned(), None),
                    ])
                    .to_string(),
                };
                let fut = srv.call(req);
                async {
                    let mut res = fut.await?;
                    let cache_control: HeaderValue =
                        HeaderValue::try_from(cache_static).expect("Oops");
                    res.headers_mut().insert(CACHE_CONTROL, cache_control);
                    Ok(res)
                }
            })
            .app_data(data.clone())
            .app_data(cards_json.clone())
            .route("/cards.json", web::get().to(cards_file))
            .service(factory);
        match built_path.exists() {
            true => app.service(Files::new("/", built_path).index_file("index.html")),
            false => app,
        }
    })
    .bind(host)?
    .run()
    .await
}

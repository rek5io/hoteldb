use std::{sync::Arc, time::Duration};

use axum::{
    Router, middleware,
    routing::{any, get, post},
};
use clap::{Arg, ArgAction, Command};
use hoteldb::*;

fn main() {
    let mut db_cmd = Command::new("db")
        .about("Database commands")
        .subcommand(
            Command::new("init").about("Initialize the database").arg(
                Arg::new("seed")
                    .long("seed")
                    .help("Seed the database")
                    .action(ArgAction::SetTrue),
            ),
        )
        .subcommand(Command::new("drop").about("delete all tables from the database"))
        .subcommand(Command::new("dump").about("dump all tables from the database"));

    let matches = Command::new("")
        .about("hoteldb backend")
        .subcommand(db_cmd.clone())
        .arg(
            Arg::new("debug")
                .long("debug")
                .short('d')
                .help("enable debug info")
                .action(ArgAction::SetTrue),
        )
        .get_matches();

    if matches.get_flag("debug") {
        env_logger::Builder::from_default_env()
            .filter_level(log::LevelFilter::Debug)
            .init();
    }

    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap();

    let database_url = "postgres://postgres:admin@localhost:5432/hoteldb";

    rt.block_on(async move {
        let pool = sqlx::postgres::PgPoolOptions::new()
            .max_connections(15)
            .connect_lazy(database_url)
            .unwrap();

        if let Some(matches) = matches.subcommand_matches("db") {
            if let Err(_) = tokio::time::timeout(Duration::from_secs(5), async {
                if let Some(_) = matches.subcommand_matches("drop") {
                    db::drop(&pool).await.unwrap();
                } else if let Some(matches) = matches.subcommand_matches("init") {
                    log::info!("init db");
                    db::drop(&pool).await.unwrap();
                    db::define(&pool).await.unwrap();

                    if matches.get_flag("seed") {
                        log::info!("seed db");
                        db::seed(&pool).await.unwrap();
                    }
                } else if let Some(_) = matches.subcommand_matches("dump") {
                    log::info!("dump db");
                    println!("{:#?}", db::dump(&pool).await);
                } else {
                    db_cmd.print_help().unwrap();
                }
            })
            .await
            {
                eprintln!("db operation timed out");
            }
        } else {
            let state = AppState {
                pool: pool,
                matches: Arc::new(matches),
                auth: Arc::new(auth::Auth::new()),
            };

            let auth_1 = state.auth.clone();
            tokio::spawn(async move {
                loop {
                    auth_1.drop_expired().await;
                    tokio::time::sleep(Duration::from_secs(1)).await;
                }
            });

            let api_v1: Router<AppState> = Router::new()
                .route("/test", get(test))
                .merge(
                    Router::new()
                        .route("/dump", get(dump))
                        .layer(middleware::from_fn_with_state(state.clone(), admin_layer)),
                )
                .route("/login", post(log_in))
                .route("/logout", post(log_out))
                .merge(api::router(state.clone()));

            let router = Router::new()
                .nest("/api", Router::new().nest("/v1", api_v1))
                .route("/", get(home_page))
                .fallback(any(unknown))
                .with_state(state);

            let listener = tokio::net::TcpListener::bind("0.0.0.0:3001").await.unwrap();

            log::info!("axum start");
            axum::serve(listener, router).await.unwrap();
        }
    })
}

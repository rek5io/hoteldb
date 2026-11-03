#![allow(non_snake_case)]

use axum::{
    Json, Router,
    extract::Path,
    extract::State,
    http::StatusCode,
    routing::{self, get},
};

use super::AppState;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use sqlx::PgPool;

pub fn router() -> Router<AppState> {
    Router::new()
        .nest("/adresses", adresses::router())
        .nest("/hotels", hotels::router())
        .nest("/discounts/fixed", discounts::fixed::router())
        .nest("/discounts/occasional", discounts::occasional::router())
        .nest("/rooms/types", rooms::types::router())
        .nest("/rooms", rooms::router())
        .nest("/age_discounts", age_discounts::router())
        .nest("/permissions", permissions::router())
        .nest("/accounts", accounts::router())
        .nest("/clients", clients::router())
        .nest("/employees", employees::router())
        .nest("/reservations", reservations::router())
}

pub mod adresses {
    use super::*;

    #[derive(Debug, Serialize, Deserialize, FromRow)]
    pub struct Adress {
        pub id: i32,
        pub Miejscowsc: Option<String>,
        pub Ulica: Option<String>,
        pub KodPocztowy: Option<i32>,
    }

    #[derive(Debug, Deserialize)]
    pub struct CreateAdress {
        pub Miejscowsc: Option<String>,
        pub Ulica: Option<String>,
        pub KodPocztowy: Option<i32>,
    }

    pub fn router() -> Router<AppState> {
        Router::new()
            .route("/", get(get_all).post(create))
            .route("/{id}", get(get_one).delete(delete))
    }

    pub async fn delete_table(pool: &PgPool, id: i32) -> Result<Adress, sqlx::Error> {
        println!("Deleting id: {id}");
        sqlx::query_as::<_, Adress>(r#"DELETE FROM "AdresySlownik" WHERE id = $1 RETURNING *"#)
            .bind(id)
            .fetch_one(pool)
            .await
    }

    async fn delete(
        State(state): State<AppState>,
        Path(id): Path<i32>,
    ) -> Result<Json<Adress>, StatusCode> {
        let data = delete_table(&state.pool, id)
            .await
            .map_err(|_| StatusCode::NOT_FOUND)?;
        Ok(Json(data))
    }

    pub async fn load_one(pool: &PgPool, id: i32) -> Result<Adress, sqlx::Error> {
        sqlx::query_as::<_, Adress>(
            r#"
            SELECT id, "Miejscowsc", "Ulica", "KodPocztowy"
            FROM "AdresySlownik"
            WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_one(pool)
        .await
    }

    async fn get_one(
        State(state): State<AppState>,
        Path(id): Path<i32>,
    ) -> Result<Json<Adress>, StatusCode> {
        let data = load_one(&state.pool, id)
            .await
            .map_err(|_| StatusCode::NOT_FOUND)?;
        Ok(Json(data))
    }

    pub async fn load_all(pool: &PgPool) -> Result<Vec<Adress>, sqlx::Error> {
        sqlx::query_as::<_, Adress>(
            r#"
            SELECT id, "Miejscowsc", "Ulica", "KodPocztowy"
            FROM "AdresySlownik"
            ORDER BY id
            "#,
        )
        .fetch_all(pool)
        .await
    }

    async fn get_all(State(state): State<AppState>) -> Result<Json<Vec<Adress>>, StatusCode> {
        let data = load_all(&state.pool)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        Ok(Json(data))
    }

    pub async fn create_table(pool: &PgPool, table: CreateAdress) -> Result<Adress, sqlx::Error> {
        sqlx::query_as::<_, Adress>(
            r#"
            INSERT INTO "AdresySlownik" ("Miejscowsc", "Ulica", "KodPocztowy")
            VALUES ($1, $2, $3)
            RETURNING id, "Miejscowsc", "Ulica", "KodPocztowy"
            "#,
        )
        .bind(table.Miejscowsc)
        .bind(table.Ulica)
        .bind(table.KodPocztowy)
        .fetch_one(pool)
        .await
    }

    async fn create(
        State(state): State<AppState>,
        Json(input): Json<CreateAdress>,
    ) -> Result<(StatusCode, Json<Adress>), StatusCode> {
        let data = create_table(&state.pool, input)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        Ok((StatusCode::CREATED, Json(data)))
    }
}

pub mod hotels {
    use super::*;

    #[derive(Debug, Serialize, Deserialize, FromRow)]
    pub struct Hotel {
        pub id: i32,
        pub Adres: i32,
    }

    #[derive(Debug, Deserialize)]
    pub struct CreateHotel {
        pub Adres: i32,
    }

    pub fn router() -> Router<AppState> {
        Router::new()
            .route("/", get(get_all).post(create))
            .route("/{id}", get(get_one).delete(delete))
    }

    pub async fn delete_table(pool: &PgPool, id: i32) -> Result<Hotel, sqlx::Error> {
        sqlx::query_as(r#"DELETE FROM "Hotele" WHERE id = $1 RETURNING *"#)
            .bind(id)
            .fetch_one(pool)
            .await
    }

    async fn delete(
        State(state): State<AppState>,
        Path(id): Path<i32>,
    ) -> Result<Json<Hotel>, StatusCode> {
        let data = delete_table(&state.pool, id)
            .await
            .map_err(|_| StatusCode::NOT_FOUND)?;
        Ok(Json(data))
    }

    pub async fn load_one(pool: &PgPool, id: i32) -> Result<Hotel, sqlx::Error> {
        sqlx::query_as::<_, Hotel>(
            r#"
            SELECT id, "Adres"
            FROM "Hotele"
            WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_one(pool)
        .await
    }

    async fn get_one(
        State(state): State<AppState>,
        Path(id): Path<i32>,
    ) -> Result<Json<Hotel>, StatusCode> {
        let data = load_one(&state.pool, id)
            .await
            .map_err(|_| StatusCode::NOT_FOUND)?;
        Ok(Json(data))
    }

    pub async fn load_all(pool: &PgPool) -> Result<Vec<Hotel>, sqlx::Error> {
        sqlx::query_as::<_, Hotel>(
            r#"
            SELECT id, "Adres"
            FROM "Hotele"
            ORDER BY id
        "#,
        )
        .fetch_all(pool)
        .await
    }

    async fn get_all(State(state): State<AppState>) -> Result<Json<Vec<Hotel>>, StatusCode> {
        let data = load_all(&state.pool)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        Ok(Json(data))
    }

    pub async fn create_table(pool: &PgPool, table: CreateHotel) -> Result<Hotel, sqlx::Error> {
        sqlx::query_as::<_, Hotel>(
            r#"
            INSERT INTO "Hotele" ("Adres")
            VALUES ($1)
            RETURNING id, "Adres"
            "#,
        )
        .bind(table.Adres)
        .fetch_one(pool)
        .await
    }

    async fn create(
        State(state): State<AppState>,
        Json(input): Json<CreateHotel>,
    ) -> Result<(StatusCode, Json<Hotel>), StatusCode> {
        let data = create_table(&state.pool, input)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        Ok((StatusCode::CREATED, Json(data)))
    }
}

pub mod discounts {
    use super::*;

    pub mod fixed {
        use super::*;

        #[derive(Debug, Serialize, Deserialize, FromRow)]
        pub struct StalePrzeceny {
            pub id: i32,
            pub Typ: Option<String>,
            pub LiczbaDob: Option<i32>,
            pub PoziomZnizki: Option<i32>,
        }

        #[derive(Debug, Deserialize)]
        pub struct CreateStalePrzeceny {
            pub Typ: Option<String>,
            pub LiczbaDob: Option<i32>,
            pub PoziomZnizki: Option<i32>,
        }

        pub fn router() -> Router<AppState> {
            Router::new()
                .route("/", get(get_all).post(create))
                .route("/{id}", get(get_one).delete(delete))
        }

        pub async fn delete_table(pool: &PgPool, id: i32) -> Result<StalePrzeceny, sqlx::Error> {
            sqlx::query_as(r#"DELETE FROM "StalePrzeceny" WHERE id = $1 RETURNING *"#)
                .bind(id)
                .fetch_one(pool)
                .await
        }

        async fn delete(
            State(state): State<AppState>,
            Path(id): Path<i32>,
        ) -> Result<Json<StalePrzeceny>, StatusCode> {
            let data = delete_table(&state.pool, id)
                .await
                .map_err(|_| StatusCode::NOT_FOUND)?;
            Ok(Json(data))
        }

        pub async fn load_one(pool: &PgPool, id: i32) -> Result<StalePrzeceny, sqlx::Error> {
            sqlx::query_as::<_, StalePrzeceny>(
                r#"
                SELECT id, "Typ", "LiczbaDob", "PoziomZnizki"
                FROM "StalePrzeceny"
                WHERE id = $1
                "#,
            )
            .bind(id)
            .fetch_one(pool)
            .await
        }

        async fn get_one(
            State(state): State<AppState>,
            Path(id): Path<i32>,
        ) -> Result<Json<StalePrzeceny>, StatusCode> {
            let data = load_one(&state.pool, id)
                .await
                .map_err(|_| StatusCode::NOT_FOUND)?;
            Ok(Json(data))
        }

        pub async fn load_all(pool: &PgPool) -> Result<Vec<StalePrzeceny>, sqlx::Error> {
            sqlx::query_as::<_, StalePrzeceny>(
                r#"
                SELECT id, "Typ", "LiczbaDob", "PoziomZnizki"
                FROM "StalePrzeceny"
                ORDER BY id
                "#,
            )
            .fetch_all(pool)
            .await
        }

        async fn get_all(
            State(state): State<AppState>,
        ) -> Result<Json<Vec<StalePrzeceny>>, StatusCode> {
            let data = load_all(&state.pool)
                .await
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
            Ok(Json(data))
        }

        pub async fn create_table(
            pool: &PgPool,
            table: CreateStalePrzeceny,
        ) -> Result<StalePrzeceny, sqlx::Error> {
            sqlx::query_as::<_, StalePrzeceny>(
                r#"
                INSERT INTO "StalePrzeceny" ("Typ", "LiczbaDob", "PoziomZnizki")
                VALUES ($1, $2, $3)
                RETURNING id, "Typ", "LiczbaDob", "PoziomZnizki"
                "#,
            )
            .bind(table.Typ)
            .bind(table.LiczbaDob)
            .bind(table.PoziomZnizki)
            .fetch_one(pool)
            .await
        }

        async fn create(
            State(state): State<AppState>,
            Json(input): Json<CreateStalePrzeceny>,
        ) -> Result<(StatusCode, Json<StalePrzeceny>), StatusCode> {
            let data = create_table(&state.pool, input)
                .await
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
            Ok((StatusCode::CREATED, Json(data)))
        }
    }

    pub mod occasional {
        use super::*;

        #[derive(Debug, Serialize, Deserialize, FromRow)]
        pub struct PrzecenyOkazjonalne {
            pub id: i32,
            pub Typ: Option<String>,
            pub LiczbaDob: Option<i32>,
            pub PoziomZnizki: Option<i32>,
        }

        #[derive(Debug, Deserialize)]
        pub struct CreatePrzecenyOkazjonalne {
            pub Typ: Option<String>,
            pub LiczbaDob: Option<i32>,
            pub PoziomZnizki: Option<i32>,
        }

        pub fn router() -> Router<AppState> {
            Router::new()
                .route("/", get(get_all).post(create))
                .route("/{id}", get(get_one))
                .route("/delete/{id}", routing::delete(delete))
        }

        pub async fn delete_table(
            pool: &PgPool,
            id: i32,
        ) -> Result<PrzecenyOkazjonalne, sqlx::Error> {
            sqlx::query_as(r#"DELETE FROM "PrzecenyOkazjonalne" WHERE id = $1 RETURNING *"#)
                .bind(id)
                .fetch_one(pool)
                .await
        }

        async fn delete(
            State(state): State<AppState>,
            Path(id): Path<i32>,
        ) -> Result<Json<PrzecenyOkazjonalne>, StatusCode> {
            let data = delete_table(&state.pool, id)
                .await
                .map_err(|_| StatusCode::NOT_FOUND)?;
            Ok(Json(data))
        }

        pub async fn load_one(pool: &PgPool, id: i32) -> Result<PrzecenyOkazjonalne, sqlx::Error> {
            sqlx::query_as::<_, PrzecenyOkazjonalne>(
                r#"
                SELECT id, "Typ", "LiczbaDob", "PoziomZnizki"
                FROM "PrzecenyOkazjonalne"
                WHERE id = $1
                "#,
            )
            .bind(id)
            .fetch_one(pool)
            .await
        }

        async fn get_one(
            State(state): State<AppState>,
            Path(id): Path<i32>,
        ) -> Result<Json<PrzecenyOkazjonalne>, StatusCode> {
            let data = load_one(&state.pool, id)
                .await
                .map_err(|_| StatusCode::NOT_FOUND)?;

            Ok(Json(data))
        }

        pub async fn load_all(pool: &PgPool) -> Result<Vec<PrzecenyOkazjonalne>, sqlx::Error> {
            sqlx::query_as::<_, PrzecenyOkazjonalne>(
                r#"
                SELECT id, "Typ", "LiczbaDob", "PoziomZnizki"
                FROM "PrzecenyOkazjonalne"
                ORDER BY id
                "#,
            )
            .fetch_all(pool)
            .await
        }

        async fn get_all(
            State(state): State<AppState>,
        ) -> Result<Json<Vec<PrzecenyOkazjonalne>>, StatusCode> {
            let data = load_all(&state.pool)
                .await
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
            Ok(Json(data))
        }

        pub async fn create_table(
            pool: &PgPool,
            table: CreatePrzecenyOkazjonalne,
        ) -> Result<PrzecenyOkazjonalne, sqlx::Error> {
            sqlx::query_as::<_, PrzecenyOkazjonalne>(
                r#"
                INSERT INTO "PrzecenyOkazjonalne" ("Typ", "LiczbaDob", "PoziomZnizki")
                VALUES ($1, $2, $3)
                RETURNING id, "Typ", "LiczbaDob", "PoziomZnizki"
                "#,
            )
            .bind(table.Typ)
            .bind(table.LiczbaDob)
            .bind(table.PoziomZnizki)
            .fetch_one(pool)
            .await
        }

        async fn create(
            State(state): State<AppState>,
            Json(input): Json<CreatePrzecenyOkazjonalne>,
        ) -> Result<(StatusCode, Json<PrzecenyOkazjonalne>), StatusCode> {
            let data = create_table(&state.pool, input)
                .await
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
            Ok((StatusCode::CREATED, Json(data)))
        }
    }
}

pub mod rooms {
    use super::*;

    pub mod types {
        use super::*;

        #[derive(Debug, Serialize, Deserialize, FromRow)]
        pub struct TypyPokoi {
            pub id: i32,
            pub Typ: Option<String>,
            pub StalaPrzecena: Option<i32>,
            pub PrzecenaOkazjonalna: Option<i32>,
        }

        #[derive(Debug, Deserialize)]
        pub struct CreateTypyPokoi {
            pub Typ: Option<String>,
            pub StalaPrzecena: Option<i32>,
            pub PrzecenaOkazjonalna: Option<i32>,
        }

        pub fn router() -> Router<AppState> {
            Router::new()
                .route("/", get(get_all).post(create))
                .route("/{id}", get(get_one).delete(delete))
        }

        pub async fn delete_table(pool: &PgPool, id: i32) -> Result<TypyPokoi, sqlx::Error> {
            sqlx::query_as(r#"DELETE FROM "TypyPokoi" WHERE id = $1 RETURNING *"#)
                .bind(id)
                .fetch_one(pool)
                .await
        }

        async fn delete(
            State(state): State<AppState>,
            Path(id): Path<i32>,
        ) -> Result<Json<TypyPokoi>, StatusCode> {
            let data = delete_table(&state.pool, id)
                .await
                .map_err(|_| StatusCode::NOT_FOUND)?;
            Ok(Json(data))
        }

        pub async fn load_one(pool: &PgPool, id: i32) -> Result<TypyPokoi, sqlx::Error> {
            sqlx::query_as::<_, TypyPokoi>(
                r#"
                SELECT id, "Typ", "StalaPrzecena", "PrzecenaOkazjonalna"
                FROM "TypyPokoi"
                WHERE id = $1
                "#,
            )
            .bind(id)
            .fetch_one(pool)
            .await
        }

        async fn get_one(
            State(state): State<AppState>,
            Path(id): Path<i32>,
        ) -> Result<Json<TypyPokoi>, StatusCode> {
            let data = load_one(&state.pool, id)
                .await
                .map_err(|_| StatusCode::NOT_FOUND)?;
            Ok(Json(data))
        }

        pub async fn load_all(pool: &PgPool) -> Result<Vec<TypyPokoi>, sqlx::Error> {
            sqlx::query_as::<_, TypyPokoi>(
                r#"
                SELECT id, "Typ", "StalaPrzecena", "PrzecenaOkazjonalna"
                FROM "TypyPokoi"
                ORDER BY id
                "#,
            )
            .fetch_all(pool)
            .await
        }

        async fn get_all(
            State(state): State<AppState>,
        ) -> Result<Json<Vec<TypyPokoi>>, StatusCode> {
            let data = load_all(&state.pool)
                .await
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
            Ok(Json(data))
        }

        pub async fn create_table(
            pool: &PgPool,
            table: CreateTypyPokoi,
        ) -> Result<TypyPokoi, sqlx::Error> {
            sqlx::query_as::<_, TypyPokoi>(
                r#"
                INSERT INTO "TypyPokoi" ("Typ", "StalaPrzecena", "PrzecenaOkazjonalna")
                VALUES ($1, $2, $3)
                RETURNING id, "Typ", "StalaPrzecena", "PrzecenaOkazjonalna"
                "#,
            )
            .bind(table.Typ)
            .bind(table.StalaPrzecena)
            .bind(table.PrzecenaOkazjonalna)
            .fetch_one(pool)
            .await
        }

        async fn create(
            State(state): State<AppState>,
            Json(input): Json<CreateTypyPokoi>,
        ) -> Result<(StatusCode, Json<TypyPokoi>), StatusCode> {
            let data = create_table(&state.pool, input)
                .await
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
            Ok((StatusCode::CREATED, Json(data)))
        }
    }

    #[derive(Debug, Serialize, Deserialize, FromRow)]
    pub struct Pokoj {
        pub id: i32,
        pub Typ: Option<i32>,
        pub Hotel: Option<i32>,
        pub CenaZaNoc: Option<f64>,
    }

    #[derive(Debug, Deserialize)]
    pub struct CreatePokoj {
        pub Typ: Option<i32>,
        pub Hotel: Option<i32>,
        pub CenaZaNoc: Option<f64>,
    }

    pub fn router() -> Router<AppState> {
        Router::new()
            .route("/", get(get_all).post(create))
            .route("/{id}", get(get_one).delete(delete))
    }

    pub async fn delete_table(pool: &PgPool, id: i32) -> Result<Pokoj, sqlx::Error> {
        sqlx::query_as(r#"DELETE FROM "Pokoje" WHERE id = $1 RETURNING *"#)
            .bind(id)
            .fetch_one(pool)
            .await
    }

    async fn delete(
        State(state): State<AppState>,
        Path(id): Path<i32>,
    ) -> Result<Json<Pokoj>, StatusCode> {
        let data = delete_table(&state.pool, id)
            .await
            .map_err(|_| StatusCode::NOT_FOUND)?;
        Ok(Json(data))
    }

    pub async fn load_one(pool: &PgPool, id: i32) -> Result<Pokoj, sqlx::Error> {
        sqlx::query_as::<_, Pokoj>(
            r#"
            SELECT id, "Typ", "Hotel", "CenaZaNoc"
            FROM "Pokoje"
            WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_one(pool)
        .await
    }

    async fn get_one(
        State(state): State<AppState>,
        Path(id): Path<i32>,
    ) -> Result<Json<Pokoj>, StatusCode> {
        let data = load_one(&state.pool, id)
            .await
            .map_err(|_| StatusCode::NOT_FOUND)?;

        Ok(Json(data))
    }

    pub async fn load_all(pool: &PgPool) -> Result<Vec<Pokoj>, sqlx::Error> {
        sqlx::query_as::<_, Pokoj>(
            r#"
            SELECT id, "Typ", "Hotel", "CenaZaNoc"
            FROM "Pokoje"
            ORDER BY id
            "#,
        )
        .fetch_all(pool)
        .await
    }

    async fn get_all(State(state): State<AppState>) -> Result<Json<Vec<Pokoj>>, StatusCode> {
        let data = load_all(&state.pool)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        Ok(Json(data))
    }

    pub async fn create_table(pool: &PgPool, table: CreatePokoj) -> Result<Pokoj, sqlx::Error> {
        sqlx::query_as::<_, Pokoj>(
            r#"
            INSERT INTO "Pokoje" ("Typ", "Hotel", "CenaZaNoc")
            VALUES ($1, $2, $3)
            RETURNING id, "Typ", "Hotel", "CenaZaNoc"
            "#,
        )
        .bind(table.Typ)
        .bind(table.Hotel)
        .bind(table.CenaZaNoc)
        .fetch_one(pool)
        .await
    }

    async fn create(
        State(state): State<AppState>,
        Json(input): Json<CreatePokoj>,
    ) -> Result<(StatusCode, Json<Pokoj>), StatusCode> {
        let data = create_table(&state.pool, input)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        Ok((StatusCode::CREATED, Json(data)))
    }
}

pub mod age_discounts {
    use super::*;

    #[derive(Debug, Serialize, Deserialize, FromRow)]
    pub struct UlgiZwWieku {
        pub Wiek: i32,
        pub PoziomUlgi: Option<i32>,
    }

    #[derive(Debug, Serialize, Deserialize)]
    pub struct CreateUlgiZwWieku {
        pub Wiek: i32,
        pub PoziomUlgi: Option<i32>,
    }

    pub fn router() -> Router<AppState> {
        Router::new()
            .route("/", get(get_all).post(create))
            .route("/{wiek}", get(get_one).delete(delete))
    }

    pub async fn delete_table(pool: &PgPool, id: i32) -> Result<UlgiZwWieku, sqlx::Error> {
        sqlx::query_as(r#"DELETE FROM "UlgiZwWieku" WHERE Wiek = $1 RETURNING *"#)
            .bind(id)
            .fetch_one(pool)
            .await
    }

    async fn delete(
        State(state): State<AppState>,
        Path(id): Path<i32>,
    ) -> Result<Json<UlgiZwWieku>, StatusCode> {
        let data = delete_table(&state.pool, id)
            .await
            .map_err(|_| StatusCode::NOT_FOUND)?;
        Ok(Json(data))
    }

    pub async fn load_one(pool: &PgPool, wiek: i32) -> Result<UlgiZwWieku, sqlx::Error> {
        sqlx::query_as::<_, UlgiZwWieku>(
            r#"SELECT "Wiek", "PoziomUlgi"
               FROM "UlgiZwWieku"
               WHERE "Wiek" = $1"#,
        )
        .bind(wiek)
        .fetch_one(pool)
        .await
    }

    pub async fn load_all(pool: &PgPool) -> Result<Vec<UlgiZwWieku>, sqlx::Error> {
        sqlx::query_as::<_, UlgiZwWieku>(
            r#"SELECT "Wiek", "PoziomUlgi"
               FROM "UlgiZwWieku"
               ORDER BY "Wiek""#,
        )
        .fetch_all(pool)
        .await
    }

    pub async fn create_table(
        pool: &PgPool,
        table: CreateUlgiZwWieku,
    ) -> Result<UlgiZwWieku, sqlx::Error> {
        sqlx::query_as::<_, UlgiZwWieku>(
            r#"
            INSERT INTO "UlgiZwWieku" ("Wiek", "PoziomUlgi")
            VALUES ($1, $2)
            RETURNING "Wiek", "PoziomUlgi"
            "#,
        )
        .bind(table.Wiek)
        .bind(table.PoziomUlgi)
        .fetch_one(pool)
        .await
    }

    async fn get_one(
        State(state): State<AppState>,
        Path(wiek): Path<i32>,
    ) -> Result<Json<UlgiZwWieku>, StatusCode> {
        let item = load_one(&state.pool, wiek)
            .await
            .map_err(|_| StatusCode::NOT_FOUND)?;
        Ok(Json(item))
    }

    async fn get_all(State(state): State<AppState>) -> Result<Json<Vec<UlgiZwWieku>>, StatusCode> {
        let items = load_all(&state.pool)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        Ok(Json(items))
    }

    async fn create(
        State(state): State<AppState>,
        Json(payload): Json<CreateUlgiZwWieku>,
    ) -> Result<(StatusCode, Json<UlgiZwWieku>), StatusCode> {
        let item = create_table(&state.pool, payload)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        Ok((StatusCode::CREATED, Json(item)))
    }
}

pub mod permissions {
    use super::*;

    #[derive(Debug, Serialize, Deserialize, FromRow)]
    pub struct Permisje {
        pub id: i32,
        pub Klient: Option<i32>,
        pub Pracownik: Option<i32>,
        pub ObslugaTechniczna: Option<i32>,
        pub Administacja: Option<i32>,
    }

    #[derive(Debug, Serialize, Deserialize)]
    pub struct CreatePermisje {
        pub Klient: Option<i32>,
        pub Pracownik: Option<i32>,
        pub ObslugaTechniczna: Option<i32>,
        pub Administacja: Option<i32>,
    }

    pub fn router() -> Router<AppState> {
        Router::new()
            .route("/", get(get_all).post(create))
            .route("/{id}", get(get_one).delete(delete))
    }

    pub async fn delete_table(pool: &PgPool, id: i32) -> Result<Permisje, sqlx::Error> {
        sqlx::query_as(r#"DELETE FROM "Permisje" WHERE id = $1 RETURNING *"#)
            .bind(id)
            .fetch_one(pool)
            .await
    }

    async fn delete(
        State(state): State<AppState>,
        Path(id): Path<i32>,
    ) -> Result<Json<Permisje>, StatusCode> {
        let data = delete_table(&state.pool, id)
            .await
            .map_err(|_| StatusCode::NOT_FOUND)?;
        Ok(Json(data))
    }

    pub async fn load_one(pool: &PgPool, id: i32) -> Result<Permisje, sqlx::Error> {
        sqlx::query_as::<_, Permisje>(
            r#"
            SELECT "id", "Klient", "Pracownik", "ObslugaTechniczna", "Administacja"
            FROM "Permisje"
            WHERE "id" = $1
            "#,
        )
        .bind(id)
        .fetch_one(pool)
        .await
    }

    pub async fn load_all(pool: &PgPool) -> Result<Vec<Permisje>, sqlx::Error> {
        sqlx::query_as::<_, Permisje>(
            r#"
            SELECT "id", "Klient", "Pracownik", "ObslugaTechniczna", "Administacja"
            FROM "Permisje"
            ORDER BY "id"
            "#,
        )
        .fetch_all(pool)
        .await
    }

    pub async fn create_table(
        pool: &PgPool,
        table: CreatePermisje,
    ) -> Result<Permisje, sqlx::Error> {
        sqlx::query_as::<_, Permisje>(
            r#"
            INSERT INTO "Permisje" ("Klient", "Pracownik", "ObslugaTechniczna", "Administacja")
            VALUES ($1, $2, $3, $4)
            RETURNING "id", "Klient", "Pracownik", "ObslugaTechniczna", "Administacja"
            "#,
        )
        .bind(table.Klient)
        .bind(table.Pracownik)
        .bind(table.ObslugaTechniczna)
        .bind(table.Administacja)
        .fetch_one(pool)
        .await
    }

    async fn get_one(
        State(state): State<AppState>,
        Path(id): Path<i32>,
    ) -> Result<Json<Permisje>, StatusCode> {
        let item = load_one(&state.pool, id)
            .await
            .map_err(|_| StatusCode::NOT_FOUND)?;
        Ok(Json(item))
    }

    async fn get_all(State(state): State<AppState>) -> Result<Json<Vec<Permisje>>, StatusCode> {
        let items = load_all(&state.pool)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        Ok(Json(items))
    }

    async fn create(
        State(state): State<AppState>,
        Json(payload): Json<CreatePermisje>,
    ) -> Result<(StatusCode, Json<Permisje>), StatusCode> {
        let item = create_table(&state.pool, payload)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        Ok((StatusCode::CREATED, Json(item)))
    }
}

pub mod accounts {
    use super::*;

    #[derive(Debug, Serialize, Deserialize, FromRow)]
    pub struct Konto {
        pub id: i32,
        pub Login: Option<String>,
        pub PassHash: Option<String>,
        pub Email: Option<String>,
        pub Permisje: Option<i32>,
    }

    #[derive(Debug, Serialize, Deserialize)]
    pub struct CreateKonto {
        pub Login: Option<String>,
        pub PassHash: Option<String>,
        pub Email: Option<String>,
        pub Permisje: Option<i32>,
    }

    pub fn router() -> Router<AppState> {
        Router::new()
            .route("/", get(get_all).post(create))
            .route("/{id}", get(get_one).delete(delete))
    }

    pub async fn delete_table(pool: &PgPool, id: i32) -> Result<Konto, sqlx::Error> {
        sqlx::query_as(r#"DELETE FROM "Konto" WHERE id = $1 RETURNING *"#)
            .bind(id)
            .fetch_one(pool)
            .await
    }

    async fn delete(
        State(state): State<AppState>,
        Path(id): Path<i32>,
    ) -> Result<Json<Konto>, StatusCode> {
        let data = delete_table(&state.pool, id)
            .await
            .map_err(|_| StatusCode::NOT_FOUND)?;
        Ok(Json(data))
    }

    pub async fn load_one(pool: &PgPool, id: i32) -> Result<Konto, sqlx::Error> {
        sqlx::query_as::<_, Konto>(
            r#"
            SELECT "id", "Login", "PassHash", "Email", "Permisje"
            FROM "Konto"
            WHERE "id" = $1
            "#,
        )
        .bind(id)
        .fetch_one(pool)
        .await
    }

    pub async fn load_all(pool: &PgPool) -> Result<Vec<Konto>, sqlx::Error> {
        sqlx::query_as::<_, Konto>(
            r#"
            SELECT "id", "Login", "PassHash", "Email", "Permisje"
            FROM "Konto"
            ORDER BY "id"
            "#,
        )
        .fetch_all(pool)
        .await
    }

    pub async fn create_table(pool: &PgPool, table: CreateKonto) -> Result<Konto, sqlx::Error> {
        sqlx::query_as::<_, Konto>(
            r#"
            INSERT INTO "Konto" ("Login", "PassHash", "Email", "Permisje")
            VALUES ($1, $2, $3, $4)
            RETURNING "id", "Login", "PassHash", "Email", "Permisje"
            "#,
        )
        .bind(table.Login)
        .bind(table.PassHash)
        .bind(table.Email)
        .bind(table.Permisje)
        .fetch_one(pool)
        .await
    }

    async fn get_one(
        State(state): State<AppState>,
        Path(id): Path<i32>,
    ) -> Result<Json<Konto>, StatusCode> {
        let item = load_one(&state.pool, id)
            .await
            .map_err(|_| StatusCode::NOT_FOUND)?;
        Ok(Json(item))
    }

    async fn get_all(State(state): State<AppState>) -> Result<Json<Vec<Konto>>, StatusCode> {
        let items = load_all(&state.pool)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        Ok(Json(items))
    }

    async fn create(
        State(state): State<AppState>,
        Json(payload): Json<CreateKonto>,
    ) -> Result<(StatusCode, Json<Konto>), StatusCode> {
        let item = create_table(&state.pool, payload)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        Ok((StatusCode::CREATED, Json(item)))
    }
}

pub mod clients {
    use super::*;

    #[allow(non_snake_case)]
    #[derive(Debug, Serialize, Deserialize, FromRow)]
    pub struct Klient {
        pub id: i32,
        pub Imie: Option<String>,
        pub Nazwisko: Option<String>,
        pub Wiek: Option<i32>,
        pub Adres: Option<i32>,
        pub PESEL: Option<String>,
        pub IdKonta: Option<i32>,
    }

    #[allow(non_snake_case)]
    #[derive(Debug, Serialize, Deserialize)]
    pub struct CreateKlient {
        pub Imie: Option<String>,
        pub Nazwisko: Option<String>,
        pub Wiek: Option<i32>,
        pub Adres: Option<i32>,
        pub PESEL: Option<String>,
        pub IdKonta: Option<i32>,
    }

    pub fn router() -> Router<AppState> {
        Router::new()
            .route("/", get(get_all).post(create))
            .route("/{id}", get(get_one).delete(delete))
    }

    pub async fn delete_table(pool: &PgPool, id: i32) -> Result<Klient, sqlx::Error> {
        sqlx::query_as(r#"DELETE FROM "Klient" WHERE id = $1 RETURNING *"#)
            .bind(id)
            .fetch_one(pool)
            .await
    }

    async fn delete(
        State(state): State<AppState>,
        Path(id): Path<i32>,
    ) -> Result<Json<Klient>, StatusCode> {
        let data = delete_table(&state.pool, id)
            .await
            .map_err(|_| StatusCode::NOT_FOUND)?;
        Ok(Json(data))
    }

    pub async fn load_one(pool: &PgPool, id: i32) -> Result<Klient, sqlx::Error> {
        sqlx::query_as::<_, Klient>(
            r#"
            SELECT "id", "Imie", "Nazwisko", "Wiek", "Adres", "PESEL", "IdKonta"
            FROM "Klient"
            WHERE "id" = $1
            "#,
        )
        .bind(id)
        .fetch_one(pool)
        .await
    }

    pub async fn load_all(pool: &PgPool) -> Result<Vec<Klient>, sqlx::Error> {
        sqlx::query_as::<_, Klient>(
            r#"
            SELECT "id", "Imie", "Nazwisko", "Wiek", "Adres", "PESEL", "IdKonta"
            FROM "Klient"
            ORDER BY "id"
            "#,
        )
        .fetch_all(pool)
        .await
    }

    pub async fn create_table(pool: &PgPool, table: CreateKlient) -> Result<Klient, sqlx::Error> {
        sqlx::query_as::<_, Klient>(
            r#"
            INSERT INTO "Klient" ("Imie", "Nazwisko", "Wiek", "Adres", "PESEL", "IdKonta")
            VALUES ($1, $2, $3, $4, $5, $6)
            RETURNING "id", "Imie", "Nazwisko", "Wiek", "Adres", "PESEL", "IdKonta"
            "#,
        )
        .bind(table.Imie)
        .bind(table.Nazwisko)
        .bind(table.Wiek)
        .bind(table.Adres)
        .bind(table.PESEL)
        .bind(table.IdKonta)
        .fetch_one(pool)
        .await
    }

    async fn get_one(
        State(state): State<AppState>,
        Path(id): Path<i32>,
    ) -> Result<Json<Klient>, StatusCode> {
        let item = load_one(&state.pool, id)
            .await
            .map_err(|_| StatusCode::NOT_FOUND)?;
        Ok(Json(item))
    }

    async fn get_all(State(state): State<AppState>) -> Result<Json<Vec<Klient>>, StatusCode> {
        let items = load_all(&state.pool)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        Ok(Json(items))
    }

    async fn create(
        State(state): State<AppState>,
        Json(payload): Json<CreateKlient>,
    ) -> Result<(StatusCode, Json<Klient>), StatusCode> {
        let item = create_table(&state.pool, payload)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        Ok((StatusCode::CREATED, Json(item)))
    }
}

pub mod employees {
    use super::*;

    #[derive(Debug, Serialize, Deserialize, FromRow)]
    pub struct Pracownik {
        pub id: i32,
        pub Stanowisko: Option<i32>,
        pub Imie: Option<String>,
        pub Nazwisko: Option<String>,
        pub Wiek: Option<i32>,
        pub DataUrodzenia: Option<chrono::NaiveDate>,
        pub Adres: Option<i32>,
        pub PESEL: Option<String>,
        pub StawkaGodzinowa: Option<f64>,
        pub StawkaNadgodziny: Option<f64>,
        pub Premia: Option<i32>,
        pub IdKonta: Option<i32>,
    }

    #[derive(Debug, Serialize, Deserialize)]
    pub struct CreatePracownik {
        pub Stanowisko: Option<i32>,
        pub Imie: Option<String>,
        pub Nazwisko: Option<String>,
        pub Wiek: Option<i32>,
        pub DataUrodzenia: Option<chrono::NaiveDate>,
        pub Adres: Option<i32>,
        pub PESEL: Option<String>,
        pub StawkaGodzinowa: Option<f64>,
        pub StawkaNadgodziny: Option<f64>,
        pub Premia: Option<i32>,
        pub IdKonta: Option<i32>,
    }

    pub fn router() -> Router<AppState> {
        Router::new()
            .route("/", get(get_all).post(create))
            .route("/{id}", get(get_one).delete(delete))
    }

    pub async fn delete_table(pool: &PgPool, id: i32) -> Result<Pracownik, sqlx::Error> {
        sqlx::query_as(r#"DELETE FROM "Pracownik" WHERE id = $1 RETURNING *"#)
            .bind(id)
            .fetch_one(pool)
            .await
    }

    async fn delete(
        State(state): State<AppState>,
        Path(id): Path<i32>,
    ) -> Result<Json<Pracownik>, StatusCode> {
        let data = delete_table(&state.pool, id)
            .await
            .map_err(|_| StatusCode::NOT_FOUND)?;
        Ok(Json(data))
    }

    pub async fn load_one(pool: &PgPool, id: i32) -> Result<Pracownik, sqlx::Error> {
        sqlx::query_as::<_, Pracownik>(
            r#"
            SELECT
                "id", "Stanowisko", "Imie", "Nazwisko", "Wiek",
                "DataUrodzenia", "Adres", "PESEL",
                "StawkaGodzinowa", "StawkaNadgodziny", "Premia", "IdKonta"
            FROM "Pracownik"
            WHERE "id" = $1
            "#,
        )
        .bind(id)
        .fetch_one(pool)
        .await
    }

    pub async fn load_all(pool: &PgPool) -> Result<Vec<Pracownik>, sqlx::Error> {
        sqlx::query_as::<_, Pracownik>(
            r#"
            SELECT
                "id", "Stanowisko", "Imie", "Nazwisko", "Wiek",
                "DataUrodzenia", "Adres", "PESEL",
                "StawkaGodzinowa", "StawkaNadgodziny", "Premia", "IdKonta"
            FROM "Pracownik"
            ORDER BY "id"
            "#,
        )
        .fetch_all(pool)
        .await
    }

    pub async fn create_table(
        pool: &PgPool,
        table: CreatePracownik,
    ) -> Result<Pracownik, sqlx::Error> {
        sqlx::query_as::<_, Pracownik>(
            r#"
            INSERT INTO "Pracownik" (
                "Stanowisko", "Imie", "Nazwisko", "Wiek",
                "DataUrodzenia", "Adres", "PESEL",
                "StawkaGodzinowa", "StawkaNadgodziny", "Premia", "IdKonta"
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
            RETURNING
                "id", "Stanowisko", "Imie", "Nazwisko", "Wiek",
                "DataUrodzenia", "Adres", "PESEL",
                "StawkaGodzinowa", "StawkaNadgodziny", "Premia", "IdKonta"
            "#,
        )
        .bind(table.Stanowisko)
        .bind(table.Imie)
        .bind(table.Nazwisko)
        .bind(table.Wiek)
        .bind(table.DataUrodzenia)
        .bind(table.Adres)
        .bind(table.PESEL)
        .bind(table.StawkaGodzinowa)
        .bind(table.StawkaNadgodziny)
        .bind(table.Premia)
        .bind(table.IdKonta)
        .fetch_one(pool)
        .await
    }

    async fn get_one(
        State(state): State<AppState>,
        Path(id): Path<i32>,
    ) -> Result<Json<Pracownik>, StatusCode> {
        let item = load_one(&state.pool, id)
            .await
            .map_err(|_| StatusCode::NOT_FOUND)?;
        Ok(Json(item))
    }

    async fn get_all(State(state): State<AppState>) -> Result<Json<Vec<Pracownik>>, StatusCode> {
        let items = load_all(&state.pool)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        Ok(Json(items))
    }

    async fn create(
        State(state): State<AppState>,
        Json(payload): Json<CreatePracownik>,
    ) -> Result<(StatusCode, Json<Pracownik>), StatusCode> {
        let item = create_table(&state.pool, payload)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        Ok((StatusCode::CREATED, Json(item)))
    }
}

pub mod reservations {
    use super::*;

    #[derive(Debug, Serialize, Deserialize, FromRow)]
    pub struct Rezerwacja {
        pub id: i32,
        pub Start: Option<chrono::NaiveDate>,
        pub Fini: Option<chrono::NaiveDate>,
        pub Opla: Option<bool>,
    }

    #[derive(Debug, Serialize, Deserialize)]
    pub struct CreateRezerwacja {
        pub id: i32,
        pub Start: Option<chrono::NaiveDate>,
        pub Fini: Option<chrono::NaiveDate>,
        pub Opla: Option<bool>,
    }

    pub fn router() -> Router<AppState> {
        Router::new()
            .route("/", get(get_all).post(create))
            .route("/{id}", get(get_one).delete(delete))
    }

    pub async fn delete_table(pool: &PgPool, id: i32) -> Result<Rezerwacja, sqlx::Error> {
        sqlx::query_as(r#"DELETE FROM "Rezerwacja" WHERE id = $1 RETURNING *"#)
            .bind(id)
            .fetch_one(pool)
            .await
    }

    async fn delete(
        State(state): State<AppState>,
        Path(id): Path<i32>,
    ) -> Result<Json<Rezerwacja>, StatusCode> {
        let data = delete_table(&state.pool, id)
            .await
            .map_err(|_| StatusCode::NOT_FOUND)?;
        Ok(Json(data))
    }

    pub async fn load_one(pool: &PgPool, id: i32) -> Result<Rezerwacja, sqlx::Error> {
        sqlx::query_as::<_, Rezerwacja>(
            r#"
            SELECT "id", "Start", "Fini", "Opla"
            FROM "Rezerwacja"
            WHERE "id" = $1
            "#,
        )
        .bind(id)
        .fetch_one(pool)
        .await
    }

    pub async fn load_all(pool: &PgPool) -> Result<Vec<Rezerwacja>, sqlx::Error> {
        sqlx::query_as::<_, Rezerwacja>(
            r#"
            SELECT "id", "Start", "Fini", "Opla"
            FROM "Rezerwacja"
            ORDER BY "id"
            "#,
        )
        .fetch_all(pool)
        .await
    }

    pub async fn create_table(
        pool: &PgPool,
        table: CreateRezerwacja,
    ) -> Result<Rezerwacja, sqlx::Error> {
        sqlx::query_as::<_, Rezerwacja>(
            r#"
            INSERT INTO "Rezerwacja" ("id", "Start", "Fini", "Opla")
            VALUES ($1, $2, $3, $4)
            RETURNING "id", "Start", "Fini", "Opla"
            "#,
        )
        .bind(table.id)
        .bind(table.Start)
        .bind(table.Fini)
        .bind(table.Opla)
        .fetch_one(pool)
        .await
    }

    async fn get_one(
        State(state): State<AppState>,
        Path(id): Path<i32>,
    ) -> Result<Json<Rezerwacja>, StatusCode> {
        let item = load_one(&state.pool, id)
            .await
            .map_err(|_| StatusCode::NOT_FOUND)?;
        Ok(Json(item))
    }

    async fn get_all(State(state): State<AppState>) -> Result<Json<Vec<Rezerwacja>>, StatusCode> {
        let items = load_all(&state.pool)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        Ok(Json(items))
    }

    async fn create(
        State(state): State<AppState>,
        Json(payload): Json<CreateRezerwacja>,
    ) -> Result<(StatusCode, Json<Rezerwacja>), StatusCode> {
        let item = create_table(&state.pool, payload)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        Ok((StatusCode::CREATED, Json(item)))
    }
}

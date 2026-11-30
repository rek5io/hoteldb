use crate::AppState;
use crate::api::db;
use crate::auth;
use axum::middleware;
use axum::routing::get;
use axum::routing::post;
use axum::{
    Json, Router,
    extract::{Request, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::{Deserialize, Serialize};

pub fn router(state: AppState) -> Router<AppState> {
    Router::new()
        .merge(
            Router::new()
                .route("/dump", get(dump))
                .layer(middleware::from_fn_with_state(
                    state.clone(),
                    crate::auth::admin_layer,
                )),
        )
        .route("/login", post(log_in))
        .route("/logout", post(log_out))
        .route("/register_client_account", post(register_account_client))
        .merge(Router::new().route(
            "/register_account_employee",
            post(register_account_employee),
        ))
}

#[derive(Debug, Deserialize)]
pub struct AuthPayload {
    pub login: String,
    pub password: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AuthToken {
    token: String,
}

pub async fn dump(State(state): State<AppState>, _request: Request) -> Response {
    match crate::db::dump(&state.pool).await {
        Ok(v) => Json(v).into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

pub async fn log_in(State(state): State<AppState>, Json(payload): Json<AuthPayload>) -> Response {
    let account = sqlx::query_as::<_, db::accounts::Konto>(
        r#"
        SELECT "id", "Osoba", "Login", "PassHash", "Email", "Permisje"
        FROM "Konto"
        WHERE "Login" = $1
        "#,
    )
    .bind(&payload.login)
    .fetch_optional(&state.pool)
    .await;

    let account = match account {
        Ok(Some(a)) => a,
        Ok(None) => return StatusCode::UNAUTHORIZED.into_response(),
        Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    };

    if payload.password != account.PassHash {
        return StatusCode::UNAUTHORIZED.into_response();
    }

    let token = state.auth.add_user(auth::AccountId(account.id)).await;
    (StatusCode::OK, Json(AuthToken { token: token.0 })).into_response()
}

pub async fn log_out(State(state): State<AppState>, Json(payload): Json<AuthToken>) -> Response {
    state.auth.drop_token(auth::Token(payload.token)).await;
    StatusCode::OK.into_response()
}

#[allow(non_snake_case)]
#[derive(Debug, Deserialize)]
pub struct RegisterAccountClient {
    pub Imie: String,
    pub Nazwisko: String,
    pub PESEL: String,
    pub DataUrodzenia: chrono::NaiveDate,
    pub Miejscowsc: String,
    pub Ulica: String,
    pub KodPocztowy: String,
    pub Login: String,
    pub Password: String,
    pub Email: String,
}

#[allow(non_snake_case)]
#[derive(Debug, Serialize)]
pub struct RegisterAccountClientResponse {
    pub Login: String,
    pub Email: String,
}

pub async fn register_account_client(
    State(state): State<AppState>,
    Json(payload): Json<RegisterAccountClient>,
) -> Response {
    let mut tx = match state.pool.begin().await {
        Ok(tx) => tx,
        Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    };

    let permissions =
        match db::permissions::find_one(&mut *tx, &auth::Permissions::CLIENT.into_db_permission())
            .await
        {
            Ok(Some(p)) => p,
            _ => {
                let _ = tx.rollback().await;
                return StatusCode::INTERNAL_SERVER_ERROR.into_response();
            }
        };

    let adres = match db::adresses::find_or_create(
        &mut *tx,
        db::adresses::CreateAdress {
            Miejscowsc: payload.Miejscowsc,
            Ulica: payload.Ulica,
            KodPocztowy: payload.KodPocztowy,
        },
    )
    .await
    {
        Ok(a) => a,
        Err(_) => {
            let _ = tx.rollback().await;
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        }
    };

    let osoba = match db::persons::create_table(
        &mut *tx,
        db::persons::CreateOsoba {
            Imie: payload.Imie,
            Nazwisko: payload.Nazwisko,
            PESEL: payload.PESEL,
            DataUrodzenia: payload.DataUrodzenia,
            Adres: adres.id,
        },
    )
    .await
    {
        Ok(osoba) => osoba,
        Err(_) => {
            let _ = tx.rollback().await;
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        }
    };

    let klient =
        match db::clients::create_table(&mut *tx, db::clients::CreateKlient { Osoba: osoba.id })
            .await
        {
            Ok(klient) => klient,
            Err(_) => {
                let _ = tx.rollback().await;
                return StatusCode::INTERNAL_SERVER_ERROR.into_response();
            }
        };

    let konto = match db::accounts::create_table(
        &mut *tx,
        db::accounts::CreateKonto {
            Osoba: klient.Osoba,
            Login: payload.Login,
            PassHash: payload.Password,
            Email: payload.Email,
            Permisje: permissions,
        },
    )
    .await
    {
        Ok(konto) => konto,
        Err(_) => {
            let _ = tx.rollback().await;
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        }
    };

    if tx.commit().await.is_err() {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    }

    (
        StatusCode::CREATED,
        Json(RegisterAccountClientResponse {
            Login: konto.Login,
            Email: konto.Email,
        }),
    )
        .into_response()
}

#[allow(non_snake_case)]
#[derive(Debug, Deserialize)]
pub struct RegisterAccountEmployee {
    pub Imie: String,
    pub Nazwisko: String,
    pub PESEL: String,
    pub DataUrodzenia: chrono::NaiveDate,
    pub Miejscowsc: String,
    pub Ulica: String,
    pub KodPocztowy: String,
    pub Login: String,
    pub Password: String,
    pub Email: String,
    pub Stanowisko: i32,
    pub StawkaGodzinowa: f64,
    pub StawkaNadgodziny: f64,
    pub Premia: i32,
}

#[allow(non_snake_case)]
#[derive(Debug, Serialize)]
pub struct RegisterAccountEmployeeResponse {
    pub Login: String,
    pub Email: String,
}

pub async fn register_account_employee(
    State(state): State<AppState>,
    Json(payload): Json<RegisterAccountEmployee>,
) -> Response {
    let mut tx = match state.pool.begin().await {
        Ok(tx) => tx,
        Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    };

    let permissions = match db::permissions::find_one(
        &mut *tx,
        &auth::Permissions::EMPLOYEE.into_db_permission(),
    )
    .await
    {
        Ok(Some(p)) => p,
        _ => {
            let _ = tx.rollback().await;
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        }
    };

    let adres = match db::adresses::find_or_create(
        &mut *tx,
        db::adresses::CreateAdress {
            Miejscowsc: payload.Miejscowsc,
            Ulica: payload.Ulica,
            KodPocztowy: payload.KodPocztowy,
        },
    )
    .await
    {
        Ok(a) => a,
        Err(_) => {
            let _ = tx.rollback().await;
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        }
    };

    let osoba = match db::persons::create_table(
        &mut *tx,
        db::persons::CreateOsoba {
            Imie: payload.Imie,
            Nazwisko: payload.Nazwisko,
            PESEL: payload.PESEL,
            DataUrodzenia: payload.DataUrodzenia,
            Adres: adres.id,
        },
    )
    .await
    {
        Ok(osoba) => osoba,
        Err(_) => {
            let _ = tx.rollback().await;
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        }
    };

    let pracownik = match db::employees::create_table(
        &mut *tx,
        db::employees::CreatePracownik {
            Osoba: osoba.id,
            Stanowisko: payload.Stanowisko,
            StawkaGodzinowa: payload.StawkaGodzinowa,
            StawkaNadgodziny: payload.StawkaNadgodziny,
            Premia: payload.Premia,
        },
    )
    .await
    {
        Ok(p) => p,
        Err(_) => {
            let _ = tx.rollback().await;
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        }
    };

    let konto = match db::accounts::create_table(
        &mut *tx,
        db::accounts::CreateKonto {
            Osoba: pracownik.Osoba,
            Login: payload.Login,
            PassHash: payload.Password,
            Email: payload.Email,
            Permisje: permissions,
        },
    )
    .await
    {
        Ok(konto) => konto,
        Err(e) => {
            eprintln!("Błąd tworzenia konta: {e:?}");

            if let sqlx::Error::Database(db_err) = &e {
                eprintln!("{:?}", db_err.code());
                eprintln!("{}", db_err.message());
            }

            let _ = tx.rollback().await;
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        }
    };

    if tx.commit().await.is_err() {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    }

    (
        StatusCode::CREATED,
        Json(RegisterAccountEmployeeResponse {
            Login: konto.Login,
            Email: konto.Email,
        }),
    )
        .into_response()
}

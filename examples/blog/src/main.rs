use askama::Template;
use axum::{
    Json, Router,
    extract::{Form, Path, State},
    http::{
        HeaderMap, HeaderValue, StatusCode,
        header::{COOKIE, SET_COOKIE},
    },
    response::{Html, IntoResponse, Redirect, Response},
    routing::{get, get_service, post},
};
use rust_snail::{SnailConfig, SnailServer, auth, observability, policy};
use serde::Deserialize;
use sqlx::Row;
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use tower_http::services::ServeDir;

#[derive(Clone)]
struct AppState {
    database: rust_snail::Database,
    started_at: Instant,
    auth_attempts: Arc<Mutex<HashMap<String, (Instant, u32)>>>,
}

fn auth_limited(state: &AppState, key: &str) -> bool {
    let mut attempts = state.auth_attempts.lock().expect("auth limiter poisoned");
    let now = Instant::now();
    let entry = attempts.entry(key.to_string()).or_insert((now, 0));
    if now.duration_since(entry.0) >= Duration::from_secs(15 * 60) {
        *entry = (now, 1);
        false
    } else if entry.1 >= 10 {
        true
    } else {
        entry.1 += 1;
        false
    }
}

#[derive(Clone)]
struct Session {
    user_id: String,
    email: String,
    role: String,
    csrf_token: String,
}

#[derive(Debug)]
struct Post {
    title: String,
    body: String,
}

#[derive(Template)]
#[template(path = "index.html")]
struct IndexTemplate {
    posts: Vec<Post>,
    session_email: Option<String>,
    csrf_token: Option<String>,
}

#[derive(Deserialize)]
struct PostInput {
    title: String,
    body: String,
    csrf_token: String,
}

#[derive(Deserialize)]
struct AuthInput {
    email: String,
    password: String,
}

#[derive(Deserialize)]
struct ResetInput {
    email: String,
}

#[derive(Deserialize)]
struct ResetConfirmInput {
    token: String,
    password: String,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = SnailConfig::from_env()?;
    config.validate()?;
    observability::init(&config.log_level)?;

    let database = rust_snail::Database::connect(&config.database_url).await?;
    database.migrate().await?;
    let state = AppState {
        database,
        started_at: Instant::now(),
        auth_attempts: Arc::new(Mutex::new(HashMap::new())),
    };

    let app = Router::new()
        .route("/", get(index))
        .nest_service(
            "/static",
            get_service(ServeDir::new("examples/blog/static")),
        )
        .route("/posts", get(index).post(create_post))
        .route("/posts/{id}", post(update_post).delete(delete_post))
        .route("/register", post(register))
        .route("/login", post(login))
        .route("/logout", post(logout))
        .route("/password-reset", post(request_password_reset))
        .route("/password-reset/confirm", post(confirm_password_reset))
        .route("/health", get(health))
        .with_state(state);
    let app = SnailServer::new(config.clone()).router(app);

    let listener = tokio::net::TcpListener::bind(config.address()).await?;
    tracing::info!(address = %config.address(), "rust snail is listening");
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    Ok(())
}

fn cookie(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get(COOKIE)?
        .to_str()
        .ok()?
        .split(';')
        .filter_map(|part| part.trim().split_once('='))
        .find(|(key, _)| *key == name)
        .map(|(_, value)| value.to_string())
}

async fn current_session(state: &AppState, headers: &HeaderMap) -> Option<Session> {
    let session_id = cookie(headers, "rust_snail_session")?;
    let row = sqlx::query(
        "SELECT s.user_id, s.csrf_token, s.expires_at, u.email, u.role
         FROM sessions s JOIN users u ON u.id = s.user_id
         WHERE s.id = ? AND datetime(s.expires_at) > datetime('now')",
    )
    .bind(session_id)
    .fetch_optional(&state.database.pool)
    .await
    .ok()??;
    Some(Session {
        user_id: row.get("user_id"),
        email: row.get("email"),
        role: row.get("role"),
        csrf_token: row.get("csrf_token"),
    })
}

fn csrf_valid(headers: &HeaderMap, form_csrf: &str, session: &Session) -> bool {
    cookie(headers, "rust_snail_csrf").as_deref() == Some(form_csrf)
        && form_csrf == session.csrf_token
}

async fn index(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let session = current_session(&state, &headers).await;
    let rows = sqlx::query("SELECT title, body FROM posts ORDER BY created_at DESC")
        .fetch_all(&state.database.pool)
        .await;
    let posts = match rows {
        Ok(rows) => rows
            .into_iter()
            .map(|row| Post {
                title: row.get("title"),
                body: row.get("body"),
            })
            .collect(),
        Err(error) => {
            tracing::error!(error = ?error, "failed to load posts");
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        }
    };
    let template = IndexTemplate {
        session_email: session.as_ref().map(|session| session.email.clone()),
        csrf_token: session.as_ref().map(|session| session.csrf_token.clone()),
        posts,
    };
    match template.render() {
        Ok(html) => Html(html).into_response(),
        Err(error) => {
            tracing::error!(error = ?error, "failed to render index");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

async fn register(
    State(state): State<AppState>,
    Form(input): Form<AuthInput>,
) -> Result<Response, StatusCode> {
    let email = input.email.trim().to_lowercase();
    if email.len() > 254 || !email.contains('@') || input.password.len() < 12 {
        return Err(StatusCode::BAD_REQUEST);
    }
    let password_hash =
        auth::hash_password(&input.password).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let id = uuid::Uuid::new_v4().to_string();
    sqlx::query("INSERT INTO users (id, email, password_hash, role, created_at) VALUES (?, ?, ?, 'user', ?)")
        .bind(&id).bind(&email).bind(password_hash).bind("2026-12-21T00:00:00Z")
        .execute(&state.database.pool).await.map_err(|_| StatusCode::CONFLICT)?;
    Ok(Redirect::to("/").into_response())
}

async fn login(
    State(state): State<AppState>,
    Form(input): Form<AuthInput>,
) -> Result<Response, StatusCode> {
    let email = input.email.trim().to_lowercase();
    if auth_limited(&state, &format!("login:{email}")) {
        return Err(StatusCode::TOO_MANY_REQUESTS);
    }
    let row = sqlx::query("SELECT id, password_hash FROM users WHERE email = ?")
        .bind(email)
        .fetch_optional(&state.database.pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::UNAUTHORIZED)?;
    let password_hash: String = row.get("password_hash");
    if !auth::verify_password(&input.password, &password_hash) {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let user_id: String = row.get("id");
    let session_id = uuid::Uuid::new_v4().to_string();
    let csrf_token = uuid::Uuid::new_v4().to_string();
    sqlx::query(
        "INSERT INTO sessions (id, user_id, csrf_token, expires_at, created_at)
         VALUES (?, ?, ?, datetime('now', '+24 hours'), datetime('now'))",
    )
    .bind(&session_id)
    .bind(&user_id)
    .bind(&csrf_token)
    .execute(&state.database.pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let mut response = Redirect::to("/").into_response();
    let secure = std::env::var("RUST_SNAIL_ENV")
        .ok()
        .is_some_and(|environment| environment == "production");
    let secure_attribute = if secure { "; Secure" } else { "" };
    let headers = response.headers_mut();
    headers.append(
        SET_COOKIE,
        HeaderValue::from_str(&format!(
            "rust_snail_session={session_id}; HttpOnly; Path=/; SameSite=Strict{secure_attribute}"
        ))
        .unwrap(),
    );
    headers.append(
        SET_COOKIE,
        HeaderValue::from_str(&format!(
            "rust_snail_csrf={csrf_token}; Path=/; SameSite=Strict{secure_attribute}"
        ))
        .unwrap(),
    );
    Ok(response)
}

async fn logout(State(state): State<AppState>, headers: HeaderMap) -> Result<Response, StatusCode> {
    let session = current_session(&state, &headers)
        .await
        .ok_or(StatusCode::UNAUTHORIZED)?;
    let header_csrf = headers
        .get("x-csrf-token")
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();
    if cookie(&headers, "rust_snail_csrf").as_deref() != Some(header_csrf)
        || header_csrf != session.csrf_token
    {
        return Err(StatusCode::FORBIDDEN);
    }
    if let Some(session_id) = cookie(&headers, "rust_snail_session") {
        let _ = sqlx::query("DELETE FROM sessions WHERE id = ?")
            .bind(session_id)
            .execute(&state.database.pool)
            .await;
    }
    let mut response = Redirect::to("/").into_response();
    response.headers_mut().append(
        SET_COOKIE,
        HeaderValue::from_static("rust_snail_session=; HttpOnly; Path=/; Max-Age=0"),
    );
    response.headers_mut().append(
        SET_COOKIE,
        HeaderValue::from_static("rust_snail_csrf=; Path=/; Max-Age=0"),
    );
    Ok(response)
}

async fn request_password_reset(
    State(state): State<AppState>,
    Form(input): Form<ResetInput>,
) -> Response {
    let email = input.email.trim().to_lowercase();
    if auth_limited(&state, &format!("reset:{email}")) {
        return (
            StatusCode::TOO_MANY_REQUESTS,
            "Too many reset requests; try again later",
        )
            .into_response();
    }
    if let Ok(Some(row)) = sqlx::query("SELECT id FROM users WHERE email = ?")
        .bind(email)
        .fetch_optional(&state.database.pool)
        .await
    {
        let token = uuid::Uuid::new_v4().to_string();
        let _ = sqlx::query(
            "INSERT INTO password_resets (token, user_id, expires_at, used)
             VALUES (?, ?, datetime('now', '+15 minutes'), 0)",
        )
        .bind(token)
        .bind(row.get::<String, _>("id"))
        .execute(&state.database.pool)
        .await;
    }
    (
        StatusCode::OK,
        "If the account exists, reset instructions have been queued",
    )
        .into_response()
}

async fn confirm_password_reset(
    State(state): State<AppState>,
    Form(input): Form<ResetConfirmInput>,
) -> Result<Response, StatusCode> {
    if input.password.len() < 12 {
        return Err(StatusCode::BAD_REQUEST);
    }
    let row = sqlx::query(
        "SELECT user_id FROM password_resets
         WHERE token = ? AND used = 0 AND datetime(expires_at) > datetime('now')",
    )
    .bind(&input.token)
    .fetch_optional(&state.database.pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .ok_or(StatusCode::BAD_REQUEST)?;
    let password_hash =
        auth::hash_password(&input.password).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let user_id: String = row.get("user_id");
    let mut transaction = state
        .database
        .pool
        .begin()
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    sqlx::query("UPDATE users SET password_hash = ? WHERE id = ?")
        .bind(password_hash)
        .bind(&user_id)
        .execute(&mut *transaction)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    sqlx::query("UPDATE password_resets SET used = 1 WHERE token = ?")
        .bind(&input.token)
        .execute(&mut *transaction)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    transaction
        .commit()
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Redirect::to("/").into_response())
}

async fn create_post(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(input): Form<PostInput>,
) -> Result<Response, StatusCode> {
    let session = current_session(&state, &headers)
        .await
        .ok_or(StatusCode::UNAUTHORIZED)?;
    if !csrf_valid(&headers, &input.csrf_token, &session) {
        return Err(StatusCode::FORBIDDEN);
    }
    let title = input.title.trim();
    let body = input.body.trim();
    if title.is_empty() || title.len() > 200 || body.is_empty() || body.len() > 20_000 {
        return Err(StatusCode::BAD_REQUEST);
    }
    let id = uuid::Uuid::new_v4().to_string();
    sqlx::query(
        "INSERT INTO posts (id, title, body, published, created_at, updated_at, user_id) VALUES (?, ?, ?, 1, '2026-12-21T00:00:00Z', '2026-12-21T00:00:00Z', ?)",
    )
    .bind(id).bind(title).bind(body).bind(session.user_id)
    .execute(&state.database.pool).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Redirect::to("/").into_response())
}

async fn update_post(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(input): Form<PostInput>,
) -> Result<Response, StatusCode> {
    let session = current_session(&state, &headers)
        .await
        .ok_or(StatusCode::UNAUTHORIZED)?;
    if !csrf_valid(&headers, &input.csrf_token, &session) {
        return Err(StatusCode::FORBIDDEN);
    }
    let row = sqlx::query("SELECT user_id FROM posts WHERE id = ?")
        .bind(&id)
        .fetch_optional(&state.database.pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;
    let owner: Option<String> = row.get("user_id");
    if !owner.as_deref().is_some_and(|owner| {
        policy::can_manage_owned_resource(
            policy::Role::from_database(&session.role),
            owner,
            &session.user_id,
        )
    }) {
        return Err(StatusCode::FORBIDDEN);
    }
    sqlx::query(
        "UPDATE posts SET title = ?, body = ?, updated_at = '2026-12-21T00:00:00Z' WHERE id = ?",
    )
    .bind(input.title.trim())
    .bind(input.body.trim())
    .bind(id)
    .execute(&state.database.pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Redirect::to("/").into_response())
}

async fn delete_post(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Response, StatusCode> {
    let session = current_session(&state, &headers)
        .await
        .ok_or(StatusCode::UNAUTHORIZED)?;
    let header_csrf = headers
        .get("x-csrf-token")
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();
    if cookie(&headers, "rust_snail_csrf").as_deref() != Some(header_csrf)
        || header_csrf != session.csrf_token
    {
        return Err(StatusCode::FORBIDDEN);
    }
    let row = sqlx::query("SELECT user_id FROM posts WHERE id = ?")
        .bind(&id)
        .fetch_optional(&state.database.pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;
    let owner: Option<String> = row.get("user_id");
    if !owner.as_deref().is_some_and(|owner| {
        policy::can_manage_owned_resource(
            policy::Role::from_database(&session.role),
            owner,
            &session.user_id,
        )
    }) {
        return Err(StatusCode::FORBIDDEN);
    }
    sqlx::query("DELETE FROM posts WHERE id = ?")
        .bind(id)
        .execute(&state.database.pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Redirect::to("/").into_response())
}

async fn health(State(state): State<AppState>) -> impl IntoResponse {
    let database_ok = state.database.health().await.is_ok();
    Json(serde_json::json!({
        "status": if database_ok { "ok" } else { "degraded" },
        "database": if database_ok { "ok" } else { "unavailable" },
        "uptime_seconds": state.started_at.elapsed().as_secs()
    }))
}

async fn shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
}

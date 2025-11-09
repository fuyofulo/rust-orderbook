use actix_web::{web, post, Responder, App, HttpResponse, HttpServer};
use serde::Deserialize;

#[derive(Deserialize)]
struct SignupRequest {
    email: String,
    password: String,
}

#[derive(Deserialize)]
struct SigninRequest {
    email: String,
    password: String,
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {

    dotenvy::dotenv().ok();
    let url = std::env::var("DATABASE_URL").expect("DATABASE URL must be set in the .env file");
    let pool = sqlx::postgres::PgPool::connect(&url)
        .await
        .expect("failed to connect to postgres");

    HttpServer::new( move || {
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .service(signup)
            .service(signin)
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}

#[post("/signup")]
async fn signup(pool: web::Data<sqlx::PgPool>, body: web::Json<SignupRequest>) -> impl Responder {

    let email = &body.email;
    let password = &body.password;

    let result = sqlx::query!("INSERT INTO users (email, password) VALUES ($1, $2) RETURNING id", email, password)
        .fetch_one(pool.get_ref())
        .await;

    match result {
        Ok(record) => HttpResponse::Ok().json(serde_json::json!({
            "message": "user created successfully",
            "user_id": record.id
        })),
        Err(e) => {
            println!("Error inserting user: {:?}", e);
            HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "could not create user"
            }))
        }
    }
}

#[post("/signin")]
async fn signin(pool: web::Data<sqlx::PgPool>, body: web::Json<SigninRequest>) -> impl Responder {
    let email = &body.email;
    let password = &body.password;

    let result = sqlx::query!("SELECT id, password FROM users WHERE email = $1", email)
        .fetch_optional(pool.get_ref())
        .await;

    match result {
        Ok(Some(user)) => {
            if user.password == *password {
                HttpResponse::Ok().json(serde_json::json!({
                    "message": "signin successful",
                    "user_id": user.id
                }))
            } else {
                HttpResponse::Unauthorized().json(serde_json::json!({
                    "error": "invalid password"
                }))
            }
        }
        Ok(None) => HttpResponse::NotFound().json(serde_json::json!({
            "error": "user not found"
        })),
        Err(e) => {
            println!("error querying user: {:?}", e);
            HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "database error"
            }))
        }
    }
}

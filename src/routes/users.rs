use crate::models::user::User;
use axum::Json;

pub async fn get_root() -> String {
    "Hello World".to_string()
}

pub async fn add_user(Json(user): Json<User>) -> String {
    format!("User Details: User Name: {}, Age: {}", user.name, user.age)
}

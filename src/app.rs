use crate::routes::users::{add_user, get_root};
use axum::{
    Router,
    routing::{get, post},
};

pub async fn build_router() -> Router {
    let app = Router::new()
        .route("/", get(get_root))
        .route("/add_user", post(add_user));
    app
}

use axum::{
  body::{boxed, Full},
  extract::Json,
  handler::Handler,
  http::Uri,
  response::{IntoResponse, Response},
  routing::{get, post},
  Router,
};
use dotenv::dotenv;
use mime_guess;
use rust_embed::RustEmbed;
use serde_json::Value;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
  dotenv()?;
  let api_key = std::env::var("API_KEY")?;
  // build our application with a single route
  let app = Router::new()
    .route("/", get(index_handler))
    .route("/index.html", get(index_handler))
    .route("/api/get_nearby", post(get_nearby))
    .route("/favicon.ico", static_handler.into_service())
    .route("/js/*file", static_handler.into_service())
    .route("/css/*file", static_handler.into_service());

  // run it with hyper on localhost:3000
  axum::Server::bind(&"0.0.0.0:3000".parse().unwrap())
    .serve(app.into_make_service())
    .await
    .unwrap();
  Ok(())
}

async fn get_nearby(Json(payload): Json<serde_json::Value>) -> Json<Value> {
  Value::default().into()
}

async fn index_handler() -> impl IntoResponse {
  static_handler("/index.html".parse::<Uri>().unwrap()).await
}

async fn static_handler(uri: Uri) -> impl IntoResponse {
  StaticFile(uri.path().trim_start_matches('/').to_string())
}

#[derive(RustEmbed)]
#[folder = "public/"]
struct Asset;

pub struct StaticFile<T>(pub T);

impl<T> IntoResponse for StaticFile<T>
where
  T: Into<String>,
{
  fn into_response(self) -> Response {
    let path = self.0.into();

    println!("Searching for file {} under public/", path);
    match Asset::get(path.as_str()) {
      Some(content) => {
        let body = boxed(Full::from(content.data));
        let mime = mime_guess::from_path(path).first_or_octet_stream();
        Response::builder()
          .status(200)
          .header("Content-Type", mime.as_ref())
          .body(body)
          .unwrap()
      }
      None => Response::builder()
        .status(404)
        .body(boxed(Full::from("404")))
        .unwrap(),
    }
  }
}

use std::collections::HashMap;

use axum::{
  body::{boxed, Full},
  extract::{Json, Path, Query},
  handler::Handler,
  http::{StatusCode, Uri},
  response::{IntoResponse, Response},
  routing::get,
  Router,
};
use dotenv::dotenv;
use rust_embed::RustEmbed;
use serde::Serialize;

mod api;
mod state;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
  dotenv()?;
  let state = state::State {
    api_key: std::env::var("API_KEY")?,
  };
  // build our application with a single route
  let app = Router::new()
    .route("/", get(index_handler))
    .route("/index.html", get(index_handler))
    .route(
      "/api/search/:search_input",
      get(move |path, query| search(path, query, state.clone())),
    )
    .fallback(static_handler.into_service());

  // run it with hyper on localhost:3000
  axum::Server::bind(&"0.0.0.0:3000".parse().unwrap())
    .serve(app.into_make_service())
    .await
    .unwrap();
  Ok(())
}

#[derive(Serialize, Debug)]
struct Coords {
  latitude: f32,
  longitude: f32,
}

#[derive(Serialize, Debug)]
struct SearchResult {
  place_name_en: String,
  coords: Coords,
  address: String,
  city: String,
  state: String,
  category: String,
  text: String,
}

type SearchResults = Vec<SearchResult>;

impl SearchResult {
  fn from(map_box_result: api::MapBoxResult) -> Self {
    let out = Self {
      place_name_en: "Messorem Bracitorium".to_owned(),
      coords: Coords {
        latitude: 45.47069515100337,
        longitude: -73.58124932954426,
      },
      address: "233 Pitt Street".to_owned(),
      city: "Montreal".to_owned(),
      state: "Quebec".to_owned(),
      category: "Beer".to_owned(),
      text: "Messorem Bracitorium".to_owned(),
    };
    println!("Returning {:?}", out);
    out
  }
}

async fn search(
  Path(search_input): Path<String>,
  Query(params): Query<HashMap<String, String>>,
  state: state::State,
) -> Result<Json<SearchResults>, StatusCode> {
  println!("Search input = {}, params = {:?}", search_input, params);
  match api::query_mapbox(api::MapBoxBody {}, state).await {
    Ok(results) => Ok(
      results
        .into_iter()
        .map(SearchResult::from)
        .collect::<SearchResults>()
        .into(),
    ),
    Err(e) => {
      eprintln!("Error while querying MapBox: {}", e);
      Err(StatusCode::from_u16(500).unwrap())
    }
  }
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

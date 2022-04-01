use std::sync::Arc;

use axum::{
  extract::{Json, Path, Query},
  http::StatusCode,
};
use serde::Serialize;

use crate::api;
use crate::state;

#[derive(Serialize, Debug)]
pub struct Coords {
  latitude: f32,
  longitude: f32,
}

#[derive(Serialize, Debug)]
pub struct SearchResult {
  place_name_en: String,
  coords: Coords,
  address: String,
  city: String,
  state: String,
  category: String,
  text: String,
}

pub type SearchResults = Vec<SearchResult>;

impl SearchResult {
  fn from(feature: api::Feature) -> Self {
    println!("{:?}", feature);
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

pub async fn search(
  Path(search_input): Path<String>,
  Query(params): Query<api::MapBoxParams>,
  state: Arc<state::State>,
) -> Result<Json<SearchResults>, StatusCode> {
  println!("Search input = {}, params = {:?}", search_input, params);
  match api::query_mapbox(
    search_input,
    api::WrappedParams::new(params, state.api_key.to_owned()),
  )
  .await
  {
    Ok(result) => Ok(
      result
        .features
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

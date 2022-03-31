use serde::{Deserialize, Serialize};

use crate::state::State;

#[derive(Deserialize)]
pub struct MapBoxResult {}

type MapBoxResults = Vec<MapBoxResult>;

const MAPBOX_API: &str = "";

#[derive(Serialize)]
pub struct MapBoxBody {}

pub async fn query_mapbox(
  body: MapBoxBody,
  state: State,
) -> Result<MapBoxResults, Box<dyn std::error::Error>> {
  Ok(vec![MapBoxResult {}])
  /*
  let params = [("token", state.api_key)];
  Ok(
    reqwest::Client::new()
      .post(MAPBOX_API)
      .form(&params)
      .json(&body)
      .send()
      .await?
      .json::<MapBoxResult>()
      .await?,
  )
  */
}

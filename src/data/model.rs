use serde::Deserialize;
use std::collections::Hashmap;

#[derive(Debug, Deserialize)]
  pub struct TapResponse {
      pub metadata: Vec<MetadataColumn>,
      pub data: Vec<Vec<serde_json::Vaue>>,

  }

#[derive(Debug, Deserialize)]
  pub struct MetadataColumn {
      pub name: String,
      pub datatype: String,

  }

#[derive(Debug, Clone)]
  pub struct Exoplanet {
      pub name:String,
      pub host:String,
      pub rade:option<f64>
      pub distance_pc:option<f64>,
      pub orbital_period_days:option<f64>,
      pub mass_earth:option<f64>,
      pub discover_year:option<i32>,
      pub discovery_method:option<String>
 }
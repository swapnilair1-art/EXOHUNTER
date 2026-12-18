use serde::Deserialize;
use std::collections::HashMap;

#[derive(Debug, Deserialize)]
  pub struct TapResponse {
      pub metadata: Vec<MetadataColumn>,
      pub data: Vec<Vec<serde_json::Value>>,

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
      pub radius_earth:Option<f64>,
      pub distance_pc:Option<f64>,
      pub orbital_period_days:Option<f64>,
      pub mass_earth:Option<f64>,
      pub discover_year:Option<i32>,
      pub discovery_method:Option<String>,
 }

impl TapResponse {
    pub fn into_exoplanets(self) -> Vec<Exoplanet> {
        let mut index: HashMap<String, usize> = HashMap::new();
        for (i, col) in self.metadata.iter().enumerate() {
            index.insert(col.name.clone(), i);
        }
        let mut out = Vec::with_capacity(self.data.len());
        out
    }
    
} 

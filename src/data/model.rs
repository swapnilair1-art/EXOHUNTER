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
    pub name: String,
    pub host: String,
    pub radius_earth: Option<f64>,
    pub distance_pc: Option<f64>,
    pub orbital_period_days: Option<f64>,
    pub mass_earth: Option<f64>,
    pub discovery_year: Option<i32>,        // fixed: was discover_year
    pub discovery_method: Option<String>,
}

impl TapResponse {
    pub fn into_exoplanets(self) -> Vec<Exoplanet> {
        let mut index: HashMap<String, usize> = HashMap::new();
        for (i, col) in self.metadata.iter().enumerate() {
            index.insert(col.name.clone(), i);
        }
        let mut out = Vec::with_capacity(self.data.len());
        for row in self.data {
            //this part is hash lookup..umm it like uh gives a random value to the hash column then assign the row?..i dont clearly understand this i have to study more about it tbh.
            // ^ It's not random: index.get(col) looks up the column NAME and returns its POSITION (0, 1, 2...).
            //   Then row.get(i) grabs the cell at that position. Name-based lookup -> positional access.
            let get = |col: &str| -> Option<&serde_json::Value> {
                index.get(col).and_then(|&i| row.get(i))
            };

            //i am ltrelly crying but atleast i got this part..ugh this hashlookup damn you.
            // ^ corrected: call get("pl_name") as a function, NOT "pl_name".get()
            let name = get("pl_name")
                .and_then(|v| v.as_str())
                .unwrap_or("unknown")
                .to_string();

            let host = get("hostname")
                .and_then(|v| v.as_str())
                .unwrap_or("unknown")
                .to_string();

            out.push(Exoplanet {
                name,
                host,
                distance_pc: get("sy_dist").and_then(|v| v.as_f64()),
                //i am confused af tbh
                //becs i already announced get i can't do it twice and i wrote get("string")..bruh
                // ^ You CAN reuse `get` as many times as you want — it's just a closure variable.
                //   The earlier mistake was `"sy_dist".get()` (method call on string) instead of `get("sy_dist")`.
                orbital_period_days: get("pl_orbper").and_then(|v| v.as_f64()),
                //wtf was the variable
                radius_earth: get("pl_rade").and_then(|v| v.as_f64()),
                //i think i will make a organiser tool after this project.
                mass_earth: get("pl_bmasse").and_then(|v| v.as_f64()),
                //ahh almost almost alsmot
                discovery_year: get("disc_year")
                    .and_then(|v| v.as_f64())
                    .map(|y| y as i32),
                //tf you mean i forgot the frieken commas
                // ^ fixed field name: discovery_year (struct said discover_year before — typo)
                discovery_method: get("discoverymethod")
                    //i wrote discovery_method..fahhh
                    // ^ that's actually correct now — the struct field IS discovery_method
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string()),
            });   ///////////fahhh:sob sob sobbb pushed INSIDE the loop (was outside before)
        }
        out
    }
}
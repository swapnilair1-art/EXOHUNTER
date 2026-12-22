use reqwest::blocking::Client;
use std::error::Error;
const TAP_URL: &str = "https://exoplanetarchive.ipac.caltech.edu/TAP/sync";
pub fn fetch_raw_json(adql:&str) -> Result<String, Box<dyn Error>> {
let client = Client::builder()
     .timeout(std::time::Duration::from_secs(30))
     .build()?;
let response = client
    .get(TAP_URL)
    .query(&[
            ("query", adql),
            ("format", "json"),
         ]
        )
    .send()?
    .error_for_status()?;
let text = response.text()?;
Ok(text)
}
//after all the part ig this was the most easy one imo 
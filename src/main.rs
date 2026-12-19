mod data;
use data::model::TapResponse;
fn main (){
    let query = "SELECT pl_name,hostname,sy_dist,pl_orbper,pl_rade,pl_bmasse,disc_year,discoverymethod\
       FROM ps\
       Where default_flag=1\
       ORDER BY disc_year DESC";
       
 let raw = match data::fetch::fetch_raw_json(query) {
    Ok(json) => json,
    Err(e)=> {
        eprintln!("Request failed: {e}");
        return;
    }
 };   


let parsed: TapResponse = match serde_json::from_str(&raw) {
    Ok(t)=> t,
    Err(e)=> {
        eprintln!("Parse failed: {e}");
        return;
    }
};

let planets = parsed.into_exoplanets();
println!("Parsed {} exoplanets:\n", planets.len());
for p in &planets {
    println!(
        "{:20} host={:16} period={:?} radius={:?} mass={:?} method={:?}",
        p.name, p.host, p.orbital_period_days, p.radius_earth, p.mass_earth,
        p.discovery_method

    );

 }

}
//i am afraid to run cargo run.
//fewww no errors.
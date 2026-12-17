mod data;

fn main (){
    let query = "SELECT pl_name,hostname,sy_dist,pl_orbper,pl_rade,pl_bmasse,disc_year,discoverymethod\
       FROM ps\
       Where default_flag=1\
       ORDER BY disc_year DESC";
       
 match data::fetch::fetch_raw_json(query) {
    Ok(json) => {
        println!("Got {} bytes", json.len());
        println!("{}", json);
    }
    Err(e) => eprintln!("Request failed: {e}"),
 }      
}
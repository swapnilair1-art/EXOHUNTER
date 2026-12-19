

mod data;
mod sim;

use sim::body::Body;
use sim::integrator::verlet_step;

fn main() {
    // Sun at origin, planet at 1 AU with circular orbit velocity
    let star = Body::new("Sun", 1.0, [0.0, 0.0], [0.0, 0.0]);

    // v = sqrt(G*M/r) with G=4π², M=1, r=1 → v = 2π
    let v = 2.0 * std::f64::consts::PI;
    let planet = Body::new("Earth", 3.0e-6, [1.0, 0.0], [0.0, v]);

    let mut bodies = vec![star, planet];

    let dt = 0.001;        // ~8.76 hours in years
    let total_steps = 10_000;  // ~10 years

    for step in 0..total_steps {
        verlet_step(&mut bodies, dt);

        if step % 1000 == 0 {
            let p = &bodies[1];
            let r = (p.position[0].powi(2) + p.position[1].powi(2)).sqrt();
            println!("step {:5}  x={:8.4}  y={:8.4}  r={:8.5}", step, p.position[0], p.position[1], r);
        }
    }
}


//i am afraid to run cargo run.
//fewww no errors.
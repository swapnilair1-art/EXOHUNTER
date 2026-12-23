mod data;
mod sim;

use sim::body::Body;
use sim::integrate::verlet_step;
use bevy::prelude::*;

const autopixels: f32 = 200.0;
//it is astronomical units to pixels..iam too lazy to put undersrcs

#[derive(Component)]
struct Trail(Vec<[f64; 2]>);
//ok now ig a main fucntion..
//i am facing so many uncleared error i think i havent properly donwload bevy or like called from the std lib..i didnt save cargo.toml..maybe i am moving to vim
fn main (){
    App::new()
     .add_plugins(DefaultPlugins.set(WindowPlugin{primary_window: Some(Window{title:"EXOHUNTER".into(),resolution:(1280,720).into(),..default()}),..default()})).add_systems(Startup, setup).add_systems(FixedUpdate, physics_step).add_systems(Update,(draw_bodies, draw_trail)).run();
}//i am not going to do allat
#[derive(Resource)]
struct SimTime{

    dt: f64,//um..ig it is okay..i need to research a bit
}
//i have to do two setup fn for one star and planet..ummokay
fn setup(mut commands: Commands){
    commands.spawn(Camera2d);
    commands.spawn((
        Body::new("Sun",1.0,[0.0,0.0],[0.0,0.0]),
        //ig yeah i have use a derive ,macro here.
        //for now i am removing SpriteBundle bcs it sayd that the new bevy version can all the fn directly by sprite::Sprite
            Sprite{//i might remove sprite?...well new bevy dosent require sprite::Sprite
                color:Color::srgb(1.0,0.9,0.2),
                custom_size:Some(Vec2::splat(30.0)),
                ..default()
            },
            Transform::default(),
        
    ));
let v = 2.0*std::f64::consts::PI;//i am sure i will face a eror here but i am too lazy to fix it without the compile error
 commands.spawn((
    Body::new("Earth",3.0e-6, [1.0,0.0],[0.0,v]),
    Sprite{
        color:Color::srgb(0.3,0.6,1.0),
        custom_size:Some(Vec2::splat(10.0)),
        ..default() 
    },
    Transform::default(),

Trail(Vec::new()),
 ));
}


fn physics_step(
    time:Res<Time<Fixed>>,
    mut query:Query<&mut Body>,
    mut counter: Local<u32>
){let dt= 0.001;
    *counter += 1;
let mut bodies: Vec<Body> = query.iter().cloned().collect();
if *counter <= 3 {
    for b in &bodies{
        println!("[before step {}] {} pos=({:e}, {:e}) vel=({:e}, {:e}) mass={:e}",
                *counter, b.name, b.position[0], b.position[1], b.velocity[0], b.velocity[1], b.mass);
    }
}
verlet_step(&mut bodies, dt);
if *counter <= 3 {
    for b in &bodies{
        println!("[after step {}] {} pos=({:e}, {:e})",
                *counter, b.name, b.position[0], b.position[1]);
    }
}
for (mut body, updated) y in query.iter_mut().zip(bodies.iter()){
    body.position = updated.position;
    body.velocity = updated.velocity;
}
}
//tbh it wasnt as hard as i thought..the hardest part were the bracekts imo.
//okay we have to remove the fn main umm k 
fn draw_bodies(
   mut bodies:Query<(&Body, &mut Transform)>
){  let mut count = 0;
    for(body, mut transform) in bodies.iter_mut(){
        transform.translation.x = body.position[0] as f32 * autopixels;
        transform.translation.y =  body.position[1] as f32 * autopixels;
    count += 1;
    if count <= 4{
        println!("[draw] {}-> ({:.1}, {:.1}, {:.1})", body.name, transform.translation.x,transform.translation.y,transform.translation.z);
    }
    }
    if count == 0 {
        println!("[draw] NO BODIES FOUND")
    }
}
//um the trail how do i do it ig same as draw bodies maybe i need to compline then
fn draw_trail(
    mut gizmos: Gizmos,
    mut query: Query<(&Body, &mut Trail)>,
) {
    for (body, mut trail) in query.iter_mut() {
        trail.0.push(body.position);
        if trail.0.len() > 500 {
            trail.0.remove(0);
        }
        if trail.0.len() >= 2 {
            let points: Vec<Vec2> = trail
                .0
                .iter()
                .map(|p| Vec2::new(p[0] as f32 * autopixels, p[1] as f32 * autopixels))
                .collect();
            gizmos.linestrip_2d(points, Color::srgb(0.5, 0.8, 1.0));
        }
    }
}

//fn main() {
    // Sun at origin, planet at 1 AU with circular orbit velocity
  //  let star = Body::new("Sun", 1.0, [0.0, 0.0], [0.0, 0.0]);

    // v = sqrt(G*M/r) with G=4π², M=1, r=1 → v = 2π
    //let achv = 2.0 * std::f64::consts::PI;
    //let planet = Body::new("Earth", 3.0e-6, [1.0, 0.0], [0.0, v]);

    //let mut bodies = vec![star, planet];

    //let dt = 0.001;        // ~8.76 hours in years
    //let total_steps = 10_000;  // ~10 years

    //for step in 0..total_steps {
     //   verlet_step(&mut bodies, dt);

     //   if step % 1000 == 0 {
       //     let p = &bodies[1];
      //      let r = (p.position[0].powi(2) + p.position[1].powi(2)).sqrt();
       //     println!("step {:5}  x={:8.4}  y={:8.4}  r={:8.5}", step, p.position[0], p.position[1], r);
       // }
   // }
//}


//i am afraid to run cargo run.
//fewww no errors.
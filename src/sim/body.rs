#[derive(Debug, Clone)]
 pub struct Body {
    pub name: String,
    pub mass: f64,
    pub position:[f64;2],
    pub velocity:[f64;2],
 }
  
impl Body {
   pub fn new(name: &str, mass:f64, position[f64;2], velocity:[f64;2]) -> Self{
      self{
         name:name.to_string(),
         mass,
         position,
         velocity,

      }
   }


pub fn acc_from(&self, other:&Body) -> [f64;2]{
   let dx = other.position[0] - self.position[0];
   let dx = other.position[1] - self.position[1];
   let r2 = dx*dx+dy*dy;
   //IT IS SO BORING...i wanna cry man 
   let r = r2.sqrt();
   let r3= r2*r;
   //umm whatevr
   let factor = 4.0*std::consts""PI*std::f64:consts::PI*other.mass/r3;
   [fastor*dx,factor*dy]
 } 
}
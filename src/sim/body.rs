use bevy::prelude::Component;



#[derive(Debug, Clone, Component)]
 pub struct Body {
    pub name: String,
    pub mass: f64,
    pub position:[f64;2],
    //i cant really find out why it cant find the value of 'position'
    pub velocity:[f64;2],
 }
  //i just a holy fool,it is so cruel 
  //oho hoo oohoo oh i am in love judaas juadas ...
  //i am beyond repentance
  //i wanna love you but something is pulling me pulling me away from from you, jesus is my virtue and judas is the demon i claim to.
  //oh ooh ooh i am in love with judaa judaas 
  //-Lady gaga.
  //the forces of the errors are such that i might die out of it..but even then..even then i will NOT lose..I'D win--GOJO SATURO(senior lead engineer)
impl Body {
   pub fn new(name: &str, mass:f64, position:[f64;2], velocity:[f64;2]) -> Self{
      Self{
         name:name.to_string(),
         mass,
         position,
         velocity,

      }
   }

//here come my favouriate part hehehehehehhehehehehehhehehehehehehehhehehehehehahahahhahahahahah
pub fn acc_from(&self, other:&Body) -> [f64;2]{
   let _dx = other.position[0] - self.position[0];
   let _dx = other.position[1] - self.position[1];
   let _dy = other.position[0] - self.position[0];
   let _dy = other.position[1] - self.position[1];
   let r2 = _dx*_dx+_dy*_dy;
   //IT IS SO BORING.. 
   let r = r2.sqrt();
   let r3= r2*r;
   //umm whatevr
   let factor = 4.0*std::f64::consts::PI*std::f64::consts::PI*other.mass/r3;
   [factor*_dx,factor*_dy]
 } //in this place i am crying fr and syncing with judaas while coding wow while it is my 7th hour sitting in the same place.
}//a king with no crown-lady gaga
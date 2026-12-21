use super::body::Body;

//now i should put the computattion

pub fn compute_acc(bodies: &mut [Body]) ->Vec<[f64;2]> {
    let n = bodies.len();
    let mut acc = vec![[0.0; 2]; n];
    for i in 0..n{
        for j in 0..n{
            if i == j {continue;}
            let a = bodies[i].acc_from(&bodies[j]);
            acc[i][0] += a[0];
    //imma cry here tbh
            acc[i][1]+= a[1]
            //ugh almost almost almost

        }//wtf where do i put uh i forgot fshh

    }
    acc
}

pub fn verlet_step(bodies: &mut [Body], dt: f64) {
    let n = bodies.len();

    //  Compute current accelerations(acc)..ugh yeah
    let acc_now = compute_acc(bodies);


    for i in 0..n {
        let dt2_half = 0.5 * dt * dt;
        bodies[i].position[0] += bodies[i].velocity[0] * dt + acc_now[i][0] * dt2_half;
        bodies[i].position[1] += bodies[i].velocity[1] * dt + acc_now[i][1] * dt2_half;
    }

    //  Compute new accelerations at new positions..that is where my hot reload comes
    let acc_new = compute_acc(bodies); //am i a crackhead bcs i wrote accleration in full..duh

    
    for i in 0..n {
        bodies[i].velocity[0] += 0.5 * (acc_now[i][0] + acc_new[i][0]) * dt;
        bodies[i].velocity[1] += 0.5 * (acc_now[i][1] + acc_new[i][1]) * dt;
    }
    //tbh i need the help of my dad for this one it so confusing..but only for the formatting
}
//shoutoutto my dad bcs i had no error yayy
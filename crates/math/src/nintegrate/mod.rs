pub fn quad5() -> ([f64; 7], [f64; 7], [f64; 7]) {
    let mut xnod = [0.0f64; 7];
    let mut ynod = [0.0f64; 7];
    let mut w = [0.0f64; 7];

    let third = 0.3333333333333333;
    let a = 0.0597158717;
    let b = 0.4701420641;
    let c = 0.7974269853;
    let d = 0.1012865073;

    w[0] = 0.225;
    w[1] = 0.1323941527;
    w[2] = 0.1323941527;
    w[3] = 0.1323941527;
    w[4] = 0.1259391805;
    w[5] = 0.1259391805;
    w[6] = 0.1259391805;

    // barycentric coordinates: lam[point][component]
    let lam = [
        [third, a, b, b, c, d, d], // lam1
        [third, b, b, a, d, d, c], // lam2
        [third, b, a, b, d, c, d], // lam3
    ];

    for i in 0..7 {
        xnod[i] = lam[0][i];
        ynod[i] = lam[1][i];
    }

    (xnod, ynod, w)
}

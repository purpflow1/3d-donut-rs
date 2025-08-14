use std::{io::Write, thread::sleep, time::Duration};

macro_rules! rotate {
    ($mul:expr, $shift:expr, $x:expr, $y:expr) => {{
        let mut t = $x;
        $x -= $mul * $y >> $shift;
        $y += $mul * t >> $shift;
        t = 3145728 - $x * $x - $y * $y >> 11;
        $x = $x * t >> 10;
        $y = $y * t >> 10;
    }};
}

fn main() {
    let mut sa = 1024;
    let mut ca = 0;
    let mut sb = 1024;
    let mut cb = 0;

    loop {
        let mut b = [0xa0u8; 1760];
        let mut z = [0xffu8; 1760];
        let mut sj = 0isize;
        let mut cj = 1024isize;
        for _ in 0..90 {
            let mut si = 0;
            let mut ci = 1024;
            for _ in 0..324 {
                let r1 = 1;
                let r2 = 2048;
                let k2 = 5120 * 1024;

                let x0 = r1 * cj + r2;
                let x1 = ci * x0 >> 10;
                let x2 = ca * sj >> 10;
                let x3 = si * x0 >> 10;
                let x4 = r1 * x2 - (sa * x3 >> 10);
                let x5 = sa * sj >> 10;
                let x6 = k2 + r1 * 1024 * x5 + ca * x3;
                let x7 = cj * si >> 10;
                let x = 40 + 30 * (cb * x1 - sb * x4) / x6;
                let y = 12 + 15 * (cb * x4 + sb * x1) / x6;
                let n = (-ca * x7 - cb * ((-sa * x7 >> 10) + x2) - ci * (cj * sb >> 10) >> 10) - x5
                    >> 7;

                let o = x + 80 * y;
                let zz = (x6 - k2) >> 15;
                if 22 > y && y > 0 && x > 0 && 80 > x && zz < z[o as usize] as isize {
                    z[o as usize] = zz as u8;
                    const ALPHA: [char; 12] =
                        ['.', ',', '-', '~', ':', ';', '=', '!', '*', '#', '$', '@'];
                    b[o as usize] = ALPHA[if n > 0 { n as usize } else { 0 }] as u8;
                }
                rotate!(5, 8, ci, si)
            }
            rotate!(9, 7, cj, sj)
        }

        for k in 0..1761 {
            std::io::stdout()
                .write(&[if k % 80 > 0 { b[k] } else { 10 }])
                .unwrap();
        }

        rotate!(5, 7, ca, sa);
        rotate!(5, 8, cb, sb);
        sleep(Duration::from_micros(15000));
        println!("\x1b[23A");
    }
}

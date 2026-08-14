use std::f64;

pub struct Function {
    pub color: image::Rgb<u8>,
    a: f64,
    b: f64,
    c: f64,
    d: f64,
    e: f64,
    f: f64,
    variations: Vec<Box<dyn Variation>>,
}

impl Function {
    pub fn new() -> Self {
        let mut f = Self {
            color: image::Rgb([
                rand::random_range(0..=255),
                rand::random_range(0..=255),
                rand::random_range(0..=255),
            ]),
            a: rand::random_range(-1.0..=1.0),
            b: rand::random_range(-1.0..=1.0),
            c: rand::random_range(-1.0..=1.0),
            d: rand::random_range(-1.0..=1.0),
            e: rand::random_range(-1.0..=1.0),
            f: rand::random_range(-1.0..=1.0),
            variations: Vec::new(),
        };

        f.fill_rnd_var(rand::random_range(0..=5));
        f
    }

    fn fill_rnd_var(&mut self, iter: i32) {
        for _ in 0..iter {
            let chosen: Box<dyn Variation> = match rand::random_range(0..=16) {
                0 => Box::new(Linear),
                1 => Box::new(Sinusoidal),
                2 => Box::new(Spherical),
                3 => Box::new(Swirl),
                4 => Box::new(Horseshoe),
                5 => Box::new(Polar),
                6 => Box::new(Handkerchief),
                7 => Box::new(Heart),
                8 => Box::new(Diamond),
                9 => Box::new(Spiral),
                10 => Box::new(Disc),
                11 => Box::new(Hyperbolic),
                12 => Box::new(Bent),
                13 => Box::new(Waves(self.b, self.c.powi(2), self.e, self.f.powi(2))),
                14 => Box::new(Tangent),
                15 => Box::new(Cylinder),
                16 => Box::new(Cross),
                _ => unreachable!(),
            };

            self.variations.push(chosen);
        }
    }

    pub fn apply(&self, p: &Point) -> Point {
        let pre = self.apply_aff(p);
        let mut var_p = pre;
        for fun in self.variations.iter() {
            var_p = fun.apply(&var_p);
        }
        var_p
    }

    fn apply_aff(&self, p: &Point) -> Point {
        Point(
            self.a * p.0 + self.b * p.1 + self.c,
            self.d * p.0 + self.e * p.1 + self.f,
            p.2,
        )
    }
}

#[derive(Clone, Debug, Copy)]
pub struct Point(pub f64, pub f64, pub image::Rgb<u8>);

pub trait Variation {
    fn apply(&self, p: &Point) -> Point;
}

/// Variations
struct Linear;
struct Sinusoidal;
struct Spherical;
struct Swirl;
struct Horseshoe;
struct Polar;
struct Handkerchief;
struct Heart;
struct Diamond;
struct Disc;
struct Spiral;
struct Hyperbolic;
struct Bent;
struct Waves(f64, f64, f64, f64);
struct Cylinder;
struct Tangent;
struct Cross;

/// Impl
impl Variation for Linear {
    #[inline]
    fn apply(&self, p: &Point) -> Point {
        *p
    }
}

impl Variation for Sinusoidal {
    #[inline]
    fn apply(&self, p: &Point) -> Point {
        Point(p.0.sin(), p.1.sin(), p.2)
    }
}

impl Variation for Spherical {
    #[inline]
    fn apply(&self, p: &Point) -> Point {
        let r = 1.0 / calc_r(p.0, p.1).powi(2);
        Point(r * p.0, r * p.1, p.2)
    }
}

impl Variation for Swirl {
    #[inline]
    fn apply(&self, p: &Point) -> Point {
        let r = calc_r(p.0, p.1).powi(2);
        Point(
            p.0 * r.sin() - p.1 * r.cos(),
            p.0 * r.cos() + p.1 * r.sin(),
            p.2,
        )
    }
}

impl Variation for Horseshoe {
    #[inline]
    fn apply(&self, p: &Point) -> Point {
        let r = 1.0 / calc_r(p.0, p.1);
        Point(r * (p.0 - p.1) * (p.0 + p.1), 2.0 * p.0 * p.1, p.2)
    }
}

impl Variation for Polar {
    #[inline]
    fn apply(&self, p: &Point) -> Point {
        Point(
            calc_theta(p.0, p.1) / f64::consts::PI,
            calc_r(p.0, p.1) - 1.0,
            p.2,
        )
    }
}

impl Variation for Handkerchief {
    #[inline]
    fn apply(&self, p: &Point) -> Point {
        let r = calc_r(p.0, p.1);
        let theta = calc_theta(p.0, p.1);
        Point(r * (theta + r).sin(), (theta - r).cos(), p.2)
    }
}

impl Variation for Heart {
    #[inline]
    fn apply(&self, p: &Point) -> Point {
        let r = calc_r(p.0, p.1);
        let theta = calc_theta(p.0, p.1);
        Point(r * (theta * r).sin(), -(theta * r).cos(), p.2)
    }
}

impl Variation for Diamond {
    #[inline]
    fn apply(&self, p: &Point) -> Point {
        let r = calc_r(p.0, p.1);
        let t = calc_theta(p.0, p.1);
        Point(t.sin() * r.cos(), t.cos() * r.sin(), p.2)
    }
}

impl Variation for Spiral {
    #[inline]
    fn apply(&self, p: &Point) -> Point {
        let r = calc_r(p.0, p.1);
        let t = calc_theta(p.0, p.1);
        Point(
            1.0 / r * (t.cos() + r.sin()),
            1.0 / r * (t.sin() - r.cos()),
            p.2,
        )
    }
}

impl Variation for Hyperbolic {
    #[inline]
    fn apply(&self, p: &Point) -> Point {
        let r = calc_r(p.0, p.1);
        let t = calc_theta(p.0, p.1);
        Point(t.sin() / r, r * t.cos(), p.2)
    }
}

impl Variation for Disc {
    #[inline]
    fn apply(&self, p: &Point) -> Point {
        let r = calc_r(p.0, p.1);
        let t = calc_theta(p.0, p.1);
        let ratio = t / r;
        Point(
            ratio * (f64::consts::PI * r).sin(),
            ratio * (f64::consts::PI * r).cos(),
            p.2,
        )
    }
}

impl Variation for Bent {
    #[inline]
    fn apply(&self, p: &Point) -> Point {
        if p.0 >= 0.0 && p.1 >= 0.0 {
            *p
        } else if p.0 < 0.0 && p.1 >= 0.0 {
            Point(2.0 * p.0, p.1, p.2)
        } else if p.0 >= 0.0 && p.1 < 0.0 {
            Point(p.0, p.1 / 2.0, p.2)
        } else {
            Point(2.0 * p.0, p.1 / 2.0, p.2)
        }
    }
}

impl Variation for Waves {
    #[inline]
    fn apply(&self, p: &Point) -> Point {
        Point(
            p.0 + self.0 * (p.1 / self.1).sin(),
            p.1 + self.2 * (p.0 / self.3).sin(),
            p.2,
        )
    }
}

impl Variation for Tangent {
    #[inline]
    fn apply(&self, p: &Point) -> Point {
        Point(p.0.sin() / p.1.cos(), p.1.tan(), p.2)
    }
}

impl Variation for Cylinder {
    #[inline]
    fn apply(&self, p: &Point) -> Point {
        Point(p.0.sin(), p.1, p.2)
    }
}

impl Variation for Cross {
    #[inline]
    fn apply(&self, p: &Point) -> Point {
        let ratio = (1.0 / (p.0.powi(2) - p.1.powi(2)).powi(2)).sqrt();
        Point(ratio * p.0, ratio * p.1, p.2)
    }
}

/// Utils
fn calc_r(x: f64, y: f64) -> f64 {
    (x.powi(2) + y.powi(2)).sqrt()
}

fn calc_theta(x: f64, y: f64) -> f64 {
    x.atan2(y)
}

/*
fn calc_phi(x: f64, y: f64) -> f64 {
    y.atan2(x)
}
*/

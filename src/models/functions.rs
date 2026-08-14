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
            let chosen: Box<dyn Variation> = match rand::random_range(0..5) {
                0 => Box::new(Linear),
                1 => Box::new(Sinusoidal),
                2 => Box::new(Spherical),
                3 => Box::new(Swirl),
                4 => Box::new(Horseshoe),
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
pub struct Linear;
pub struct Sinusoidal;
pub struct Spherical;
pub struct Swirl;
pub struct Horseshoe;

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

/// Utils
fn calc_r(x: f64, y: f64) -> f64 {
    (x.powi(2) + y.powi(2)).sqrt()
}

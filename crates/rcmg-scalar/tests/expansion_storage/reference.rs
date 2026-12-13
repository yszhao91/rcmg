//! 优化前的逐次分配Grow算法，仅作分量位模式差分；不进入生产公开实现。
#[derive(Clone)]
pub(super) struct Reference(pub Vec<f64>);
impl Reference {
    pub fn scalar(x: f64) -> Self {
        Self(if x == 0. { vec![] } else { vec![x] })
    }
    fn grow(&self, value: f64) -> Self {
        let mut output = Vec::with_capacity(self.0.len() + 1);
        let mut accumulator = value;
        for &component in &self.0 {
            let sum = accumulator + component;
            let right_virtual = sum - accumulator;
            let left_virtual = sum - right_virtual;
            let error = (accumulator - left_virtual) + (component - right_virtual);
            if error != 0. {
                output.push(error);
            }
            accumulator = sum;
        }
        if accumulator != 0. || output.is_empty() {
            output.push(accumulator);
        }
        Self(output)
    }
    pub fn add(&self, other: &Self) -> Self {
        let mut r = self.clone();
        for &v in &other.0 {
            r = r.grow(v);
        }
        r
    }
    pub fn sub(&self, other: &Self) -> Self {
        let mut r = self.clone();
        for &v in &other.0 {
            r = r.grow(-v);
        }
        r
    }
    fn scale(&self, v: f64) -> Self {
        let mut r = Self::scalar(0.);
        for &x in &self.0 {
            let product = x * v;
            let xs = 134_217_729. * x;
            let xh = xs - (xs - x);
            let xl = x - xh;
            let vs = 134_217_729. * v;
            let vh = vs - (vs - v);
            let vl = v - vh;
            let error = ((xh * vh - product) + xh * vl + xl * vh) + xl * vl;
            r = r.grow(error).grow(product);
        }
        r
    }
    pub fn mul(&self, other: &Self) -> Self {
        let mut r = Self::scalar(0.);
        for &v in &other.0 {
            r = r.add(&self.scale(v));
        }
        r
    }
}

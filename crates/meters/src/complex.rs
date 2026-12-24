//! Complex numbers. One holds how strong a tone is and where it is in its wave.

/// The real part and the imaginary part.
pub(crate) type Complex = [f64; 2];

pub(crate) fn add([a, b]: Complex, [c, d]: Complex) -> Complex {
    [a + c, b + d]
}

pub(crate) fn subtract([a, b]: Complex, [c, d]: Complex) -> Complex {
    [a - c, b - d]
}

pub(crate) fn multiply([a, b]: Complex, [c, d]: Complex) -> Complex {
    [a * c - b * d, a * d + b * c]
}

pub(crate) fn conjugate([re, im]: Complex) -> Complex {
    [re, -im]
}

/// The square of its length, which for a tone is the power.
pub(crate) fn power([re, im]: Complex) -> f64 {
    re * re + im * im
}
